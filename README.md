# CodeBrix.WebPlatform.GameEngine

A 2D and 2.5D game engine for the Rust-to-WebAssembly browser frontends of CodeBrix.WebPlatform applications, with built-in game controller support, and - in a second package - cards, decks, piles, dice and an animated tabletop on that engine. Each package brings its Rust crate to an application's frontend as a crate bundle that the application's build program registers, so that the frontend still builds offline, with nothing to download. CodeBrix.WebPlatform.GameEngine is provided as .NET 10 libraries and the associated `CodeBrix.WebPlatform.GameEngine.ApacheLicenseForever` and `CodeBrix.WebPlatform.GameEngine.CardsAndDice.ApacheLicenseForever` NuGet packages.

CodeBrix.WebPlatform.GameEngine supports applications and assemblies that target Microsoft .NET version 10.0 and later.
Microsoft .NET version 10.0 is a Long-Term Supported (LTS) version of .NET, and was released on Nov 11, 2025; and will be actively supported by Microsoft until Nov 14, 2028.
Please update your C#/.NET code and projects to the latest LTS version of Microsoft .NET.

## Installation

```
dotnet add package CodeBrix.WebPlatform.GameEngine.ApacheLicenseForever
dotnet add package CodeBrix.WebPlatform.GameEngine.CardsAndDice.ApacheLicenseForever
```

(Add them to the application's BUILD PROGRAM - the program that references `CodeBrix.WebPlatform.FrontendBuilder` and materializes the frontend. The CardsAndDice package is also referenced by the application's backend, which serves the card and dice artwork.)

Note that the NuGet package IDs and the namespaces are different - there is no package named plain `CodeBrix.WebPlatform.GameEngine`:

* NuGet package IDs: `CodeBrix.WebPlatform.GameEngine.ApacheLicenseForever`, `CodeBrix.WebPlatform.GameEngine.CardsAndDice.ApacheLicenseForever`
* Assemblies and primary namespaces: `CodeBrix.WebPlatform.GameEngine` and `CodeBrix.WebPlatform.GameEngine.CardsAndDice` - i.e. `using CodeBrix.WebPlatform.GameEngine;`

XML documentation (IntelliSense) ships alongside the assemblies.

The GameEngine package depends on `CodeBrix.WebPlatform.Core`, `CodeBrix.WebPlatform.WebGpu`, `CodeBrix.WebPlatform.WebGpu.Graphics` and `CodeBrix.WebPlatform.Audio`; the CardsAndDice package on `CodeBrix.WebPlatform.Core`, the GameEngine package and `CodeBrix.WebPlatform.WebGpu.Animation`. Each dependency is pinned to the exact version the packages were built against. Neither package uses ASP.NET.

## CodeBrix.WebPlatform.GameEngine supports:

* A 2D / 2.5D game engine in Rust for the WebAssembly frontend: a fixed-step game loop, pause, and a start action - the first click, tap or key starts the sound and the game controllers, as browsers require
* Input: the keyboard by physical key, the mouse, touch with tap, swipe and pinch gestures, on-screen touch controls, up to four game controllers with named buttons and best-effort rumble, and input actions with binding profiles
* Drawing through WebGPU: draw lists with images, texture atlases, shapes, text from font files (single lines, and paragraphs wrapped in a box with left, centre or right alignment, a line limit and shrink to fit), transforms, clips, blend modes, render targets and hit regions; a fixed render resolution, letterboxed
* Scenes, layers and tiles in seven coordinate systems (orthogonal, isometric, hexagonal and oblique), wrapping and parallax; views, cameras, zoom and split screens
* Tilesheets (with the `.gts` definition format), sprites, frame animation, scripted and physical movement, and automatic collisions
* Particles, lights and darkness, display effects (fades, slides, wipes, zooms, an earthquake), a splash overlay and health bars, timers
* Sound effects with a voice pool, mixer buses, and a music director with cross-fades, beat- and bar-quantised transitions, ducks, stingers, stems and playlists over music streamed from the backend
* An asset loader with progress, Tiled map import (with zlib, gzip and zstd compressed layer data), and a pixel-frame mode for games that render their own frames
* Every piece of engine state readable and settable, so a game can build its own saves; the engine itself stores nothing and never fetches
* In the CardsAndDice package: cards, decks, piles and dice decided by seeded generators, an animated tabletop with deals, flips, rolls and drag and drop, the card, tarot, dice and symbol artwork served by the application's backend with one line, and a card composer that writes wrapped, aligned text onto cards as letter outlines in a font the game supplies
* One registration call per package in the build program, which hands the crates - and those of the packages they build on - to the platform's frontend build, so that the frontend builds offline; the generated third-party notices of those crates, to serve with the site

## Sample Code

### Register the engine's crates in the build program

```csharp
using CodeBrix.WebPlatform.GameEngine;
using CodeBrix.WebPlatform.FrontendBuilder;

GameEngineCrates.Register();                // before the frontend is materialized
var frontend = new PlatformFrontend(options);
var result = await frontend.MaterializeAsync();
```

### Register the cards and dice crates as well

```csharp
using CodeBrix.WebPlatform.GameEngine.CardsAndDice;

CardsAndDiceCrates.Register();              // registers the engine's crates first
```

### Serve the card artwork from the backend

```csharp
using CodeBrix.WebPlatform.Core.Mapping;
using CodeBrix.WebPlatform.GameEngine.CardsAndDice.Assets;

[assembly: WireFileSource(typeof(CardsAndDiceFileSource), FileSourceAccess.AllowAnonymous)]
```

### Show a game in the frontend (Rust)

```rust
use codebrix_gameengine::browser::{GameCanvas, GameHost};
use codebrix_gameengine::{Engine, EngineConfiguration, FixedUpdateStep, Game};
use dioxus::prelude::*;

struct MyGame;

impl Game for MyGame {
    fn on_fixed_update(&mut self, _engine: &mut Engine, _step: FixedUpdateStep) {
        // the game's rules, 60 times a second
    }
}

#[component]
fn Play() -> Element {
    let host = use_hook(|| GameHost::new(EngineConfiguration::default(), MyGame));
    rsx! { GameCanvas { host, canvas_class: "game-canvas" } }
}
```

### Serve the crates' notices with the site

```csharp
string notices = GameEngineCrates.ReadNotices();
```

## Documentation

The GameEngine package includes `AGENT-README.txt`, and the CardsAndDice package its own `AGENT-README.txt`, each a usage guide written for AI coding agents - point your agent at the file of the package it is writing code against.

Additional sample code and usage examples are available in the test projects:
https://github.com/ellisnet/CodeBrix.WebPlatform.GameEngine/tree/main/tests

and complete sample games and demonstrations are in the samples folder:
https://github.com/ellisnet/CodeBrix.WebPlatform.GameEngine/tree/main/samples

Blueprints - how-to recipes drawn from the sample games, one file per topic, each with the code and the file it came from - start at `BLUEPRINTS-Index.md` in the repository:
https://github.com/ellisnet/CodeBrix.WebPlatform.GameEngine/blob/main/BLUEPRINTS-Index.md

## License

CodeBrix.WebPlatform.GameEngine is licensed under the Apache License 2.0 - see the
[LICENSE](https://github.com/ellisnet/CodeBrix.WebPlatform.GameEngine/blob/main/LICENSE) file.

For licensing and provenance information about the open source code included in
these packages, see [THIRD-PARTY-NOTICES.txt](https://github.com/ellisnet/CodeBrix.WebPlatform.GameEngine/blob/main/THIRD-PARTY-NOTICES.txt).
