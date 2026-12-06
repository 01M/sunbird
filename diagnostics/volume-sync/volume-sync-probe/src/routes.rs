pub(crate) const PROTO: &str = "/users/@me/settings-proto/1";
pub(crate) const AUDIO: &str = "/users/@me/audio-settings/";

pub(crate) fn proto_path(path: &str) -> bool {
    path.split('?').next() == Some(PROTO)
}

pub(crate) fn audio_path(path: &str) -> bool {
    let path = path.split('?').next().unwrap_or("");
    let Some(tail) = path.strip_prefix(AUDIO) else { return false };
    let mut parts = tail.split('/');
    matches!((parts.next(), parts.next(), parts.next()),
        (Some(context), Some(target), None) if !context.is_empty() && !target.is_empty())
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn exact_proto_boundary() {
        assert!(proto_path(PROTO));
        assert!(proto_path("/users/@me/settings-proto/1?x=y"));
        for path in ["/users/@me/settings-proto/10", "/users/@me/settings-proto/1/other", "/users/@me/settings-proto/2", ""] {
            assert!(!proto_path(path));
        }
    }

    #[test]
    fn audio_boundary() {
        assert!(audio_path("/users/@me/audio-settings/0/123"));
        assert!(audio_path("/users/@me/audio-settings/voice/123?x=y"));
        for path in ["/users/@me/audio-settings/", "/users/@me/audio-settings/0", "/users/@me/audio-settings/0/", "/users/@me/audio-settings//123", "/users/@me/audio-settings/0/123/extra", "/users/@me/audio-settings-other/0/123"] {
            assert!(!audio_path(path));
        }
    }
}
