================================================================================
UPGRADE NOTES: flate2 (zlib and gzip Tiled layer data in the GameEngine
package's crate set), with miniz_oxide, adler2, crc32fast and simd-adler32
================================================================================

Read the generic procedure in the MAINTAINER-README.txt at the repository root
(VENDORED SNAPSHOTS) first. This file holds what is particular to these
crates.

WHAT THEY ARE, AND WHOSE
------------------------
The `flate2` crate (https://crates.io/crates/flate2, from
https://github.com/rust-lang/flate2-rs) reads and writes DEFLATE streams in
the raw, zlib and gzip framings. It is a CodeBrix.WebPlatform PLATFORM crate:
the platform's frontend build carries it at one exact version with its
default features, and the GameEngine package carries COPIES, byte for byte
the platform's (their MASTER copies), so that the repository is
self-contained and an application's frontend still gets one copy of each
(the platform's strict rule for crate bundles: same name, same version, same
content). Brought by it through the lock, all platform crates too:
`miniz_oxide` 0.9.1 (the pure-Rust DEFLATE implementation, flate2's default
backend), `adler2` (zlib's Adler-32), `simd-adler32` (miniz_oxide's faster
Adler-32), `crc32fast` (gzip's CRC-32) with `cfg-if`, and `zlib-rs`, which
the lock names as an optional dependency of flate2 but which nothing compiles
(it must be in the vendor folder for an offline resolve). flate2 and
crc32fast are "MIT OR Apache-2.0", miniz_oxide "MIT OR Zlib OR Apache-2.0",
adler2 "0BSD OR MIT OR Apache-2.0" (Apache-2.0 is used for all of these),
simd-adler32 "MIT", zlib-rs "Zlib". The platform's second miniz_oxide (0.8.9,
for another package's PNG decoder) is not reached by this set and is not
vendored here.

WHAT IS PINNED
--------------
../../gameengine-crates/Cargo.toml names `flate2` exactly ("=1.1.11"), for
every target, with its DEFAULT FEATURES - `rust_backend` (miniz_oxide) and
`runtime_detection` - exactly as the platform's crate set has it. No C
library backend: the `zlib`, `zlib-ng`, `zlib-ng-compat`, `zlib-default` and
`cloudflare_zlib` features and the `zlib-rs` backend stay off, and none of
their C crates is vendored. crc32fast's build script only asks rustc for its
version; nothing compiles or links C code. codebrix-gameengine names the same
version with the same features. The lock beside the crate set is the record
of the versions.

HOW THEY ARE TAKEN
------------------
From the platform, never from crates.io (the master-copy rule): `LibraryChecker
revendor --plan gameengine` lists them under "from the platform", and
`LibraryChecker revendor gameengine` copies them from the platform archive
(platform-crates.zip) of the CodeBrix.WebPlatform.FrontendBuilder package of
the release the packages' exact CodeBrix.WebPlatform.Core pin names. The
vendor check compares every one of these folders with its master. They came
in on 2026-11-28 with the revendor against the platform 1.0.333.404 archive.

HOW THE CRATE USES IT
---------------------
codebrix-gameengine's src/tiled/compressed.rs (decompress_layer_data): layer
data written by Tiled with compression="zlib" or "gzip" (base64 encoding) is
read through flate2::bufread::ZlibDecoder and flate2::bufread::GzDecoder over
the decoded bytes, streamed into a buffer that never grows past the layer's
declared cell count (4 bytes a cell) plus one byte, so a stream that would
decompress to more is refused as soon as it passes that size; a corrupt
stream, a wrong checksum (zlib's Adler-32, gzip's CRC-32 and length) and
bytes after the end of the stream are format errors. Nothing else in the engine uses it. It compiles for
wasm32-unknown-unknown with no browser API, and the host tests run it.

THINGS TO WATCH
---------------
  - zlib-rs carries a third-party PDF used only by its own tests; crc32fast
    and simd-adler32 carry GitHub workflow files of their own projects. Part
    of the crates as published, never compiled and never run.
  - THE PLATFORM DECIDES THE VERSION. A move of the platform version that
    moves flate2 or its crates means: re-vendor (`revendor --plan`, then
    `revendor`), move the exact version in codebrix-gameengine's Cargo.toml,
    re-run the engine's Tiled tests (they decompress real zlib and gzip
    streams and hostile ones), regenerate the notices.

================================================================================
END OF UPGRADE NOTES
================================================================================
