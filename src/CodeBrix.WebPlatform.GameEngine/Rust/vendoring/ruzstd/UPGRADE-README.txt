================================================================================
UPGRADE NOTES: ruzstd and twox-hash (zstd Tiled layer data in the GameEngine
package's crate set)
================================================================================

Read the generic procedure in the MAINTAINER-README.txt at the repository root
(VENDORED SNAPSHOTS) first. This file holds what is particular to these
crates.

WHERE THEY COME FROM
--------------------
  ruzstd 0.9.1      https://crates.io/crates/ruzstd/0.9.1    (a Zstandard
                    decoder - and encoder - in pure Rust, from
                    https://github.com/KillingSpark/zstd-rs) - "MIT",
                    Copyright (c) 2019 Moritz Borcherding (its LICENSE).
                    sha256:69e4ce4a039f42bf25920b95667e4d789e98749ab11bbb8d2c2936f788421bb5
  twox-hash 2.1.5   https://crates.io/crates/twox-hash/2.1.5 (the XXHash
                    algorithms, from https://github.com/shepmaster/twox-hash) -
                    "MIT", Copyright (c) 2015 Jake Goulding (its LICENSE.txt).
                    sha256:86a801b3cea342a06d468c8710662aa29e5e05e4f5c0d62f00bbb7f2ad7941c2

(The checksum is that of the .crate file crates.io serves, as cargo records it
in each folder's .cargo-checksum.json "package" field and in the crate set's
Cargo.lock.) Both licence files were read before the crates came in; both are
the plain MIT licence. They are in ../../vendor exactly as crates.io published
them (`cargo vendor --versioned-dirs` form), never patched. NO UPSTREAM
PACKAGE PROVIDES THEM - not the platform, the WebGpu, Graphics or Audio
package - so they are THIS PACKAGE'S OWN crates, the only crates of the set a
revendor fetches from crates.io (`LibraryChecker revendor --plan gameengine`
lists exactly these two under "from crates.io"). ruzstd was approved by the
owner by name, with twox-hash so that a frame's checksum is verified; a newer
version of either is a new approval. They came in on 2026-11-28 with
`LibraryChecker revendor gameengine`.

WHAT IS PINNED
--------------
../../gameengine-crates/Cargo.toml names `ruzstd` exactly ("=0.9.1"), for
every target, with its DEFAULT FEATURES: `hash` (which brings twox-hash) and
`std`. ruzstd asks for twox-hash 2.x with DEFAULT FEATURES OFF and
`xxhash64` only; the lock resolves it to 2.1.5. Not reached, not in the lock
and not vendored: ruzstd's `dict_builder` (fastrand) and its
`rustc-dep-of-std` crates; twox-hash's `random` (rand) and `serialize`
(serde); the dev-dependencies of both (criterion, rand, zstd). So the two
crates bring no other crate. codebrix-gameengine names ruzstd at the same
version with the same features and does not name twox-hash. ruzstd declares
rust-version 1.87, twox-hash 1.81.

HOW THE CRATE USES THEM
-----------------------
codebrix-gameengine's src/tiled/compressed.rs (decompress_layer_data), for
layer data Tiled writes with compression="zstd" (base64 encoding):
  - The engine reads the frame header ITSELF first: a skippable frame, a frame
    with the reserved bit, one that needs a dictionary, one whose declared
    content size is not the layer's (4 bytes a cell) and one whose window is
    larger than both the layer and MAX_ZSTD_WINDOW_ALLOWANCE (8 MiB) are
    refused before ruzstd reserves anything (its decode buffer reserves the
    window up front).
  - Then ruzstd's decoding::FrameDecoder (its maximum window set to the same
    bound) inside a decoding::StreamingDecoder, read with a hard cap of the
    layer's size plus one byte: a stream that would give more is refused as
    soon as it passes the cap.
  - When the frame carries a content checksum, FrameDecoder's
    get_checksum_from_data and get_calculated_checksum (the XXH64 of
    twox-hash, cut to 32 bits) must agree; bytes after the frame are refused.
The encoder half of ruzstd (encoding/) is compiled but not used. The tests
(src/tiled/compressed/tests.rs) decompress frames made by the zstd command-line
tool and hostile ones (a 16 MiB bomb claiming 16 bytes, every cut and every
single-byte change of the fixtures, a wrong checksum, a 2^41-byte window).

THINGS TO WATCH
---------------
  - ruzstd carries four small .zst files in test_fixtures/ and its benches and
    examples; twox-hash carries GitHub workflow and dependabot files of its own
    project (.github/) and a .gitmodules file. Part of the crates as
    published, never compiled into anything of ours and never run.
  - On an upgrade (a new version is a new approval): read both licence files
    again; check that FrameDecoder still reserves no more than the window it is
    allowed (set_max_window_size), that StreamingDecoder still decodes one
    block at a time, and that a frame's checksum is still exposed for the
    engine to compare (ruzstd does not refuse a wrong one by itself); re-run
    the engine's Tiled tests; regenerate the notices.

================================================================================
END OF UPGRADE NOTES
================================================================================
