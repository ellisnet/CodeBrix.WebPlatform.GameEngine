================================================================================
README-INDEX: CodeBrix.WebPlatform.GameEngine
Map of the README files in this repository
================================================================================

If you are an AI coding agent: find the NuGet package you are consuming below
and read its AGENT-README file in full. Read MAINTAINER-README.txt only if you
are changing this repository itself.

AGENT-README FILES (consumer documentation, one per NuGet package)
------------------------------------------------------------------
  AGENT-README.txt
      CodeBrix.WebPlatform.GameEngine.ApacheLicenseForever - the Rust crate
      codebrix-gameengine (a 2D and 2.5D game engine with built-in game
      controller support) and the third-party crates of its crate set,
      carried as one archive with their notices, and the one call a build
      program makes to register them, after the crates they build on, as a
      crate bundle for a CodeBrix.WebPlatform frontend.
  src/CodeBrix.WebPlatform.GameEngine.CardsAndDice/AGENT-README.txt
      CodeBrix.WebPlatform.GameEngine.CardsAndDice.ApacheLicenseForever - the
      Rust crate codebrix-gameengine-cardsanddice (cards, decks, piles, dice
      and an animated tabletop on the engine) in one archive with its notices,
      the one call a build program makes to register it, and the assets
      assembly that carries the card and dice artwork for the backend.

BLUEPRINTS (how-to recipes drawn from the sample applications)
--------------------------------------------------------------
  BLUEPRINTS-Index.md
      Where to start: what the blueprints are, the conventions their code
      blocks follow, the list of blueprint files and every recipe by title.
  BLUEPRINTS-<Topic>.md
      One file per topic; each recipe says when you want it, gives the
      code and names the sample file it came from. The index lists them.
  BLUEPRINTS-NotYetCovered.md
      The topics no sample application demonstrates yet.

MAINTAINER AND EXTRAS
---------------------
  MAINTAINER-README.txt
      Building, testing, packaging, versioning and provenance notes for
      maintainers: the crate archives, the first-party crates, the vendored
      crates and their masters, the family versions, the maintainer tool,
      the notices, and the samples with their self-tests in a browser.
  EXTRAS-README.txt
      The tests, the maintainer tool, the samples and other non-package
      content in this repository.
  src/CodeBrix.WebPlatform.GameEngine/Rust/vendoring/web-bindings/UPGRADE-README.txt
      What is particular to the browser binding crates (wasm-bindgen, js-sys,
      web-sys, wasm-bindgen-futures) in the GameEngine crate set.
  src/CodeBrix.WebPlatform.GameEngine/Rust/vendoring/flate2/UPGRADE-README.txt
      What is particular to flate2 and its crates (zlib and gzip Tiled layer
      data), the platform's copies.
  src/CodeBrix.WebPlatform.GameEngine/Rust/vendoring/ruzstd/UPGRADE-README.txt
      What is particular to ruzstd and twox-hash (zstd Tiled layer data), the
      package's own crates from crates.io.

SAMPLES (each a whole application with its own solution)
--------------------------------------------------------
  samples/GameEngineDemo/README.md
      The engine shown one feature group per page, with small sample games:
      what it is and how to run it.
  samples/GameEngineDemo/MAINTAINER-README.txt
      Building, running and changing the sample, and its self-test in a
      browser.
  samples/GameEngineDemo/THIRD-PARTY-NOTICES.txt
      The Kenney files and the font the sample's backend carries.
  samples/GameEngineDemo/backend/GameEngineDemo.Assets/Files/Maps/MAPS.txt
      How the sample's Tiled map, tile set and picture were made.
  samples/BrixInvaders/README.md
      The arcade game: how to run and play it.
  samples/BrixInvaders/MAINTAINER-README.txt
      Building, running and changing the game: the Kenney files taken, how
      the music was made, the backend, local storage, its self-test.
  samples/BrixInvaders/THIRD-PARTY-NOTICES.txt
      The Kenney packs the game's backend carries.
  samples/CardsAndDiceDemo/README.md
      The CardsAndDice package's sample table: how to run and play it.
  samples/CardsAndDiceDemo/MAINTAINER-README.txt
      Building, running and changing the sample, and its walkthrough.
  samples/CardsAndDiceDemo/THIRD-PARTY-NOTICES.txt
      The font compiled into the sample's frontend.
  samples/GoddessTempleDiscovery/README.md
      The board game: the cultural heritage note, how to run and play it.
  samples/GoddessTempleDiscovery/MAINTAINER-README.txt
      Building, running and changing the game.
  samples/GoddessTempleDiscovery/THIRD-PARTY-NOTICES.txt
      The sources of the game's traced art and its fonts.
  samples/GoddessTempleDiscovery/backend/GoddessTempleDiscovery.Assets/Art/ART-LICENSE.md
      How the game's art may be reused.

GENERAL
-------
  README.md
      Human-facing overview shown on GitHub and nuget.org.
  README-INDEX.txt
      This file.
  THIRD-PARTY-NOTICES.txt
      What came from where, and under which licences, for both packages; it
      points to the generated notices below.
  src/CodeBrix.WebPlatform.GameEngine/Rust/notices/THIRD-PARTY-NOTICES-GameEngineCrates.txt
      The third-party crates the GameEngine package carries (a hand-written
      header and a generated part; packed into the package).
  src/CodeBrix.WebPlatform.GameEngine.CardsAndDice/Rust/notices/THIRD-PARTY-NOTICES-GameEngineCardsAndDiceCrates.txt
      The third-party crates the CardsAndDice package carries (a hand-written
      header and a generated part; packed into the package).

================================================================================
