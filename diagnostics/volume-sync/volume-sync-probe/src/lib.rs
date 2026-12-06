//! Temporary, passive N2 diagnostic. Never read or log payloads, IDs or paths.
mod routes;

use std::cell::{Cell, RefCell};
use sunbird::plugin::{
    discord::{Endpoint, Interceptor, Method, Pattern, Request, Route, observe},
    entities::Body,
    gateway::{Filter, Payload, Subscription, subscribe},
    log::{Level, write},
};

#[derive(Clone, Copy, sunbird_sdk::Tag)]
enum Hook {
    ProtoGet,
    ProtoPatch,
    AudioPatch,
    ProtoEvent,
    AudioEvent,
}

impl Hook {
    fn label(self) -> &'static str {
        match self {
            Self::ProtoGet => "REST GET settings-proto/1",
            Self::ProtoPatch => "REST PATCH settings-proto/1",
            Self::AudioPatch => "REST PATCH audio-settings",
            Self::ProtoEvent => "GW USER_SETTINGS_PROTO_UPDATE",
            Self::AudioEvent => "GW AUDIO_SETTINGS_UPDATE",
        }
    }

    fn index(self) -> usize {
        match self {
            Self::ProtoGet => 0,
            Self::ProtoPatch => 1,
            Self::AudioPatch => 2,
            Self::ProtoEvent => 3,
            Self::AudioEvent => 4,
        }
    }
}

thread_local! {
    static REST: RefCell<Vec<Interceptor>> = const { RefCell::new(Vec::new()) };
    static GATEWAY: RefCell<Vec<Subscription>> = const { RefCell::new(Vec::new()) };
    static COUNTS: Cell<[u64; 5]> = const { Cell::new([0; 5]) };
    static SEQ: Cell<u64> = const { Cell::new(0) };
}

fn record(tag: Hook, status: Option<u16>) {
    let count = COUNTS.with(|slot| {
        let mut counts = slot.get();
        let i = tag.index();
        counts[i] = counts[i].saturating_add(1);
        slot.set(counts);
        counts[i]
    });
    let seq = SEQ.with(|slot| {
        let next = slot.get().saturating_add(1);
        slot.set(next);
        next
    });
    if let Some(status) = status {
        write(Level::Info, &format!("volume-sync-probe: seq={seq} {} status={status} count={count}", tag.label()));
    } else {
        write(Level::Info, &format!("volume-sync-probe: seq={seq} {} count={count}", tag.label()));
    }
}

struct VolumeSyncProbe;

#[sunbird_sdk::plugin(
    tags: Hook,
    grants: [gateway, discord_read],
    description: "Temporary passive VolumeBooster sync diagnostic; counters only",
    version: "0.1.0",
    author: "01M",
    platform: "desktop",
    enabled: false,
    unlisted: true,
    min_sunbird: "0.6.9",
)]
impl Plugin for VolumeSyncProbe {
    async fn init() -> Result<(), String> {
        COUNTS.set([0; 5]);
        SEQ.set(0);
        REST.with_borrow_mut(|handles| handles.clear());
        GATEWAY.with_borrow_mut(|handles| handles.clear());

        for (tag, method, prefix) in [
            (Hook::ProtoGet, Method::Get, routes::PROTO),
            (Hook::ProtoPatch, Method::Patch, routes::PROTO),
            (Hook::AudioPatch, Method::Patch, routes::AUDIO),
        ] {
            let route = Route {
                method: Some(method),
                endpoint: Endpoint::Path(Pattern {
                    prefix: prefix.to_owned(),
                    suffix: None,
                }),
            };
            let handle = observe(tag.into(), &route);
            REST.with_borrow_mut(|handles| handles.push(handle));
            write(Level::Info, &format!("volume-sync-probe: registered {} (response observer)", tag.label()));
        }

        for (tag, event) in [
            (Hook::ProtoEvent, "USER_SETTINGS_PROTO_UPDATE"),
            (Hook::AudioEvent, "AUDIO_SETTINGS_UPDATE"),
        ] {
            let filter = Filter { channel: None, guild: None, author: None };
            match subscribe(tag.into(), event, filter) {
                Ok(handle) => {
                    GATEWAY.with_borrow_mut(|handles| handles.push(handle));
                    write(Level::Info, &format!("volume-sync-probe: registered {}", tag.label()));
                }
                Err(err) => write(Level::Warn, &format!("volume-sync-probe: unavailable {} ({err:?})", tag.label())),
            }
        }
        write(Level::Info, "volume-sync-probe: READY; passive callbacks only");
        Ok(())
    }

    async fn discord_response(tag: Hook, request: Request, status: u16, _body: &Body) {
        let matched = match tag {
            Hook::ProtoGet => matches!(request.method, Method::Get) && routes::proto_path(&request.path),
            Hook::ProtoPatch => matches!(request.method, Method::Patch) && routes::proto_path(&request.path),
            Hook::AudioPatch => matches!(request.method, Method::Patch) && routes::audio_path(&request.path),
            _ => false,
        };
        if matched {
            record(tag, Some(status));
        }
    }

    async fn gateway_event(tag: Hook, _payload: &Payload) {
        if matches!(tag, Hook::ProtoEvent | Hook::AudioEvent) {
            record(tag, None);
        }
    }
}
