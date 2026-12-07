================================================================================
AGENT-README: CodeBrix.WebPlatform.GameEngine.CardsAndDice
A Guide for AI Coding Agents - CONSUMING the
CodeBrix.WebPlatform.GameEngine.CardsAndDice.ApacheLicenseForever NuGet package
================================================================================

The game engine this package builds on has its own guide: AGENT-README.txt at
the root of the repository (packed into the
CodeBrix.WebPlatform.GameEngine.ApacheLicenseForever package).


OVERVIEW
========
CodeBrix.WebPlatform.GameEngine.CardsAndDice brings cards, decks, piles, dice
and an animated tabletop, on the game engine codebrix-gameengine, to the
Rust-to-WebAssembly frontend of a CodeBrix.WebPlatform application. ONE
package serves two roles:
  - for the BUILD PROGRAM: the first-party Rust crate
    codebrix-gameengine-cardsanddice, in vendored form, in one crate archive,
    with its notices, and the one call CardsAndDiceCrates.Register(), which
    registers the bundles it builds on (the GameEngine package's and the
    Animation package's) and then its own;
  - for the BACKEND: the assets assembly
    CodeBrix.WebPlatform.GameEngine.CardsAndDice.Assets, which carries the
    card and dice artwork (SVG), the table sounds (Ogg/Vorbis) and their
    catalog as embedded resources, and the file source CardsAndDiceFileSource
    that the backend serves them through with ONE line (THE BACKEND SIDE).
Target framework: .NET 10 (net10.0).

The crate codebrix-gameengine-cardsanddice (THE FRONTEND SIDE) has two parts,
as the engine has: everything but its `browser` module is plain Rust that
builds and tests on the host (cards, decks, piles, dice, layouts, the table
with its animation and its queue of steps, the texture cache's policy, the
catalog) - a game's rules can be tested without a browser; `browser` (wasm32
only) puts the table on a running engine and draws the artwork.


THE RULES OF THE PACKAGE
========================
  - EXACT PINS. The package depends on CodeBrix.WebPlatform.Core, on the
    CodeBrix.WebPlatform.GameEngine package of the same build and on
    CodeBrix.WebPlatform.WebGpu.Animation, each at EXACTLY the version it was
    built against.
  - NO ASP.NET. The assets assembly references the platform's Core only.
  - THE FILE NAME OF A FILE IS ITS CATALOG KEY. Every card, back, die, symbol
    and sound is known by its key in catalog.json - its path inside the
    artwork, with its category folder and extension
    ("playing/traditional/AS.svg", "sounds/card-shuffle.ogg") - and the file
    source serves it under exactly that name; the crate's
    AssetEntry::file_name() gives it. Names are case-sensitive.


INSTALLATION
============
    dotnet add package CodeBrix.WebPlatform.GameEngine.CardsAndDice.ApacheLicenseForever

Add it to the BUILD PROGRAM (for the crate archive; its buildTransitive
targets copy gameengine-cardsanddice-crates/ beside the program) and to the
BACKEND (for the assets assembly). The backend needs none of the crate
archives; it may leave the package's build files out:

    <PackageReference Include="CodeBrix.WebPlatform.GameEngine.CardsAndDice.ApacheLicenseForever"
                      Version="..." ExcludeAssets="build;buildTransitive" />

Licence: Apache-2.0 (PackageRequireLicenseAcceptance). The bundled artwork
keeps the licence of each set, which catalog.json names per file: CC0-1.0
(Kenney's packs, the traditional playing cards), Public-Domain (the tarot, the
Star of Ishtar) and MIT. The entries labelled "MIT" are the project's own
artwork (the simple playing cards and jokers, the card-back frames, the dice
and die faces, the value glyphs and original symbols), offered under the MIT
licence as first released in the .NET CodeBrix.Platform.GameEngine repository;
that licence's text travels with them as LICENSE-CardsAndDiceOriginalArtwork.txt
(at the package root, and served by CardsAndDiceFileSource beside the
catalog). The three card backs incorporate the public-domain Star of Ishtar
(credited in THIRD-PARTY-NOTICES.txt).


KEY NAMESPACES / USINGS
=======================
    using CodeBrix.WebPlatform.GameEngine.CardsAndDice;          // build program
    using CodeBrix.WebPlatform.GameEngine.CardsAndDice.Assets;   // backend
    using CodeBrix.WebPlatform.Core.Mapping;                     // backend: WireFileSource

The frontend (Rust):
    use codebrix_gameengine_cardsanddice::{AssetCatalog, CardsAndDiceTable, CardLayout, CardPose, Die, RectangleF, SizeF, Vector2};
    use codebrix_gameengine_cardsanddice::cards::{BuiltInDecks, PlayingCardsOptions, PlayingCardTheme, TarotOptions};
    use codebrix_gameengine_cardsanddice::table::{TableEvent, DealOptions, DealToOptions, CardSelectionMode};
    use codebrix_gameengine_cardsanddice::browser::{CardsArtwork, CardsAndDice, AttachOptions, load_table_sounds, WebCardFont};
    use codebrix_gameengine_cardsanddice::compose::{CardComposer, CardFace, CardTextAlign, TextOverflow, CardTextBox, compose_text_svg};
    // the engine and the Animation crate are re-exported:
    //   codebrix_gameengine_cardsanddice::codebrix_gameengine
    //   codebrix_gameengine_cardsanddice::browser::codebrix_webgpu_animation


