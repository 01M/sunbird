"""Bounded local Rust metadata census for the reference Phoenix PE.

No execution, dependencies, network, raw strings, process or account data.
The self-test uses synthetic byte strings, not a compiled PE.
"""
import argparse
import hashlib
import mmap
import os
from pathlib import Path
import re
import struct

REFERENCE_SHA = "30445d313029bea0982b106460d96c9033b36e427ca0b6d47d00f7fe87684898"
CRATES = (
    b"prost", b"prost-types", b"prost-derive", b"prost-reflect",
    b"protobuf", b"protobuf-codegen", b"quick-protobuf", b"pbjson",
    b"bytes", b"serde", b"serde_json", b"base64", b"reqwest", b"hyper",
    b"http", b"tokio", b"hashbrown",
)
PATTERN = re.compile(
    rb"(?:^|[/\\])(?:rustc[/\\](?P<compiler>[0-9a-fA-F]{40})[/\\]|"
    rb"(?P<crate>" + b"|".join(re.escape(name) for name in CRATES)
    + rb")-(?P<version>[0-9]{1,6}\.[0-9]{1,6}\.[0-9]{1,6}"
    rb"(?:-[A-Za-z0-9.-]{1,24})?)[/\\]src[/\\])"
)
MAX_DISTINCT = 64


def census(data):
    compilers = set()
    crates = set()
    for match in PATTERN.finditer(data):
        if match["compiler"]:
            compilers.add(match["compiler"].decode("ascii").lower())
        else:
            crates.add((match["crate"].decode("ascii"),
                        match["version"].decode("ascii")))
        if len(compilers) + len(crates) > MAX_DISTINCT:
            raise ValueError("metadata result limit exceeded")
    return sorted(compilers), sorted(crates)


def self_test():
    h = b"a" * 40
    sample = (
        b"/rustc/" + h + b"/library/core/src/lib.rs\x00"
        b"C:\\private\\path\\prost-0.14.1\\src\\lib.rs\x00"
        b"/registry/serde_json-1.0.145/src/de.rs\x00"
        b"/registry/prost-0.14.1/src/lib.rs\x00"
        b"/registry/prost-0.14.2/src/lib.rs\x00"
        b"/registry/prost-0.14.3/tests/test.rs\x00"
        b"/registry/not-prost-0.14.4/src/lib.rs\x00"
        b"/rustc/" + b"z" * 40 + b"/library/core/src/lib.rs"
    )
    expected = (["a" * 40], [
        ("prost", "0.14.1"), ("prost", "0.14.2"),
        ("serde_json", "1.0.145"),
    ])
    if census(sample) != expected or census(b"no metadata") != ([], []):
        raise SystemExit("SELF-TEST FAIL")
    print("SELF-TEST PASS (synthetic byte strings only)")


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--self-test", action="store_true")
    parser.add_argument("--exe", type=Path)
    args = parser.parse_args()
    if args.self_test:
        self_test()
        return
    exe = args.exe
    if exe is None:
        local = os.environ.get("LOCALAPPDATA")
        if not local:
            raise SystemExit("Specify --exe")
        exe = Path(local) / "DiscordPhoenix" / "app" / "Discord.exe"
    with exe.open("rb") as stream, mmap.mmap(
        stream.fileno(), 0, access=mmap.ACCESS_READ
    ) as image:
        if hashlib.sha256(image).hexdigest() != REFERENCE_SHA:
            raise SystemExit("Phoenix fingerprint mismatch")
        if len(image) < 64 or image[:2] != b"MZ":
            raise SystemExit("Not a PE")
        offset = struct.unpack_from("<I", image, 0x3c)[0]
        if (offset > len(image) - 26
                or image[offset:offset + 6] != b"PE\x00\x00\x64\x86"
                or struct.unpack_from("<H", image, offset + 24)[0] != 0x20b):
            raise SystemExit("Not Windows x64 PE")
        compilers, crates = census(image)
        if hashlib.sha256(image).hexdigest() != REFERENCE_SHA:
            raise SystemExit("Image changed; discard results")
    print("volume-rust-metadata revision 1; static PE only")
    print("SHA256:", REFERENCE_SHA)
    print("rustc_path_hashes:", len(compilers))
    for value in compilers:
        print("rustc_path_hash:", value)
    print("allowlisted_crate_path_versions:", len(crates))
    for name, version in crates:
        print("crate_path:", name, version)
    print("Path evidence only; absence is inconclusive; no toolchain/ABI verdict.")


if __name__ == "__main__":
    main()
