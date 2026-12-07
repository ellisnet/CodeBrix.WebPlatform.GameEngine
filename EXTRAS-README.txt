================================================================================
EXTRAS-README: CodeBrix.WebPlatform.GameEngine
Samples, tools and other content in this repository that is not part of a NuGet
package
================================================================================

The packable projects of this repository are src/CodeBrix.WebPlatform.GameEngine
and src/CodeBrix.WebPlatform.GameEngine.CardsAndDice (which also packs the
assets assembly src/CodeBrix.WebPlatform.GameEngine.CardsAndDice.Assets).
Everything listed below exists to build, check, test or document them. None of
it is included in either package.

For runnable, compilable usage of the libraries, read the test projects: the
"WORKING EXAMPLES ON GITHUB" sections of the AGENT-README files map each feature
area to the test file that exercises it.


TEST PROJECTS
=============
    tests/CodeBrix.WebPlatform.GameEngine.Tests/
    tests/CodeBrix.WebPlatform.GameEngine.CardsAndDice.Tests/
    tests/CodeBrix.WebPlatform.GameEngine.CardsAndDice.Assets.Tests/
    tests/CodeBrix.WebPlatform.GameEngine.LibraryChecker.Tests/

xUnit v3; run them as described in MAINTAINER-README.txt (TESTING). Beside
them, a test-side project that is never packed:

    tests/CodeBrix.WebPlatform.GameEngine.Tests.SampleBackend/
        A small backend the materialize tests read (never run). It is the one
        project outside samples/ that uses ASP.NET, as a backend does.


THE MAINTAINER TOOL
===================
    libs/CodeBrix.WebPlatform.GameEngine.LibraryChecker/

The licence and vendoring gate of this repository (assembly name
LibraryChecker). It checks the vendored crates of both packages against their
masters (the master-copy rule), against the platform's crates (the strict
rule, the browser binding crates, the Core pin, the family pins and the
one-Core rule), the first-party crates, the dependency rules, the no-ASP.NET
rule, the licences against the allowlist in
tools/licensing/license-allowlist.json, the notices (which it generates) and
the documents, and it re-vendors the crate sets. It is no package. See
MAINTAINER-README.txt (THE MAINTAINER TOOL).


THE RUST MATERIAL OF THE LIBRARIES
==================================
    src/CodeBrix.WebPlatform.GameEngine/Rust/
    src/CodeBrix.WebPlatform.GameEngine.CardsAndDice/Rust/

Each holds a crate set (its Cargo.toml and Cargo.lock), the vendored crates
(vendor/, where the package carries any), the first-party crate, the notes on
upgrading the vendored crates (vendoring/, likewise) and the notices
(notices/). Only the archive made from vendor/ and the first-party crate, and
the generated notices, travel in a package; the rest is repository material. See
MAINTAINER-README.txt (VENDORED SNAPSHOTS).


THE SAMPLES
===========
    samples/

The sample games and demonstrations, each a whole CodeBrix.WebPlatform
application (backend, build program, frontend, tests) with its own solution,
outside the root solution, and its own README.md, MAINTAINER-README.txt and
THIRD-PARTY-NOTICES.txt:

    samples/GameEngineDemo/          every feature group of the engine, one
                                     page each, small sample games, and the
                                     self-test that proves the browser module
    samples/BrixInvaders/            an arcade game: keyboard, gamepad, touch,
                                     streamed music, local storage
    samples/CardsAndDiceDemo/        the CardsAndDice package and its
                                     unattended walkthrough
    samples/GoddessTempleDiscovery/  a cards-and-dice board game with panes
                                     over the canvas and a PDF journal

They take this repository's packages as packages, are not checked by the
maintainer tool, and their copied files (pictures, sounds, fonts) are listed
in their own notices, not in the packages'. MAINTAINER-README.txt (TESTING,
THE SAMPLES AND THE BROWSER PROOF) says how they are run and what their
self-tests prove.
