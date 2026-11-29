# BrixInvaders in the browser

BrixInvaders is an arcade game in the spirit of the classic invaders games: waves of enemy formations, bosses, power-ups,
five sectors, four difficulties and a high-score table for each. This sample is the browser version of the desktop
BrixInvaders game: a CodeBrix.WebPlatform application whose frontend runs the game in WebAssembly on the
CodeBrix.WebPlatform.GameEngine, and whose backend serves the game's pictures, fonts, sounds and music. The rules are the
desktop game's, mirrored in a Rust crate with the desktop game's own test cases.

## What is here

| Folder | What it holds |
| --- | --- |
| `backend/BrixInvaders.Assets` | The game's pictures, fonts, sounds and music, and the file source that serves them |
| `backend/BrixInvaders.Api` | The backend: the frontend application and the game's files |
| `build/BrixInvaders.BuildFrontend` | The build program of the frontend |
| `frontend/` | The frontend application and its crates, among them the rules crate |
| `tests/` | The tests of the backend and of its files |

The backend keeps nothing: the settings and the high scores are kept in the browser's local storage.

## Running it

From this folder, with the .NET SDK and Rust with the WebAssembly target installed:

    dotnet run --project build/BrixInvaders.BuildFrontend -- run

and open http://localhost:5250/ in a browser with WebGPU (a current Chrome or Edge). A browser without WebGPU shows a
"WebGPU is not available in this browser" message instead of the game.

1. The page loads the game's pictures, fonts and sounds, with a progress bar. The music is not downloaded here: it is
   streamed while it plays.
2. The game opens on a "Game loaded... click Continue to begin" screen. Click or tap CONTINUE (or press a key). A
   browser lets a page start its sound, and read a game controller, only after a click, tap or key on the page: this
   one action starts both. A game controller is not used for it.
3. The title music starts and the game shows its title menu. From here on the keyboard, a game controller or the
   touch screen drive the menus and the game. A game controller appears to the browser only after one of its buttons
   is pressed: press A once (the Settings screen shows which controllers are connected).

F11 shows the game full screen. The settings and the high scores are kept in the browser (its local storage), so they
are still there on the next visit; nothing is kept on the server. `MAINTAINER-README.txt` has the other commands, the
self-test, and how the sample is put together.

## The controls

| | Keyboard | Game controller (Classic) | Game controller (Shoulder) |
| --- | --- | --- | --- |
| Move | Left / Right, or A / D | D-pad or left stick | D-pad or left stick |
| Fire (hold for auto-fire) | Space | A | Right shoulder (RB) |
| Bomb | Shift | B | Left shoulder (LB) |
| Menus | Arrow keys, Enter, Escape | D-pad or left stick, A, B | D-pad or left stick, A, B |
| Pause | Escape | Start | Start |
| Kenney link (cards) | K | Y | Y |

The controller profile is chosen in the settings (title menu, Settings, "Gamepad buttons": Left or Right switches it).
In both profiles A confirms and B goes back in the menus; they differ only in which buttons fire and drop a bomb in
play. The button names are those of an Xbox controller; other controllers the browser reads in its standard layout
work the same way. The controller rumbles when the ship is hit, a ship is lost, a bomb goes off and a boss is
defeated, where the browser supports it (the settings' last row turns it off).

On a touch screen, on-screen controls appear as soon as the screen is touched: a stick, FIRE, BOMB and a pause button
(II) in play, a four-way pad with OK and BACK in the menus. A tap on a link (the Kenney card, the credits) opens it. The
prompts on screen follow the device used last.

## Credits

Ships, sounds and planets by Kenney - kenney.nl - CC0

The music is original to this repository and comes under its licence.

## License

The sample is licensed under the Apache License, Version 2.0, as the rest of the repository. The Kenney packs it carries
are listed, with their licence, in `THIRD-PARTY-NOTICES.txt`.
