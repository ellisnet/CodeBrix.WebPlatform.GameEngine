# The Fortune Table in the browser

A playable CardsAndDice sample: a CodeBrix.WebPlatform application whose frontend runs a small card and dice game in
WebAssembly on the CodeBrix.WebPlatform.GameEngine with its CardsAndDice package, and whose backend serves the
package's artwork. Seven tables: traditional playing cards, minimal playing cards, the tarot, the elements (cards the
game composes itself, with wrapped text), dice, a gallery of every SVG artwork the package carries, and a dealer table
with three players and a free board.

## What is here

| Folder | What it holds |
| --- | --- |
| `backend/CardsAndDiceDemo.Api` | The backend: the frontend application and the CardsAndDice artwork, registered with one line in `WireDeclarations.cs` |
| `build/CardsAndDiceDemo.BuildFrontend` | The build program of the frontend (it registers the CardsAndDice crates with one call) |
| `frontend/` | The frontend application: the game (`src/game.rs`) and its unattended walkthrough (`src/selftest`) |

The backend has no code of its own for the artwork. The one line

    [assembly: WireFileSource(typeof(CardsAndDiceFileSource), FileSourceAccess.AllowAnonymous)]

serves every card, die, symbol, sound and the catalog, and the generated client fetches them by name.

## Running it

From this folder, with the .NET SDK and Rust with the WebAssembly target installed:

    dotnet run --project build/CardsAndDiceDemo.BuildFrontend -- run

and open http://localhost:5280/ in a browser with WebGPU (a current Chrome or Edge). A browser without WebGPU shows a
"WebGPU is not available in this browser" message instead of the table.

1. The page opens on "Cards and dice are ready... please click Continue to begin". Click or tap Continue: a browser
   lets a page start its sound only after a click, tap or key on the page.
2. The traditional deck is fetched and drawn, and the CLASSIC table is ready. The other decks are fetched when their
   table is first chosen - the tarot's large artwork only when the TAROT table is. An action asked for before a deck
   is ready waits, with a progress bar, and starts by itself.

## The tables

- **CLASSIC, MINIMAL, TAROT**: SHUFFLE & DEAL, click cards to KEEP, then REPLACE the others once or BANK the score.
  Meet the target shown at the top to win. FLIP SELECTED turns the chosen cards over.
- **ELEMENTS**: the same game with two decks of COMPOSED cards - fire and water in the main deck, earth and air in a
  second deck that deals one bonus card. The game composes the 24 cards itself when the page starts, with the package's
  card composer: the element's bundled symbol, the value, the title and a description wrapped in its box, every letter
  drawn as an outline of the game's own font. The descriptions are set left (fire), centred (water and air) and right
  (earth).
- **DICE**: ROLL, click dice to HOLD, then REROLL once or BANK. The dice button switches between five six-sided dice
  with pips, a polyhedral set, five seven-sided dice and percentile dice.
- **GALLERY**: every artwork of the package, page by page; click one to see it large.
- **DEALER**: DEAL 3 EACH deals around three players one card at a time (face up, face down, face up); DEAL TO A POINT
  tosses the top card onto the free board. Click a hidden card to turn it over; drag cards between hands or anywhere
  on the board.

Everywhere: drag cards between areas, right-click a card (or press and hold it on a touch screen) to inspect it at a
larger size, and click anywhere to close the inspector. The footer turns the table's sound on and off, turns
animation down (reduced motion), changes the animation speed and resets the table. The shuffle keeps its length at
every speed, so that it stays with its sound.

Card values are simple demo rules: ranks score 1 to 13, the tarot cycles 1 to 13, dice add up their faces. The tarot
scores carry no claim about traditional meanings.

`MAINTAINER-README.txt` has the other commands, the walkthrough and how the sample is put together.

## License

The sample is licensed under the Apache License, Version 2.0, as the rest of the repository. The artwork is the
CardsAndDice package's: where each set came from and its licence are in the repository's `THIRD-PARTY-NOTICES.txt`.
The font compiled into the frontend is listed in this sample's `THIRD-PARTY-NOTICES.txt`.
