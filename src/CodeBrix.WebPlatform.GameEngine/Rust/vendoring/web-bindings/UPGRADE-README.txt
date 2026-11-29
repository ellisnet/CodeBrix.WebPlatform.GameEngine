================================================================================
UPGRADE NOTES: the browser binding crates (wasm-bindgen, js-sys, web-sys,
wasm-bindgen-futures) and what they bring, in the GameEngine package's crate
set
================================================================================

Read the generic procedure in the MAINTAINER-README.txt at the repository root
(VENDORED SNAPSHOTS) first. This file holds what is particular to these
crates.

WHAT THEY ARE, AND WHOSE
------------------------
codebrix-gameengine's browser layer (compiled for wasm32 only) reaches the
browser through web-sys, with no JavaScript of ours. These crates are the
CodeBrix.WebPlatform PLATFORM'S crates: the platform's frontend build carries
every one of them at one exact version, and the GameEngine package carries
COPIES, byte for byte the platform's (their MASTER copies), so that the
repository is self-contained and an application's frontend still gets one copy
of each (the platform's strict rule for crate bundles: same name, same version,
same content).

Named by the crate set (../../gameengine-crates/Cargo.toml), wasm32 only:
wasm-bindgen, js-sys, web-sys and wasm-bindgen-futures, each at exactly the
platform's version. Brought by them through the lock: only platform crates
(the wasm-bindgen macro crates, proc-macro2, quote, syn, unicode-ident,
bumpalo, rustversion, cfg-if; futures-util with what it uses; and tokio, named
by wasm-bindgen-futures for an emscripten-only configuration, in the lock and
so in the vendor folder for an offline resolve, but never compiled for
wasm32-unknown-unknown). The lock beside the crate set is the record of the
versions.

HOW THEY ARE TAKEN
------------------
From the platform, never from crates.io (the master-copy rule: the
MAINTAINER-README.txt at the repository root, VENDORED SNAPSHOTS): every one
of these crates is a crate the platform provides, so its MASTER copy is the
platform's - the copy in the platform archive (platform-crates.zip) of the
CodeBrix.WebPlatform.FrontendBuilder package of the release the packages'
exact CodeBrix.WebPlatform.Core pin names, which the maintainer tool
references.
 1. `LibraryChecker revendor --plan gameengine`: from the current lock, which
    crates come from which master and which from crates.io (of the whole
    set, only ruzstd and twox-hash: ../ruzstd/UPGRADE-README.txt); it runs
    and changes nothing.
 2. `LibraryChecker revendor gameengine --offline`: these crates come from a
    master, and the set's two crates.io crates are already vendored, so the
    re-vendoring needs no network; without --offline it fetches from
    crates.io only crates no master provides.
 3. `LibraryChecker` (every check): the vendor check compares every one of
    these folders with its master (the same version, the same
    .cargo-checksum.json), and the platform check applies the strict rule.
They were first taken on 2026-11-28 by that offline revendor, from the
platform 1.0.332.623 archive; they were then byte for byte the copies the
Audio package carries of the same crates.

ALSO IN THE SET: THE XML READER, AND THE PATCHED web-sys
-------------------------------------------------------
The crate set also names roxmltree (every target: the engine's XML texture
atlases and Tiled maps go through xml::parse_xml), the PLATFORM's crate - its
master is the platform's copy, never .Animation's or crates.io's - with
memchr, also the platform's. It reads XML; it does not write it. And the
web-sys copy is the platform's PATCHED web-sys (its additive unstable
declarations released, by rule, in the platform's maintainer tool): the
engine's rumble and wake lock name the released declarations by their cargo
features in codebrix-gameengine's own manifest, never by a build switch and
never by bindings of the crate's own. Both came in on 2026-11-28 with the
offline revendor against the platform 1.0.333.83 archive.

WHAT MUST MOVE TOGETHER
-----------------------
  - THE PLATFORM. The packages pin one exact CodeBrix.WebPlatform.Core
    version (FamilyVersions.props), and the crate set's lock is resolved
    against that release's crates. EVERY move of the platform version means:
    re-vendor (`revendor --plan`, then `revendor`: the platform's crates from
    the new release's archive), move the exact versions in
    codebrix-gameengine's Cargo.toml when it names these crates, change
    codebrix-gameengine's own version, run the gates, republish.
  - When the platform carries a patched web-sys (its master copy, with the
    purely additive "unstable" bindings released), the copy here is the
    patched one, and that is right: the gate compares with the master, not
    with crates.io. Never edit a vendored file.

WEB-SYS FEATURES
----------------
codebrix-gameengine's own Cargo.toml will list the web-sys features it uses. A
feature names only other features, never a crate, so changing the list
changes nothing here: no lock, vendor or notice change. Cargo unifies
features: the one web-sys of a frontend's build gets the union of what every
crate asks for.

================================================================================
END OF UPGRADE NOTES
================================================================================
