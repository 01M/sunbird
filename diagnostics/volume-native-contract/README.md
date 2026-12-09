# Native API contract fixture

This Windows x86-64 diagnostic uses the Sunbird SDK and published WIT. It is
unlisted and disabled by default. Its only native operation checks the
synthetic bytes `00 7f ff` and replies with `ok` after ABI v1 initialization.
The unload export clears the fixture's active flag. The DLL has no early
export. It retains no API pointer, installs no hooks and uses no host services.

The directory is a separate Cargo workspace because `plugin-pack` builds from
the plugin crate's parent workspace. This keeps both the fixture and the
diagnostic component out of the bundled plugin workspace.

From the repository root in PowerShell, with the existing Windows GNU tools
and Binaryen on PATH (the VB-W04 handoff records the local PATH):

```powershell
$vb = (Resolve-Path diagnostics/volume-native-contract).Path
$env:CARGO_NET_OFFLINE = "true"
$env:RUSTUP_AUTO_INSTALL = "0"
cargo +stable-x86_64-pc-windows-gnu build --offline --locked --release --manifest-path "$vb/Cargo.toml" --target x86_64-pc-windows-gnu -p fixture
python "$vb/check_fixture.py"
$env:VB_W04_DLL_SHA256 = (Get-FileHash "$vb/target/x86_64-pc-windows-gnu/release/fixture.dll").Hash.ToLowerInvariant()
Remove-Item Env:VB_W04_DLL_URL -ErrorAction SilentlyContinue
cargo +stable-x86_64-pc-windows-gnu build --offline --locked --target-dir target-vb-w04-pack -p plugin-pack --profile dev-fast
& ./target-vb-w04-pack/dev-fast/plugin-pack.exe "$vb/volume-native-contract" --out "$vb/out"
```

The default URL is under the reserved `.invalid` domain. Packaging pins the
local DLL but makes no download and does not use a client home. An authorized
future host test would need a build with `VB_W04_DLL_URL` set to an HTTPS
artifact URL for those exact DLL bytes and ordinary user consent. The
standalone Python check calls the DLL exports directly in its own process.
