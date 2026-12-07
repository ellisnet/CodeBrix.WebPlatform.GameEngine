## Cultural heritage and history

\================================================================

Note on Cultural Heritage and History

\================================================================

In exploring the sacred history of ancient Mesopotamia and the important cultural heritage of the area — that, I believe, provided the foundation of cultural heritage for my own European ancestors — I wish to acknowledge the deep and ongoing pain felt by the people of Iraq (and neighboring countries) regarding the extraction of their national heritage. The early archeological excavations of sites like Uruk, Ur and Babylon occurred during a period of immense power imbalance and colonial influence. While this document references the people involved and findings of a portion of those missions, it is not an endorsement of the "heritage-looting", colonization, or cultural extraction that resulted in so many significant artifacts being removed from their homeland. I hope to not be another agent of cultural appropriation; but instead to honor the legacy of the people who have lived in the Tigris and Euphrates valleys for millennia; and I present this work with the utmost respect for their enduring connection to this history. My intent is to celebrate the numinous presence of the Divine as understood through ancient and explored through modern sources, without diminishing the modern right of Iraqis to their own cultural and historical birthright.

Also, this creative work references German archaeologists and scholars — some with documented Nazi-party ties, some who participated in Axis-aligned political activity in Iraq (notably around the 1941 Rashid Ali coup and its aftermath). No part of this creative work is intended to celebrate individuals who espoused or were aligned with Nazi ideology, or who were involved in actions against the Iraqi people.

\================================================================

The same note is printed in every Field Journal the game writes, and the game shows it on its
Credits pane.

# Goddess Temple Discovery! in the browser

Goddess Temple Discovery! is an educational cards-and-dice board game for two to four
archaeological expeditions at Warka, the ancient city of Uruk in southern Iraq, through the
twelve real pre-war campaigns of the German excavations of Eanna, the precinct of Holy Inanna.
Every find opens as an EXTRA! edition of the Warka Herald, and the whole game can be printed as a
Field Journal: a PDF of every edition the game produced.

This sample is a CodeBrix.WebPlatform application whose frontend runs the game in WebAssembly on
the CodeBrix.WebPlatform.GameEngine and its CardsAndDice add-on, and whose backend serves the art
and the fonts and builds the Field Journal. The rules live in a Rust crate of their own, with no
dependency, tested on the host.

## What is here

| Folder | What it holds |
| --- | --- |
| `backend/GoddessTempleDiscovery.Assets` | The game's vector art and its fonts, and the file source that serves them |
| `backend/GoddessTempleDiscovery.Journal` | The Field Journal: the record the frontend sends, its checks, and the PDF built from it with CodeBrix.PdfDocuments, its art drawn as vectors and its fonts embedded |
| `backend/GoddessTempleDiscovery.Api` | The backend: the frontend application, the two file sources (the game's art and fonts, the CardsAndDice artwork) and the Field Journal download |
| `build/GoddessTempleDiscovery.BuildFrontend` | The build program of the frontend |
| `frontend/` | The frontend application and its crates, among them the rules crate |
| `tests/` | The tests of the backend's libraries |

## The art and the fonts

Every picture is original vector work made for the game and is licensed under the Apache License,
Version 2.0; `backend/GoddessTempleDiscovery.Assets/Art/ART-LICENSE.md` says how it may be reused.
The traced plates name their public-domain or CC0 sources in their header comments and in
`THIRD-PARTY-NOTICES.txt`. The Merriweather and Noto Sans Cuneiform typefaces are under the SIL Open
Font License 1.1, each with its licence file beside it. Merriweather is the font of a CodeBrix font
package; Noto Sans Cuneiform is the game's own font, supplied by the sample itself, as any
application may. Both are part of this sample only.

## Running it

From this folder, with the .NET SDK and Rust with the WebAssembly target installed:

    dotnet run --project build/GoddessTempleDiscovery.BuildFrontend -- run

and open http://localhost:5260/ in a browser with WebGPU. `MAINTAINER-README.txt` has the other
commands and how the sample is put together.

## Playing it

The page loads the art and the fonts and composes every card face (a bar fills), then shows the
title: the wordmark, the dateline and Julius Jordan's passage on the descent of the heavenly powers.
The first click on the title starts the game and its sound.

- **NEW GAME** opens THE EXPEDITIONS: two to four seats, each a person or a computer (Surveyor,
  Deep Digger or Scholar), each with a team card or a name of its own with an emblem; the turns a
  season, the difficulty and an optional seed. The last setup is remembered.
- **The table**: roll with ROLL or Space; click a die (or both, for their sum), then a trench of
  the Site Row to dig it (or press 1 to 5) or a specialist of the Expedition Row to recruit; STUDY,
  SURVEY, PUBLISH and RE-ROLL as the season allows; END TURN or Space to hand on. The Worker stepper
  under the dice and a Tablet clicked in the hand add to a dig. Right-click (or press and hold on a
  touch screen) a face-up card to read it in the newspaper. GALLERY, JOURNAL and SETTINGS are on
  the table's header; MENU returns to the title.
- **The Warka Herald** opens for every find (an EXTRA! edition), every season (the front page),
  every Tablet read (the Learned Society) and every Favor of the Goddess (a notice). A page closes
  by itself after the time the settings give, unless you choose KEEP READING; Escape closes it.
- **The Field Journal** lists everything read this game; **EXPORT PDF** has the backend print the
  whole game as a PDF and your browser downloads it.
- **The Final Edition** gives the scores when the 1938/39 season ends.
- **Settings** (sounds, reduced motion, the computer teams' finds, the animation speed, how long the
  pages stay) and the last setup are kept in your browser's local storage; a browser that refuses
  it plays on with the defaults.

The card faces carry their cuneiform line, every sign drawn from the outlines of the Noto Sans
Cuneiform font the backend serves, and the Field Journal prints the signs.