THE BUILD PROGRAM SIDE
======================
    CardsAndDiceCrates.Register();     // registers the engine's crates first
    await frontend.MaterializeAsync();

Calling it again, or after GameEngineCrates.Register(), changes nothing. It
registers the GameEngine package's bundles (the engine's, and through it the
WebGpu, Graphics and Audio ones) and the Animation package's, then this
package's; the crate modes are the engine's (the engine's AGENT-README, THE
BUILD PROGRAM SIDE).


THE BACKEND SIDE
================
The backend developer writes ONE line, on the backend assembly (beside its
[assembly: WireRequestMarker] line, in WireDeclarations.cs, no namespace):

    using CodeBrix.WebPlatform.Core.Mapping;
    using CodeBrix.WebPlatform.GameEngine.CardsAndDice.Assets;

    [assembly: WireFileSource(typeof(CardsAndDiceFileSource), FileSourceAccess.AllowAnonymous)]

That line is the registration too: nothing goes in Program.cs, and the
platform's Backend package and BackendMapper know nothing about this package
(the platform's guide, FILE SOURCES, has the whole mechanism).

WHAT GETS SERVED, AND WHERE. The source's name is "cards-and-dice"
(CardsAndDiceFileSource.SourceName, the name made of the type's name). The
Backend package serves, for GET and HEAD:

    /api/file-sources/cards-and-dice                 the list of files (JSON)
    /api/file-sources/cards-and-dice/<file name>     one file

  - every card, back, die, symbol and sound under its catalog key,
    "playing/traditional/AS.svg" (image/svg+xml), "sounds/card-shuffle.ogg"
    (audio/ogg);
  - catalog.json, the catalog itself (application/json), which the crate's
    AssetCatalog::from_json reads;
  - tarot-provenance.json (application/json), the MIT licence text of the
    project's own artwork, LICENSE-CardsAndDiceOriginalArtwork.txt (the
    licence the catalog's "MIT" label names), and the licence files of the
    outside art packs, Provenance/Board-Game-Icons-License.txt and the others
    (text/plain; charset=utf-8).
  Each file has its exact length and a strong ETag made from its content;
  conditional requests answer 304, and range requests are answered for every
  file. No last-change time is sent (embedded files have none).

  BackendMapper writes the module cards_and_dice into the frontend's
  generated code (src/generated/file_sources.rs), so the frontend fetches by
  key:

    use crate::generated::file_sources::cards_and_dice;

    let catalog = cards_and_dice::bytes("catalog.json").await?;
    let svg = cards_and_dice::bytes(entry.file_name()).await?;
    let address = cards_and_dice::url("backs/royal.svg");

WHO MAY CALL is the second argument of the line, as the platform's rules
demand of every address: FileSourceAccess.AllowAnonymous (anyone - the usual
choice for game art), or FileSourceAccess.Authorize (a signed-in user; add
Policy = "<policy>" for a policy of the application's own; the backend then
needs its sign-in pieces, as the platform's guide says). Name = "<name>" on
the line gives the source another name (and so another address and module).

COMPRESSION. Off unless the backend turns on the platform's response
compression:

    builder.Services.AddPlatformBackend(options =>
    {
        options.CompressResponses = ResponseCompression.FileAnswers;
    });

  With it on, whole-file answers of the SVG files and the JSON files (and the
  list) are compressed when the browser accepts Brotli or gzip - SVG
  artwork, the tarot traces above all, shrinks to a fraction of its size.
  The Ogg sounds are compressed already and are never compressed again;
  range answers are always the file's own bytes. The generated functions need
  nothing for it: the browser decodes the answer.

SWITCHING THE ROUTE OFF, AND SERVING THE ART YOUR OWN WAY:
  - Leave the line out: nothing is served, and nothing is generated. The
    backend can use the files directly - in a [WireFile] action of its own,
    for example - through CardsAndDiceFileSource (new it; it is cheap after
    the first) or AssetCatalog.Open(key).
  - Keep the line and switch the serving off:

        builder.Services.AddPlatformBackend(options =>
        {
            options.ExcludedFileSources.Add("cards-and-dice"); // this source
            // options.ServeFileSources = false;               // or every source
        });

    The source is still made and offered by the FileSourceRegistry service
    (registry.Find("cards-and-dice").Source), so code of the backend's own can
    serve it at the same addresses (the generated functions then keep
    working) or anywhere else.

THE CATALOG IN .NET. AssetCatalog reads the same catalog.json for the
backend's own code: AssetCatalog.All (every entry, by key), Find(key),
Search(text), Open(key) (a read-only, seekable stream over the embedded
file), ReadSvg(key). AssetEntry has Key, Name, Category, Source, License,
Sha256 (of the shipped bytes) and SourceSha256 (of the original).


THE FRONTEND SIDE
=================
    [dependencies]
    codebrix-gameengine = "..."                # the engine archive's version
    codebrix-gameengine-cardsanddice = "..."   # this archive's version

THE PIECES, in the order a game meets them:

1. THE CATALOG. AssetCatalog::from_json(text) reads catalog.json (the game
   fetches it from the backend's file source like any file). Keys are the
   file names: get(key), search(q), in_category(c), keys_under(folder),
   back_keys(), tarot_keys(), sound_keys(). An entry's fit() says how its
   document is shown: Document (its own box) or NaturalSource (the Kenney
   symbols and info icons: no size stated, drawn around (0, 0)).

2. THE DECKS AND THE TABLE (browser-free). One CardsAndDiceTable holds a
   CardWorld (table.cards) of decks, piles and cards with typed ids, areas
   (a pile shown with a CardLayout: Stack, Row, Fan, Grid, Circle, Manual)
   and dice:
       let mut t = CardsAndDiceTable::new(Some(seed));
       let deck = BuiltInDecks::playing_cards(&mut t.cards, PlayingCardsOptions { seed: Some(7), ..Default::default() })?;
       let tarot = BuiltInDecks::tarot(&mut t.cards, &catalog, TarotOptions::default())?;   // needs the catalog
       let hand = t.cards.create_pile("Hand")?;
       let area = t.add_area(hand, RectangleF::from_ltrb(260.0, 200.0, 1030.0, 545.0), CardLayout::Fan)?;
       t.area_mut(area).unwrap().set_card_size(SizeF::new(130.0, 208.0))?;
       t.add_die(Die::traditional(), Vector2::new(300.0, 380.0), Some(115.0))?;
   Actions are decided at once and animated afterwards: shuffle(pile) /
   shuffle_with(pile, rng), deal(deck, pile, n, face_up), deal_to /
   deal_round_robin (one card at a time, queued), flip, rotate, roll /
   roll_to (faces decided elsewhere), gather, place_card, try_drop,
   queue_step(..). Every outcome comes from a seeded generator (the table's
   `random`, a deck's `random`): a seeded game replays identically, and the
   animation never draws a number. (The same seed does NOT give the .NET
   add-on's sequence: share orders and faces between the two as data -
   shuffle_to_order, roll_to - not seeds.) A shuffle is never refused, not
   even while that pile's riffle runs (.NET ignores that call): the pile is
   shuffled again and the riffle carries on, so what is drawn depends on the
   calls alone, never on time, the frame step or reduced motion.
   Events are QUEUES the game drains (take_events: CardClicked, DieClicked,
   InspectRequested, CardDropped, CardDealt, DiceRolled, AnimationsCompleted,
   StepReached), never callbacks.
   DRAIN THE EVENTS EVERY UPDATE. THE EVENT HOLD (hold_steps_until_events_taken,
   on by default): after a queued step that queued an event (a dealt card, a
   marker, a queued roll) the queue of steps STANDS STILL until the game has
   called take_events, so that a game reacting to an event (rolling, dealing,
   shuffling in answer) acts at the same point of the queue at any frame
   step, speed or with reduced motion. A table nobody drains stalls after its
   first dealt card. A game that only watches the events sets the field to
   false. complete_animations runs through the holds (the events pile up).
   SAVING (no save or load here, but nothing in the way): everything is
   readable and settable - the world, areas (set_next_area_id before each
   add_area gives saved ids back), dice (set_next_die_id), visuals
   (card_visual_mut), the generators (state / set_state), the queue
   (queued_steps / set_queued_steps, deals included), the card in flight
   (in_flight / set_in_flight, with its start pose), the running wait
   (step_wait / set_step_wait), the pause between deals
   (step_pause_seconds), the deals (deal_sequences / set_deal_sequences with
   DealSequence::from_parts, next_deal_sequence_id), the busy flag
   (is_completion_pending), the hold and the drag (drag_info). A save taken
   mid-deal and mid-roll restores and runs on identically (a host test of
   the crate does exactly that).
   Rules for selection and dragging: set_can_select / set_can_drag with a
   Box<dyn Fn(&CardWorld, CardId) -> bool> (share game state with it through
   an Rc<Cell<..>>). label_font names the GAME's font key for the dice labels.

3. THE ARTWORK (browser, wasm32). CardsArtwork is the store of SVG documents
   by key, shared by the page's code and the table (a cheap handle):
       let artwork = CardsArtwork::new(Some(catalog.clone()));   // or set_catalog later
       artwork.load(&keys, |key| async move { fetch_by_key(key).await }).await?;
   load fetches with the GAME's closure (the generated client of the
   backend's file source: generated::file_sources::cards_and_dice::bytes) the
   keys the store lacks, and reads each document once (the Animation
   package's DrawingSvg). add_svg(key, bytes) hands one in directly (artwork
   of the game's own). THE CRATE NEVER FETCHES. Put the store's GPU layer
   among the game canvas's layers, under the engine's:
       GameCanvas { host, under: vec![artwork.gpu_layer()], .. }
   (it draws nothing; it gives the store the canvas's GPU).

4. ATTACHING THE TABLE (.NET UseCardsAndDice):
       let mut cards = CardsAndDice::attach(table, artwork.clone(), AttachOptions::default());
   The game owns it and calls, from its Game callbacks:
       on_started:      cards.register_sounds(engine)    // the five sounds, by catalog key
       on_frame:        cards.update(engine)
       on_paused_frame: cards.update(engine)
       on_render:       cards.draw(engine, &mut list)    // between the game's own commands
   update advances the table by the engine's SIMULATED time (a pause stops
   it, and cancels a drag in progress once), hands it the frame's mouse
   (left button: press, move, release; right button: inspect) and touch (the
   first touch; a press held still for long_press_seconds of the INPUT clock -
   real time - inspects; a touch the browser cancels drops nothing; a touch
   that ends while paused, or vanishes unseen, is let go; a mouse button the
   engine reports cancelled ends the drag the same way) through
   pointer_feed::PointerFeed (browser-free: a game driving a table itself can
   use it too), and plays
   its sound requests through the engine's sound facade (sound_keys, by
   default the catalog keys; load the Ogg files into the audio engine under
   those names: load_table_sounds(&audio_engine, fetch)). draw turns
   table.frame() into the list's commands - artwork as rotated sprites of
   their textures, rectangles, circles, labels in label_font - in table units
   mapped by AttachOptions { origin, scale } - a plain offset and scale: there
   is no view (scroll or zoom camera) mapping, as the .NET add-on's layer
   overload has; a game with a moving camera maps the points itself (drive
   table.pointer with mapped points, or a PointerFeed with its own to_table).
   draw_artwork(engine, list, key, center, size, rotation, alpha, fit) draws
   any key (an inspector, a gallery). After update, drain
   cards.table.take_events() in the same frame (THE EVENT HOLD above).
   Hit testing (card_at, hover, press) follows what is DRAWN: a selected card
   is lifted unless dragged, a flipping card is squeezed across, and the card
   in flight covers what is under it (the .NET add-on tests the full width).

5. TEXTURES. Each artwork is drawn ONCE into a texture at the size the table
   needs (cards 480 pixels wide, symbols 144) by the Animation package's
   OffscreenRenderer, handed to the engine as a render target
   (codebrix_gameengine::browser::adopt_render_target) and drawn as a sprite
   from then on. A document without a stated size (a NaturalSource entry) is
   drawn through its NATURAL SOURCE (its drawn bounds joined with the origin),
   so the whole symbol lands in the texture, not its bottom-right quarter.
   The cache (cards.cache()) keeps the textures within TexturePolicy's budget
   (256 MiB by default; least recently used first out, never one shown in the
   frame); a box that needs more pixels than its texture has (an inspected
   card, a larger window) gets it drawn again larger, in steps of 1.5. The
   policy can change at any time: AttachOptions::policy is read every update
   and draw, or call cards.set_policy(engine, policy) (a lower budget evicts
   at once). Every list the cache keeps is bounded.
   Drawing is spread over frames: draw draws at most draws_per_frame waiting
   textures (default 2) each frame; until then the placeholder colour is
   drawn. To have a deck ready before it is dealt:
       let keys = cards.table.artwork_keys_for_cards(&deck_cards);   // faces and backs
       artwork.load(&keys, fetch).await?;                           // page side
       let id = cards.prepare(keys.iter().map(String::as_str));     // game side
       cards.preparation(id) -> { total, completed, error, progress(), is_complete() }
   and start the deal when it is complete (show the progress meanwhile).
   Every key of a preparation is PROTECTED from eviction while it runs and
   for TexturePolicy::preparation_grace_frames frames after it completes
   (other textures go first; only a set larger than the budget loses its
   least recently used members), so a deck prepared on another screen is
   there when its table opens - within that grace period.
   A document read again under the same key (add_svg) replaces the old one:
   the attached table lets go of the old texture at its next draw (the .NET
   RegisterSvg refuses a key twice instead). A lost GPU device replaced by a
   new one: every texture is let go and drawn again on the new device.

6. FOR A CHECK: cards.texture_of(key) -> ArtworkTexture { target, size,
   gpu_texture() }; artwork.read_pixels(texture.gpu_texture()).await (it takes
   the wgpu texture; RGBA as stored: premultiplied, sRGB-encoded);
   artwork.draw_document(&svg, source, size)
   draws a document into a texture of the caller's; artwork.stats() and
   cards.stats() count documents, textures, sounds and long presses.


TEXT ON CARDS (the card composer)
=================================
The game gives the FONT (its .ttf / .otf bytes) and the TEXT; the crate
writes the text onto a card as LETTER OUTLINES - pure shapes, one <path>, no
<text> element - with word wrap and the developer's choice of left, centre
or right alignment inside a box. What is drawn is what was measured: the box
is laid out ONCE as a paragraph (the WebGpu package's paragraph layout over
the game's font: every glyph with its exact pen position), and each glyph's
outline is written at exactly that place. No font is bundled: the font is
the game's own choice, which it carries with its licence file and credits in
its own notices. No system font is used.

    use codebrix_gameengine_cardsanddice::compose::{CardComposer, CardFace, CardTextAlign, TextOverflow,
        CardTextBox, compose_text_svg};
    use codebrix_gameengine_cardsanddice::browser::WebCardFont;      // wasm32

    let font = WebCardFont::from_bytes(ttf_bytes)?;                  // the game's font
    let symbol = String::from_utf8(cards_and_dice::bytes("symbols/original/fire.svg").await?)?;
    let mut face = CardFace::new("FIRE", Some(6));                   // title, value
    face.symbol_svg = Some(symbol);                                  // a bundled symbol, fetched by its key
    face.description = "Fire warms the hand that holds it ...".into();
    face.accent = "#f29b75".into();                                  // background "#182638" by default
    face.description_align = CardTextAlign::Left;                    // Left | Center (default) | Right
    face.description_overflow = TextOverflow::ShrinkTo(7.0);         // the default; or TextOverflow::Cut
    let card = CardComposer::new(&font).compose(&face)?;             // -> ComposedCard
    artwork.add_svg("my/fire-6", card.svg.as_bytes())?;              // then like any artwork
    let deck = world.create_deck(vec![CardDefinition::new("fire6", "Fire 6", "my/fire-6")?.with_value(6)], options)?;

THE CARD (the .NET CardComposer's: 250 x 400 user units, a framed rounded
rectangle in the background colour with the accent's outline, an inner
frame): the TITLE in CardComposer::TITLE_BOX (size 28, up to two lines,
shrunk to fit down to TITLE_MIN_SIZE, title_align), the SYMBOL's document
nested in SYMBOL_BOX (140 x 140; every fill and stroke but "none" in the
accent colour, as .NET does; editor-prefixed attributes dropped), the VALUE
in VALUE_BOX (size 48, one line), the DESCRIPTION in DESCRIPTION_BOX (size
12, wrapped, description_align; shrunk to fit down to DESCRIPTION_MIN_SIZE by
default, or TextOverflow::Cut). ComposedCard { svg, title, value,
description: TextSvg, missing } and card.description_cut(); each TextSvg {
path_data, element ("<path d=.. fill=../>"), layout: CardParagraph (lines
with text_start, text_end, x, baseline, width, broken_inside_word; every
glyph with glyph_id, x, y; height, content_width, truncated, fits), size (as
written, after shrinking), cut, missing }. Colours must be CSS hex (#rgb,
#rgba, #rrggbb, #rrggbbaa); the text never enters the SVG as markup (only as
path data), so nothing needs escaping.

TEXT ON ANY ARTWORK OF YOUR OWN: compose_text_svg(&font, text, &CardTextBox {
left, top, width, height: Some(h), size, align, max_lines, overflow,
break_anywhere, fill: "#3a2a10".into() }) -> TextSvg; put text_svg.element
inside your own <svg> document (same user units), then add_svg it.
CardTextBox::new(left, top, width, size) gives a centred box, no limit, cut
when too long, black.

HOST TESTS of a game's cards: compose::FixedAdvanceCardFont (a 1000-unit em,
every character 600 units wide, a space 250, box outlines; `missing` lists
characters it lacks) implements the same CardFont seam (layout, fit, outline,
units_per_em) without a font file; a font of the game's own may implement it
too.

MISSING GLYPHS: a character the font lacks is drawn as the font's
missing-glyph box (glyph 0, .notdef - an empty shape in a font that has
none) and is REPORTED: TextSvg::missing and ComposedCard::missing (each
character once). Choose a font that covers the game's text.


NOTICES FOR A BUILT SITE
========================
    string notices = CardsAndDiceCrates.ReadNotices();

Serve it beside the notices of the packages the crate builds on. The
outside artwork (CC0 and public-domain sets) is credited in section 2 of the
package's THIRD-PARTY-NOTICES.txt, and catalog.json - served with the art -
is its per-file manifest.


CORE API REFERENCE
==================
THE RUST CRATE codebrix_gameengine_cardsanddice (the rustdoc of the crate is
the full reference; the main items):
  cards     CardWorld (create_pile, create_deck, add_to_pile, take_card, draw,
            shuffle_pile, cut_pile, collect, set_pile_contents, shuffle_deck,
            draw_from_deck, deal_from_deck, reset_deck, discard), Deck
            (draw_pile, discard_pile, cards, pub random), CardPile, Card (pub
            face_up, rotation, selected), CardDefinition (key, name, face,
            back, value, data), BuiltInDecks (playing_cards, tarot)
  dice      Die (new(sides), d6, traditional, percentile_tens / _units,
            with_faces, roll, force_value, pub held), DieFace
  random    CardsRandom (next_u64 and the defaults), SeededRandom
  layout    CardLayout, CardPose, arrange, hit_test
  table     CardsAndDiceTable (areas, dice, actions, queued deals and steps,
            update, frame, take_events, take_sound_requests, pointer,
            cancel_drag, card_at, pub hold_steps_until_events_taken; the
            restore setters: set_queued_steps, set_in_flight, set_step_wait,
            set_step_pause_seconds, set_deal_sequences,
            set_next_deal_sequence_id, set_next_area_id, set_next_die_id,
            set_completion_pending, set_holding_for_events, set_drag_info,
            set_pointer_position, set_drop_target), TableArea, TableDie,
            TableEvent, TableSound, DealOptions, DealToOptions, DealAnimation,
            DealSequence (from_parts), FlightInfo, StepWait, DragInfo,
            QueuedStep, CardSelectionMode, TableStyle, MAX_PENDING_EVENTS
  pointer_feed  PointerFeed (feed), PointerFeedOptions, PointerFrame,
            PointerFeedOutcome, HeldContact: the engine's mouse and touch of a
            frame turned into the table's pointer calls
  artwork   ArtworkTextures (the seam), ArtworkCache (is_protected,
            set_policy, take_evicted, ...), TexturePolicy (budget_bytes,
            max_dimension, size_step, preparation_grace_frames), PixelSize,
            PreparationId, ArtworkPreparation
  catalog   AssetCatalog, AssetEntry (fit, file_name), ArtworkFit,
            die_shape_key
  geometry  the engine's Vector2, SizeF, RectangleF, Color (re-exported)
  browser   (wasm32) CardsArtwork (new, set_catalog, gpu_layer, set_gpu,
            add_svg, load, missing, contains, document, fit_of, failure,
            stats, draw_document, read_pixels, set_svg_options,
            device_generation, take_replaced),
            CardsAndDice (attach, update, draw, draw_artwork, prepare,
            preparation, cancel_preparation, register_sounds, clear_textures,
            set_policy, pointer_feed, cache, texture_of, texture_size,
            table_point, playfield_point, stats; pub table, artwork, options,
            sound_keys), AttachOptions
            (origin, scale, draws_per_frame, long_press_seconds,
            long_press_slop, placeholder, policy), ArtworkTexture,
            ArtworkStats, AttachStats, load_table_sounds

THE .NET SIDE:
CardsAndDiceCrates (static class, namespace
CodeBrix.WebPlatform.GameEngine.CardsAndDice)
    const string BundleName        "gameengine-cardsanddice"
    const string PackageId         "CodeBrix.WebPlatform.GameEngine.CardsAndDice.ApacheLicenseForever"
    const string AssemblyName      "CodeBrix.WebPlatform.GameEngine.CardsAndDice"
    const string CrateName         "codebrix-gameengine-cardsanddice"
    const string FolderName        "gameengine-cardsanddice-crates"
    const string ArchiveFileName   "gameengine-cardsanddice-crates.zip"
    const string NoticesFileName   "THIRD-PARTY-NOTICES-GameEngineCardsAndDiceCrates.txt"
    static string PackageVersion
    static void Register()         the GameEngine bundles, the Animation
                                   bundle, then this package's
    static string GetDirectory / GetArchivePath / GetNoticesPath
                  (string applicationBaseDirectory = null)
    static string ReadNotices(string applicationBaseDirectory = null)

CardsAndDiceFileSource (sealed class : IFileSource, namespace
CodeBrix.WebPlatform.GameEngine.CardsAndDice.Assets)
    const string SourceName        "cards-and-dice"
    CardsAndDiceFileSource()       public, no parameters; the first instance
                                   in a process reads every embedded file once
                                   for the ETags, later ones share that
    IReadOnlyList<FileSourceFile> ListFiles()          ordinal order of name
    FileSourceFile FindFile(string name)               null when there is none
    ValueTask<Stream> OpenReadAsync(string name, CancellationToken token)
                                   read-only, seekable, at its start, of the
                                   listed length; null when there is none
    Thread-safe: one instance serves every request.

AssetCatalog (static class, same namespace)
    static IReadOnlyList<AssetEntry> All               sorted by key
    static AssetEntry Find(string key)                 null when there is none
    static IEnumerable<AssetEntry> Search(string query)
                                   key or name contains it, ignoring case
    static Stream Open(string key)                     KeyNotFoundException
    static string ReadSvg(string key)

AssetEntry (sealed record, same namespace)
    string Key, Name, Category, Source, License, Sha256, SourceSha256

CardsAndDiceAssets (static class, same namespace)
    const string AssemblyName      "CodeBrix.WebPlatform.GameEngine.CardsAndDice.Assets"
    const string ResourcePrefix    "cardsdice/"   (resource name = prefix + file name)
    const string CatalogFileName   "catalog.json"
    const string TarotProvenanceFileName  "tarot-provenance.json"
    const string ProvenanceFolder  "Provenance"
    static IReadOnlyList<string> ResourceNames       ordinal order
    static IReadOnlyList<string> FileNames           ordinal order
    static string ResourceNameOf(string fileName)


COMPLETE EXAMPLES
=================
    using CodeBrix.WebPlatform.FrontendBuilder;
    using CodeBrix.WebPlatform.GameEngine.CardsAndDice;

    CardsAndDiceCrates.Register();
    await new PlatformFrontend(options).MaterializeAsync();

The frontend's game (the sample CardsAndDiceDemo is a whole one):

    use codebrix_gameengine_cardsanddice::browser::{AttachOptions, CardsAndDice, CardsArtwork};
    use codebrix_gameengine_cardsanddice::cards::{BuiltInDecks, PlayingCardsOptions};
    use codebrix_gameengine_cardsanddice::{CardLayout, CardsAndDiceTable, RectangleF};
    use codebrix_gameengine::draw::DrawList;
    use codebrix_gameengine::{Engine, FrameTime, Game};

    struct Table { cards: CardsAndDice, list: DrawList }

    impl Game for Table {
        fn on_started(&mut self, e: &mut Engine, _: codebrix_gameengine::engine::StartAction) { self.cards.register_sounds(e); }
        fn on_frame(&mut self, e: &mut Engine, _: &FrameTime) {
            self.cards.update(e);
            // EVERY frame: the queue of steps holds until the events are taken.
            for event in self.cards.table.take_events() { /* the game's rules */ }
        }
        fn on_paused_frame(&mut self, e: &mut Engine, _: &FrameTime) { self.cards.update(e); }
        fn on_render(&mut self, e: &mut Engine, _: &FrameTime) {
            self.list.clear();
            self.cards.draw(e, &mut self.list);
            let s = self.list.publish();
            e.submit(10, s);
        }
    }

    // the page: the store, the game, the canvas with the store's GPU layer
    let artwork = CardsArtwork::new(None);
    let mut t = CardsAndDiceTable::new(Some(7));
    t.label_font = Some("ui".into());                     // a font the game added to the host
    let deck = BuiltInDecks::playing_cards(&mut t.cards, PlayingCardsOptions::default())?;
    let draw = t.cards.deck(deck).unwrap().draw_pile();
    t.add_area(draw, RectangleF::from_ltrb(40.0, 200.0, 220.0, 510.0), CardLayout::Stack)?;
    let keys = t.artwork_keys_for_cards(&t.cards.deck(deck).unwrap().cards().to_vec());
    let cards = CardsAndDice::attach(t, artwork.clone(), AttachOptions::default());
    let host = GameHost::new(config, Table { cards, list: DrawList::new() });
    // rsx! { GameCanvas { host, under: vec![artwork.gpu_layer()], canvas_class: "..." } }
    // async: artwork.load(&keys, |k| async move { cards_and_dice::bytes(&k).await.map_err(|e| e.message()) }).await

The backend (WireDeclarations.cs; the rest of the backend is as usual):

    using CodeBrix.WebPlatform.Core.Mapping;
    using CodeBrix.WebPlatform.GameEngine.CardsAndDice.Assets;

    [assembly: WireRequestMarker("...")]   // as every platform backend has
    [assembly: WireFileSource(typeof(CardsAndDiceFileSource), FileSourceAccess.AllowAnonymous)]


MINIMUM VIABLE PROJECT TEMPLATE
===============================
The build program references CodeBrix.WebPlatform.FrontendBuilder and this
package at the versions this package pins; the backend references this
package; the frontend's Cargo.toml names codebrix-gameengine and
codebrix-gameengine-cardsanddice (and dioxus, for its components) at the
versions the archives carry. samples/CardsAndDiceDemo in the repository is
the template.


PERFORMANCE TIPS
================
  - The assets assembly is never compiled into the WebAssembly file.
  - The assets assembly is large (the tarot traces make up most of it). The
    backend serves straight from the loaded assembly: nothing is extracted
    to disk, and after start-up no copy of the files is held in memory.
  - Fetch only what the table shows: the catalog first, then the cards of the
    deck in play. Load the tarot set lazily.
  - Turn on CompressResponses (THE BACKEND SIDE) for a site that serves the
    SVG art over a slow link.
  - Prepare a deck while the player is still on another screen (load, then
    prepare): the playing-card decks and the dice cost little; the tarot's
    documents are large (nearly all of the artwork's bytes, and seconds to
    fetch, read and draw as a whole deck), so start them only when that table
    is chosen, and show the preparation's progress.
  - Raise AttachOptions::draws_per_frame to prepare faster at the cost of
    longer frames; lower it to keep the frame rate while preparing.
  - The texture budget is what the GPU holds for the cards: a game that shows
    several large decks at once may need a larger TexturePolicy::budget_bytes
    (each card texture is about 1.3 MiB, a tarot card about 1.6 MiB).


COMMON PITFALLS TO AVOID
========================
  - Not draining table.take_events() every update: the queue of steps holds
    after each dealt card, marker or queued roll until the events are taken
    (THE EVENT HOLD), so the deal stops after its first card. Fix: drain them
    every frame, or set hold_steps_until_events_taken = false for a game that
    only watches.
  - Expecting the same seed to give the .NET add-on's cards or dice: the
    generators differ. Share decided orders and faces as data instead.
  - Ending a drag of your own on MouseEventKind::ButtonReleased only (a game
    that drives a table itself, without PointerFeed): a mouse button the
    browser cancelled, or one let go when the focus left the canvas, arrives
    as ButtonCancelled. Fix: cancel_drag() on it (PointerFeed does), as for a
    cancelled touch.
  - Referencing the package from the backend only: the crate archive is
    copied beside the program that references it. Fix: reference it from the
    build program too.
  - Putting the [assembly: WireFileSource(...)] line in the build program or
    in a library: it belongs on the BACKEND assembly (the one the request
    marker is on). Elsewhere nothing is served and no module is generated.
  - Asking for a file by a name of another case, or with a leading "/" or the
    "cardsdice/" resource prefix: names are the catalog keys exactly
    ("playing/traditional/AS.svg"). A wrong name answers 404.
  - Expecting ExcludedFileSources to take the type's name: it takes the
    source's name, "cards-and-dice".
  - Forgetting the store's GPU layer: without artwork.gpu_layer() among the
    canvas's layers nothing is ever drawn into a texture (every card shows
    the placeholder). Put it UNDER the engine's layer (GameCanvas's `under`).
  - Preparing keys whose documents are not loaded: the preparation fails
    with "not loaded". load first, then prepare.
  - Calling cards.update only from on_frame: while paused the drag is not
    cancelled and the sounds asked for wait. Call it from on_paused_frame too.
  - Calling update from on_fixed_update: the table's time is per frame; call
    it once per frame.
  - Labels without a font: set table.label_font to a font key the game added
    (host.fonts().add_font). There is no system font; without one the dice
    labels are not drawn (warned once).
  - Calling CardsArtwork::load from inside a Game callback: it is async and
    belongs to the page's code (the host is busy inside callbacks); hand the
    game's wishes to the page (a shared queue) as the sample does.
  - Drawing INTO an artwork texture's render target with begin_target: it is
    the texture the store drew; draw it with image_target only.
  - Composing cards before you have a font: the composer needs the game's
    font bytes (WebCardFont::from_bytes); there is no default font.
  - Ignoring ComposedCard::missing: characters the font lacks are drawn as its
    missing-glyph box. Use a font that covers the text.
  - Text in a language written without spaces (Chinese, Japanese, Thai) with
    break_anywhere off: the text is one long word broken inside itself and
    reported as cut. Set CardFace::break_anywhere / CardTextBox::break_anywhere.
  - Expecting hyphens, justified lines or reordered right-to-left runs: there
    are none; a word wider than the box is broken inside itself (cut).
  - Expecting the description to keep its size: by default it SHRINKS (to
    DESCRIPTION_MIN_SIZE); read card.description.size, or choose
    TextOverflow::Cut and read card.description_cut().


WHAT THIS PACKAGE DOES NOT DO
=============================
  - No game controller of its own (the engine has one).
  - No separate package for the artwork: it is in this package's assets
    assembly.
  - No ASP.NET.
  - No fetching in the crate: the game fetches (by catalog key) and hands the
    bytes in.
  - No font of its own: composed cards (TEXT ON CARDS) are written in the
    font the game supplies, and the bundled artwork is pure shapes (no file
    has a <text> element); a game's own SVG that carries <text> needs
    set_svg_options with the game's font bytes.
  - The card composer's text: no hyphenation, no full justification, no
    reordering of mixed-direction text on one line, no fallback font (a
    character the font lacks is its missing-glyph box, reported).
  - No look or sound is judged by the tests: the self-test checks state,
    counts, pixels against reference drawings and times.


WORKING EXAMPLES ON GITHUB
==========================
  - https://github.com/ellisnet/CodeBrix.WebPlatform.GameEngine/blob/main/tests/CodeBrix.WebPlatform.GameEngine.CardsAndDice.Tests/CardsAndDiceCratesTests.cs
  - https://github.com/ellisnet/CodeBrix.WebPlatform.GameEngine/blob/main/tests/CodeBrix.WebPlatform.GameEngine.CardsAndDice.Assets.Tests/CardsAndDiceFileSourceTests.cs
    (the file source, and the one line read back as the Backend package reads it)
  - https://github.com/ellisnet/CodeBrix.WebPlatform.GameEngine/blob/main/tests/CodeBrix.WebPlatform.GameEngine.CardsAndDice.Assets.Tests/AssetCatalogTests.cs
  - https://github.com/ellisnet/CodeBrix.WebPlatform.GameEngine/tree/main/samples/CardsAndDiceDemo
    (the whole game: backend line, build program, the frontend's table on the
    engine, lazy decks, and its unattended walkthrough)
  - https://github.com/ellisnet/CodeBrix.WebPlatform.GameEngine/blob/main/tests/CodeBrix.WebPlatform.GameEngine.CardsAndDice.Tests/Materialize/frontend-main.rs
    (every frontend piece, compiled for wasm32 by the package's tests)


QUICK REFERENCE CARD
====================
    build program:  CardsAndDiceCrates.Register();  then MaterializeAsync
    frontend:       codebrix-gameengine-cardsanddice = "<archive's version>"
    backend:        [assembly: WireFileSource(typeof(CardsAndDiceFileSource),
                        FileSourceAccess.AllowAnonymous)]
    served at:      /api/file-sources/cards-and-dice/<catalog key>
    frontend fetch: cards_and_dice::bytes(entry.file_name()).await
    store:          let art = CardsArtwork::new(Some(catalog)); art.load(&keys, fetch).await
    canvas:         GameCanvas { host, under: vec![art.gpu_layer()], .. }
    attach:         let mut cards = CardsAndDice::attach(table, art, AttachOptions::default());
    each frame:     cards.update(engine)  (on_frame + on_paused_frame)
                    cards.draw(engine, &mut list)  (on_render)
    deck ready:     let id = cards.prepare(keys); cards.preparation(id)
    sounds:         load_table_sounds(&audio, fetch); cards.register_sounds(engine)
    switch off:     options.ExcludedFileSources.Add("cards-and-dice")
    notices:        CardsAndDiceCrates.ReadNotices()
    text on cards:  let card = CardComposer::new(&WebCardFont::from_bytes(ttf)?).compose(&face)?;
                    art.add_svg(key, card.svg.as_bytes())?;  compose_text_svg(&font, text, &box)


================================================================================
END OF AGENT-README
================================================================================
