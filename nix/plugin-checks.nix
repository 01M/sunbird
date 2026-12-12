{
  pkgs,
  craneNightly,
  harness,
  plugins,
  hostDeps,
  scenarioArgs,
  pins,
  standIn,
  desktopBuilds,
  androidLocators,
}:

let
  inherit (pkgs) lib;
  android = androidLocators.locators-android-arm64_v8a;

  # Starts every in-tree plugin as `host` on each Discord build a locators check left the events of.
  pluginsOn =
    name: host: locators:
    pkgs.runCommand "sunbird-plugins-${name}" { } ''
      for events in ${locators}/*.events; do
        echo "Discord $(basename "$events" .events)"
        ${lib.getExe' harness "plugin-harness"} ${standIn}/lib/libstand_in.so "$events" \
          ${plugins}/plugins ${host}
      done
      touch "$out"
    '';

  pluginChecks = lib.mapAttrs' (
    platform: builds:
    let
      host = lib.head (lib.splitString "-" platform);
      checks = lib.mapAttrsToList (version: pluginsOn "${platform}-${version}" host) builds;
    in
    lib.nameValuePair "plugins-${platform}" (
      pkgs.runCommand "sunbird-plugins-${platform}" { inherit checks; } ''
        touch "$out"
      ''
    )
  ) desktopBuilds;

  # One Discord build's events per client, as the plugins' tests take them. `pick` takes each
  # platform's pin or the build before it.
  eventsOf =
    name: pick:
    pkgs.runCommand "sunbird-events-${name}" { } ''
      mkdir "$out"
      ${lib.concatStrings (
        lib.mapAttrsToList
          (
            host: platform:
            let
              pin = pick pins.distros.${platform};
            in
            lib.optionalString (pin != null) ''
              cp ${desktopBuilds.${platform}.${pin.version}}/${pin.version}.events "$out/${host}.events"
            ''
          )
          {
            linux = "linux-x86_64";
            macos = "macos-aarch64";
            windows = "windows-x86_64";
          }
      )}
    '';
  pinned = pkgs.runCommand "sunbird-events-pinned" { } ''
    cp -r ${eventsOf "desktop" (pin: pin)} "$out"
    chmod +w "$out"
    cp ${android}/*.events "$out/android.events"
  '';
  previous = eventsOf "previous" (pin: pin.previous or null);

  scenarios = craneNightly.mkCargoDerivation (
    scenarioArgs
    // {
      pnameSuffix = "-plugin-scenarios";
      cargoArtifacts = hostDeps;
      buildPhaseCargoCommand = ''
        cargoWithProfile test --locked -p plugin-harness --test plugins --no-run \
          --message-format=json-render-diagnostics > artifacts.jsonl
      '';
      doInstallCargoArtifacts = false;
      installPhaseCommand = ''
        executable=$(${lib.getExe pkgs.nushell} -c '
          open --raw artifacts.jsonl | from json --objects
            | where reason == "compiler-artifact" and target.kind == ["test"] and target.name == "plugins"
            | get 0.executable
        ')
        install -Dm755 "$executable" "$out/bin/plugins"
      '';
    }
  );
in
pluginChecks
// {
  plugins-android = pluginsOn "android" "android" android;

  # Each plugin's own tests, crates/plugin-harness/tests/plugins/<name>.rs, as every client on
  # its pinned build and on the build before it.
  plugin-tests =
    pkgs.runCommand "sunbird-plugin-tests"
      {
        SUNBIRD_STAND_IN = "${standIn}/lib/libstand_in.so";
        SUNBIRD_PLUGINS = "${plugins}/plugins";
      }
      ''
        for events in ${pinned} ${previous}; do
          SUNBIRD_EVENTS=$events ${lib.getExe' scenarios "plugins"}
        done
        touch "$out"
      '';

  plugins-tsc =
    pkgs.runCommand "sunbird-plugins-tsc"
      {
        src = lib.fileset.toSource {
          root = ../.;
          fileset = lib.fileset.unions [
            (lib.fileset.fileFilter (
              file: file.hasExt "ts" || file.hasExt "tsx" || file.name == "tsconfig.json"
            ) ../plugins)
            ../crates/runtime/phoenix.d.ts
          ];
        };
        nativeBuildInputs = [ pkgs.typescript ];
      }
      ''
        tsc -p "$src/plugins/tsconfig.json"
        touch "$out"
      '';
}
