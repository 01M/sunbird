{ pkgs, sigscan }:

let
  inherit (pkgs) lib;
  path = lib.makeBinPath [
    pkgs.brotli
    pkgs.coreutils
    pkgs.gnutar
  ];
  args = [
    "--no-config-file"
    "${./canary.nu}"
    "--sigscan"
    (lib.getExe sigscan)
  ];
in
{
  # Circus runs it daily from flake.nix's herculesCI.onSchedule. Effects get the network, which
  # the canary manifest and packages need.
  effect = derivation {
    name = "sunbird-canary";
    inherit (pkgs.stdenv.hostPlatform) system;
    builder = lib.getExe pkgs.nushell;
    inherit args;
    PATH = path;
    # nushell's rustls finds no certificates in the effect sandbox.
    SSL_CERT_FILE = "${pkgs.cacert}/etc/ssl/certs/ca-bundle.crt";
    isEffect = true;
  };

  app = pkgs.writeShellScriptBin "canary-check" ''
    PATH=${path}:$PATH exec ${lib.escapeShellArgs ([ (lib.getExe pkgs.nushell) ] ++ args)} "$@"
  '';
}
