{ pkgs, sigscan }:

let
  inherit (pkgs) lib;
  tls = import ./live-tls.nix { inherit pkgs; };
  pins = lib.importJSON ../web/discord.json;
  package =
    name: pin:
    pkgs.fetchurl {
      name = "discord-${name}-${pin.version}.distro";
      inherit (pin) url sha256;
    };

  # Every locator against the two Discord builds a release is tested with on each desktop
  # platform, the pin and its `previous`.
  desktopLocators = lib.mapAttrs' (
    platform: pin:
    lib.nameValuePair "locators-${platform}" (
      pkgs.runCommand "sunbird-locators-${platform}"
        {
          src = lib.fileset.toSource {
            root = ../.;
            fileset = lib.fileset.unions [
              ../scripts/check-discord.sh
              ../web/discord.json
            ];
          };
          nativeBuildInputs = [
            pkgs.brotli
            pkgs.jq
            pkgs.python3
          ];
        }
        ''
          mkdir distro
          ${lib.concatMapStrings (pin: ''
            ln -s ${package platform pin} distro/${pin.sha256}.distro
          '') ([ pin ] ++ lib.optional (pin ? previous) pin.previous)}
          sh "$src/scripts/check-discord.sh" ${platform} ${lib.getExe' sigscan "sigscan"} distro "$out"
        ''
    )
  ) pins.distros;

  androidLocators =
    lib.mapAttrs'
      (
        abi: dir:
        let
          split = "config.${abi}";
        in
        lib.nameValuePair "locators-android-${abi}" (
          pkgs.runCommand "sunbird-locators-android-${abi}"
            {
              apk = pkgs.fetchurl {
                name = "discord-${toString pins.android.versionCode}-${split}.apk";
                url = "${pins.android.url}${split}";
                inherit (pins.android.splits.${split}) sha256;
              };
              nativeBuildInputs = [ pkgs.unzip ];
            }
            ''
              unzip -p "$apk" lib/${dir}/libapp.so > host.so || true
              [ -s host.so ] || unzip -p "$apk" lib/${dir}/liblibdiscord_wasm_host.so > host.so
              mkdir "$out"
              ${lib.getExe' sigscan "sigscan"} host.so check "$out/${toString pins.android.versionCode}"
            ''
        )
      )
      {
        arm64_v8a = "arm64-v8a";
        armeabi_v7a = "armeabi-v7a";
      };

in
{
  inherit
    pins
    package
    tls
    desktopLocators
    androidLocators
    ;
}
