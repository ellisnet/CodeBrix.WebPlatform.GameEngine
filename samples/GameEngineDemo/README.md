# GameEngineDemo

GameEngineDemo shows the CodeBrix.WebPlatform game engine at work in the browser, one feature group per page, each page
a small game of its own with a short description and live read-outs. It is a CodeBrix.WebPlatform application: its
frontend runs the engine in WebAssembly, drawing with WebGPU and playing sound with Web Audio, and its backend serves
the demo's pictures, sounds, music, font and maps as one file source. A self-test page runs every check of the engine
in the browser and reports how many passed.

## What is here

| Folder | What it holds |
| --- | --- |
| `backend/GameEngineDemo.Assets` | The demo's files (Kenney's space pictures and sounds, the Roboto font, two music tracks, a Tiled map of the sample's own) and the file source that serves them |
| `backend/GameEngineDemo.Api` | The backend: the frontend application and the one line that serves the files |
| `build/GameEngineDemo.BuildFrontend` | The build program of the frontend |
| `frontend/` | The frontend application: one page and one game per feature group, the sample games, the self-test |
| `tests/` | The tests of the demo's files |

## Running it

From this folder, with the .NET SDK and Rust with the WebAssembly target installed:

    dotnet run --project build/GameEngineDemo.BuildFrontend -- run

and open http://localhost:5270/ in a browser with WebGPU (a current Chrome or Edge). A browser without WebGPU shows a
"WebGPU is not available" message instead of the games.

Every game opens waiting for its START ACTION: a click or tap on the game (the first page has a "Continue" button of
its own). A browser lets a page start its sound, and read a game controller, only after a click, tap or key on the
page; that one action starts both.

## The pages

| Page | What it shows |
| --- | --- |
| Start | The first run: a "Continue" splash, a ship from a texture atlas, text, a sound on Space, streamed music |
| Loop | The fixed-step loop, time, pause, stop, the start gate, the hidden page |
| Drawing | Pictures, atlas regions, shapes, polygons, transforms, clips, blend modes, a render target, text at several sizes and a missing character, Linear and NearestNeighbor presentation, letterboxing, hit regions, wrapped text boxes in each alignment and a label shrunk to fit |
| Input | The keyboard by physical key, modifiers, auto-repeat, claimed keys, the mouse and wheel, touch with tap, swipe and pinch, on-screen controls, gamepads, the action map |
| Gamepad | The live state of a real game controller under the .NET button names, and rumble |
| Sound | Sound effects with volume, pan and priority, the voice pool, buses, the music director: play, cross-fade, quantised transitions, ducks, stingers, stems, a playlist |
| Scenes | Tile layers, parallax, wrapping, an animated sprite with movement and collisions, collision boxes, the camera, zoom, split views |
| Effects | Particles, a torch with darkness, every display effect, a splash, a health bar, timers |
| Maps | A Tiled map loaded behind a loading screen and played as a platformer level |
| Mode B | The pixel-frame presenter: a picture the game draws pixel by pixel |
| Page | Fullscreen, pointer lock, the cursor, the screen wake lock, external links |
| Save | Saving a running game and restoring it into a fresh engine with the engine's public API only |
| Sample games | A slider puzzle, a coordinate-system test (all seven coordinate systems), a particle test |
| Self-test | Every check, in this browser |

`MAINTAINER-README.txt` has the other commands, the self-test and how the sample is put together.

## License

The sample is part of the CodeBrix.WebPlatform.GameEngine repository and falls under its Apache 2.0 licence. The
copied pictures, sounds and font keep their own licences; `THIRD-PARTY-NOTICES.txt` lists them.
