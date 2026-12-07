# CodeBrix.WebPlatform.GameEngine Blueprints: Game graphics and text

These recipes cover what a game built on CodeBrix.WebPlatform.GameEngine puts
on the screen and how. Most drawing is plain data: the game clears a draw list,
adds pictures, shapes, text and hit regions to it, and submits a published
snapshot at a z order, with transforms, clips, blend modes and render targets
for the cases that need them. Around that sit the fixed playfield the engine
letterboxes into any canvas, pictures loaded from texture atlases or made in
code, and fonts that arrive as bytes - with text drawn one line at a time,
wrapped in a box, shrunk to fit, spaced out letter by letter, or turned into
vector paths for an SVG document. The fonts are the application's to choose:
an application may supply and use fonts of its own, which is intended and
supported, while the libraries use only fonts that ship in a CodeBrix.* NuGet
package.

The engine also draws a world of its own: scenes of tile layers with parallax
and collisions, animated sprites with gravity, cameras that follow and zoom,
split views, seven coordinate systems, maps imported from the Tiled editor,
particles, lights and darkness, display effects, splash overlays and health
bars. The later recipes come from complete games: a painter per screen opened
by a screen director, shared menu furniture, a backdrop and a splash that are
pure functions of time, a heads-up display read from the rules crate, buttons
enabled from the rules engine's legal actions, and credits kept as data. The
last recipe hands the whole frame to the game, which renders every pixel into
a byte buffer itself.

Reach for this file when you are deciding how a frame is built, when text or
pictures do not appear where you expect, or when you want the engine to draw a
tile world rather than drawing everything yourself. Cards and dice drawn by the
CardsAndDice add-in have a file of their own.

This file is one of the CodeBrix.WebPlatform.GameEngine blueprints. The [index](BLUEPRINTS-Index.md)
lists every recipe across all of the blueprint files and explains the
conventions the code blocks follow.

## Recipes in this file

- [Build a draw list every frame and submit it](#build-a-draw-list-every-frame-and-submit-it)
- [Draw each frame into three z-ordered draw lists and submit them to the engine](#draw-each-frame-into-three-z-ordered-draw-lists-and-submit-them-to-the-engine)
- [Draw pictures from an atlas plain, rotated, tinted and faded](#draw-pictures-from-an-atlas-plain-rotated-tinted-and-faded)
- [Draw shapes: rounded and outlined rectangles, circles, lines and polygons](#draw-shapes-rounded-and-outlined-rectangles-circles-lines-and-polygons)
- [Turn a group of drawings with a transform and cut them with a clip](#turn-a-group-of-drawings-with-a-transform-and-cut-them-with-a-clip)
- [Blend with Additive and Multiply](#blend-with-additive-and-multiply)
- [Draw a small scene into a render target and show it several times](#draw-a-small-scene-into-a-render-target-and-show-it-several-times)
- [Keep the game's colours in one ARGB palette](#keep-the-games-colours-in-one-argb-palette)
- [Read what the renderer did last frame](#read-what-the-renderer-did-last-frame)
- [Fix the playfield in world units and let the engine letterbox it](#fix-the-playfield-in-world-units-and-let-the-engine-letterbox-it)
- [Fix the playfield size and switch between smooth and sharp scaling at run time](#fix-the-playfield-size-and-switch-between-smooth-and-sharp-scaling-at-run-time)
- [Load a texture atlas into the engine's image library](#load-a-texture-atlas-into-the-engines-image-library)
- [Register atlas frames and loose pictures under one image key each](#register-atlas-frames-and-loose-pictures-under-one-image-key-each)
- [Name atlas frames and asset keys with constants and small builder functions](#name-atlas-frames-and-asset-keys-with-constants-and-small-builder-functions)
- [Keep the picture of every game object in one sprite catalog](#keep-the-picture-of-every-game-object-in-one-sprite-catalog)
- [Make pictures in code and register them as textures and tilesheets](#make-pictures-in-code-and-register-them-as-textures-and-tilesheets)
- [Show the game canvas only once its font is in](#show-the-game-canvas-only-once-its-font-is-in)
- [Compile the game's font into the frontend and use it for the HUD, the table's labels and composed cards](#compile-the-games-font-into-the-frontend-and-use-it-for-the-hud-the-tables-labels-and-composed-cards)
- [Give the engine the game's fonts from bytes, and read the same fonts as glyph outlines](#give-the-engine-the-games-fonts-from-bytes-and-read-the-same-fonts-as-glyph-outlines)
- [Draw text at several sizes, rotated, and know what a missing character does](#draw-text-at-several-sizes-rotated-and-know-what-a-missing-character-does)
- [Wrap a paragraph in a box and shrink a label to fit](#wrap-a-paragraph-in-a-box-and-shrink-a-label-to-fit)
- [Draw letter-spaced text one character at a time](#draw-letter-spaced-text-one-character-at-a-time)
- [Set text as vector paths through a glyph-source seam](#set-text-as-vector-paths-through-a-glyph-source-seam)
- [Build a scene of tile layers with parallax, wrapping, blocking tiles and a trigger](#build-a-scene-of-tile-layers-with-parallax-wrapping-blocking-tiles-and-a-trigger)
- [Add an animated sprite with gravity that collides with the tiles](#add-an-animated-sprite-with-gravity-that-collides-with-the-tiles)
- [Make the camera follow the player inside the world's bounds, and zoom](#make-the-camera-follow-the-player-inside-the-worlds-bounds-and-zoom)
- [Show the collision boxes while debugging](#show-the-collision-boxes-while-debugging)
- [Split the screen into two views with their own cameras](#split-the-screen-into-two-views-with-their-own-cameras)
- [Use the seven coordinate systems and pick the cell under the pointer](#use-the-seven-coordinate-systems-and-pick-the-cell-under-the-pointer)
- [Import a Tiled map with an external tile set and read its spawn points](#import-a-tiled-map-with-an-external-tile-set-and-read-its-spawn-points)
- [Emit particles on a layer and burst them where the player clicks](#emit-particles-on-a-layer-and-burst-them-where-the-player-clicks)
- [Draw a free particle surface yourself and change every emitter's rate](#draw-a-free-particle-surface-yourself-and-change-every-emitters-rate)
- [Turn game events into particle bursts on an engine particle surface](#turn-game-events-into-particle-bursts-on-an-engine-particle-surface)
- [Draw short-lived impact flashes from hit events](#draw-short-lived-impact-flashes-from-hit-events)
- [Light the world with a torch and darken it around the light](#light-the-world-with-a-torch-and-darken-it-around-the-light)
- [Run display effects on a view: fades, slides, fills, zooms and an earthquake](#run-display-effects-on-a-view-fades-slides-fills-zooms-and-an-earthquake)
- [Show a splash overlay and a health bar over a sprite](#show-a-splash-overlay-and-a-health-bar-over-a-sprite)
- [Give every screen its own painter, opened by a screen director](#give-every-screen-its-own-painter-opened-by-a-screen-director)
- [Share overlay furniture: panels, headings, menu rows, footers, messages](#share-overlay-furniture-panels-headings-menu-rows-footers-messages)
- [Draw a scrolling backdrop and parallax stars as a pure function of time](#draw-a-scrolling-backdrop-and-parallax-stars-as-a-pure-function-of-time)
- [Compose a timed splash from sprites and text with fades](#compose-a-timed-splash-from-sprites-and-text-with-fades)
- [Paint a heads-up display and stage banners from the running simulation](#paint-a-heads-up-display-and-stage-banners-from-the-running-simulation)
- [Enable HUD buttons from the rules engine's legal actions](#enable-hud-buttons-from-the-rules-engines-legal-actions)
- [Keep credits as styled data lines that painters and tests both read](#keep-credits-as-styled-data-lines-that-painters-and-tests-both-read)
- [Make a clickable credits card and credits screen out of hit regions](#make-a-clickable-credits-card-and-credits-screen-out-of-hit-regions)
- [Draw every pixel yourself with the pixel-frame presenter](#draw-every-pixel-yourself-with-the-pixel-frame-presenter)

## Related blueprints

- [BLUEPRINTS-CardsAndDice.md](BLUEPRINTS-CardsAndDice.md) - the CardsAndDice table drawn inside the same draw list, its artwork store and its composed card faces
- [BLUEPRINTS-GameHostingAndLoop.md](BLUEPRINTS-GameHostingAndLoop.md) - the Game callbacks these draw lists are built in and the start action
- [BLUEPRINTS-GameRulesCratesAndState.md](BLUEPRINTS-GameRulesCratesAndState.md) - the fixed step that advances the rules these pictures show
- [BLUEPRINTS-InputAndControls.md](BLUEPRINTS-InputAndControls.md) - the pointer, keyboard and gamepad input that hit regions and cameras answer to
- [BLUEPRINTS-SavesSettingsAndAssets.md](BLUEPRINTS-SavesSettingsAndAssets.md) - fetching the atlases, fonts and maps these recipes draw from, and saving what the scene holds
- [BLUEPRINTS-TestingGames-InPageSelfTests.md](BLUEPRINTS-TestingGames-InPageSelfTests.md) - in-page self-tests that read pixels back and check the drawing
- [BLUEPRINTS-TestingGames-RulesAndBackendTests.md](BLUEPRINTS-TestingGames-RulesAndBackendTests.md) - host tests of what the game crate draws, with no browser
- [BLUEPRINTS-NotYetCovered.md](BLUEPRINTS-NotYetCovered.md) - the engine's drawing features no sample uses yet

---

## Draw lists

### Build a draw list every frame and submit it

**Also seen in.** CodeBrix.WebPlatform.GameEngine/samples/BrixInvaders/frontend/crates/brixinvaders-game/src/rendering

**When you want this.** Everything a game draws that is not the engine's world (HUD, menus, its
own pictures). Drawing is plain data: the game rebuilds a `DrawList` from its state each
frame and submits a published snapshot with a z order.

**The shape.** The game owns a `DrawList` field, calls `clear()` at the start of `on_render`,
adds commands, then `engine.submit(z, list.publish())`. The world is drawn at z 0; the demo
puts its HUD at 10. A tiny helper module holds the font key and read-out lines.

**Code.**

```rust
// From CodeBrix.WebPlatform.GameEngine/samples/GameEngineDemo/frontend/src/games/hud.rs
//! Lines of text over a game (the demo's read-outs inside the canvas), in the font every host gets as "ui".

use codebrix_gameengine::draw::{DrawList, TextAlign, TextOptions};
use codebrix_gameengine::ids::FontKey;
use codebrix_gameengine::math::Color;

/// The key every demo host's font is added under.
pub const UI: &str = "ui";

/// The demo's font key.
pub fn ui() -> FontKey {
    FontKey::new(UI)
}

/// A line of text, left-aligned, its middle at `y`.
pub fn line(list: &mut DrawList, text: &str, x: f32, y: f32, size: f32, color: Color) {
    list.text(text, x, y, &ui(), size, color, TextOptions { align: TextAlign::Left, ..TextOptions::default() });
}

/// Read-out lines from the top left, 11 px apart, 9 px high.
pub fn lines(list: &mut DrawList, lines: &[String]) {
    for (i, l) in lines.iter().enumerate() {
        line(list, l, 6.0, 8.0 + i as f32 * 11.0, 9.0, Color::rgb(220, 230, 255));
    }
}
```

**Watch for.**
- Coordinates are playfield pixels, y down; x, y is the CENTRE of an image, rectangle and hit
  region, and for text the alignment point with y at the middle of the line.
- Reuse the list (`clear` and rebuild): `publish()` hands out a cheap snapshot (PERFORMANCE
  TIPS).
- Every list starts fresh: identity transform, no clip, Alpha blend.

### Draw each frame into three z-ordered draw lists and submit them to the engine

**Also seen in.** the engine's AGENT-README, DRAWING (draw lists, `submit`)

**When you want this.** A 2D game with a world (backdrop and objects), engine
particles that must sit between the world and the interface, and an overlay
(HUD, menus, cards, clickable links) over everything.

**The shape.** A `FrameLists` struct owns three engine `DrawList`s, the
`DrawImageLibrary` every picture is drawn from, and the two font keys. Each
render clears all three, the painters add to them, and `publish()` turns them
into snapshots that `on_render` submits at fixed z-orders. Small helpers take
the game's own units (f64 coordinates in playfield pixels, ARGB colours) and
convert to the engine's.

**Code.**

```rust
// From CodeBrix.WebPlatform.GameEngine/samples/BrixInvaders/frontend/crates/brixinvaders-game/src/rendering/frame.rs
/// The world list's z order in the engine's frame output.
pub const WORLD_Z: i32 = 10;

/// The particle list's z order.
pub const PARTICLES_Z: i32 = 50;

/// The overlay list's z order.
pub const OVERLAY_Z: i32 = 100;
```

```rust
// From CodeBrix.WebPlatform.GameEngine/samples/BrixInvaders/frontend/crates/brixinvaders-game/src/rendering/frame.rs
/// The frame's lists and picture library (see the module documentation).
#[derive(Debug)]
pub struct FrameLists {
    /// The world list.
    pub world: DrawList,
    /// The particle list (filled by the game from the engine's particle surface).
    pub particles: DrawList,
    /// The overlay list.
    pub overlay: DrawList,
    /// The pictures (atlas frames and loose pictures, by image key).
    pub images: DrawImageLibrary,
    /// The regular font face.
    pub font: FontKey,
    /// The thin font face.
    pub thin_font: FontKey,
}

impl Default for FrameLists {
    fn default() -> Self {
        FrameLists::new(DrawImageLibrary::new())
    }
}

impl FrameLists {
    /// Empty lists over a picture library, writing with the two Kenney faces.
    pub fn new(images: DrawImageLibrary) -> FrameLists {
        FrameLists {
            world: DrawList::with_capacity(1024),
            particles: DrawList::with_capacity(1024),
            overlay: DrawList::with_capacity(512),
            images,
            font: FontKey::new(keys::fonts::FUTURE),
            thin_font: FontKey::new(keys::fonts::FUTURE_THIN),
        }
    }

    /// Starts a new frame on every list.
    pub fn clear(&mut self) {
        self.world.clear();
        self.particles.clear();
        self.overlay.clear();
    }

    /// Publishes the three lists: (world, particles, overlay).
    pub fn publish(&mut self) -> (DrawListSnapshot, DrawListSnapshot, DrawListSnapshot) {
        (self.world.publish(), self.particles.publish(), self.overlay.publish())
    }
```

```rust
// From CodeBrix.WebPlatform.GameEngine/samples/BrixInvaders/frontend/crates/brixinvaders-game/src/game.rs
        let (world, particles, overlay) = self.frame.publish();
        engine.submit(WORLD_Z, world);
        engine.submit(PARTICLES_Z, particles);
        engine.submit(OVERLAY_Z, overlay);
```

The drawing helpers: a picture by key in a box (aspect kept), rotated and
faded; a tinted picture; a rectangle; text with a face, size, colour and
alignment; and a clickable region whose id is what a click opens or does:

```rust
// From CodeBrix.WebPlatform.GameEngine/samples/BrixInvaders/frontend/crates/brixinvaders-game/src/rendering/frame.rs
    /// Draws a picture by image key, centred on x, y in a w x h box (aspect kept), turned
    /// clockwise by `rotation` degrees, at `alpha`. A key the library lacks draws nothing (the
    /// library records the miss).
    #[allow(clippy::too_many_arguments)]
    pub fn image(&mut self, layer: Layer, key: &str, x: f64, y: f64, width: f64, height: f64, rotation: f64, alpha: f64) {
        let (list, images) = self.list(layer);
        let options = ImageOptions { rotation: rotation as f32, alpha: alpha.clamp(0.0, 1.0) as f32, ..ImageOptions::default() };
        list.image(images, key, None, x as f32, y as f32, width as f32, height as f32, options);
    }
```

```rust
// From CodeBrix.WebPlatform.GameEngine/samples/BrixInvaders/frontend/crates/brixinvaders-game/src/rendering/frame.rs
    /// Writes one line of text in the overlay; y is the middle of the line.
    #[allow(clippy::too_many_arguments)]
    pub fn text(&mut self, text: &str, x: f64, y: f64, face: Face, size: f64, argb: u32, align: TextAlign, alpha: f64) {
        let font = match face {
            Face::Future => self.font.clone(),
            Face::Thin => self.thin_font.clone(),
        };
        let options = TextOptions { align, alpha: alpha.clamp(0.0, 1.0) as f32, rotation: 0.0 };
        self.overlay.text(text, x as f32, y as f32, &font, size as f32, color(argb), options);
    }

    /// Writes centred text in the overlay at full opacity.
    pub fn centred(&mut self, text: &str, x: f64, y: f64, face: Face, size: f64, argb: u32) {
        self.text(text, x, y, face, size, argb, TextAlign::Center, 1.0);
    }

    /// Adds a clickable region to the overlay, centred on x, y, whose id is what a click opens
    /// or does.
    pub fn hit_region(&mut self, x: f64, y: f64, width: f64, height: f64, id: &str) {
        self.overlay.hit_region(x as f32, y as f32, width as f32, height as f32, id);
    }
```

**Watch for.**
- A key the picture library lacks draws nothing and is recorded as missing;
  tests and the self-test assert the missing list is empty.
- Text is written with a `FontKey` whose name is the key the loader gave the
  font to the host's text facility (the manifest key).
- Allocate the lists with a capacity once and `clear()` them each frame;
  they are reused, not rebuilt.
- The engine draws the on-screen touch controls itself at its own z-order
  above these lists.

### Draw pictures from an atlas plain, rotated, tinted and faded

**Also seen in.** CodeBrix.WebPlatform.GameEngine/samples/BrixInvaders/frontend/crates/brixinvaders-game/src/rendering

**When you want this.** Sprites on screen without a scene: a ship, an enemy, a meteor.

**The shape.** `list.image(&engine.managers.images, key, Some(frame), x, y, w, h, ImageOptions)`;
`ImageOptions` carries `rotation` (degrees clockwise), `tint`, `alpha` and `fit`. The page
loaded the atlas under the key `SHEET` first.

**Code.**

```rust
// From CodeBrix.WebPlatform.GameEngine/samples/GameEngineDemo/frontend/src/games/drawing.rs
    fn on_render(&mut self, engine: &mut Engine, _frame: &FrameTime) {
        let images = &engine.managers.images;
        let l = &mut self.list;
        l.clear();
        // The playfield's own backdrop (the letterbox bars around it are the clear colour).
        let size = engine.render_size().unwrap_or(codebrix_gameengine::math::Size::new(WIDTH as i32, HEIGHT as i32));
        l.rectangle(size.width as f32 / 2.0, size.height as f32 / 2.0, size.width as f32, size.height as f32, BACKDROP, RectangleOptions::default());
        // Pictures from the atlas: plain, rotated, tinted, faded.
        l.image(images, SHEET, Some("playerShip1_blue.png"), 30.0, 30.0, 40.0, 30.0, ImageOptions::default());
        l.image(images, SHEET, Some("enemyRed1.png"), 75.0, 30.0, 36.0, 30.0, ImageOptions { rotation: self.angle, ..ImageOptions::default() });
        l.image(images, SHEET, Some("meteorBrown_big1.png"), 120.0, 30.0, 40.0, 34.0, ImageOptions { tint: Color::rgb(120, 255, 120), ..ImageOptions::default() });
        l.image(images, SHEET, Some("ufoYellow.png"), 165.0, 30.0, 30.0, 30.0, ImageOptions { alpha: 0.4, ..ImageOptions::default() });
```

**Watch for.** The playfield's own backdrop is a rectangle over the render size; what lies outside
the playfield (the letterbox bars) is the configuration's `clear_color`.

### Draw shapes: rounded and outlined rectangles, circles, lines and polygons

**Also seen in.** CodeBrix.WebPlatform.GameEngine/samples/GameEngineDemo/frontend/src/games/slider.rs (a board of rounded tiles), CodeBrix.WebPlatform.GameEngine/samples/GameEngineDemo/frontend/src/games/loop_time.rs (circles)

**When you want this.** Buttons, panels, bars, markers and simple art without any picture.

**The shape.** `rectangle(x, y, w, h, fill, RectangleOptions { stroke, stroke_width,
corner_radius, .. })`, `circle(x, y, r, fill, CircleOptions { .. })`, `line(from, to, colour,
thickness, alpha)`, `polygon(&points, fill, PolygonOptions { .. })` (simple, convex or
concave). The star's points come from a small function.

**Code.**

```rust
// From CodeBrix.WebPlatform.GameEngine/samples/GameEngineDemo/frontend/src/games/drawing.rs
fn star(cx: f32, cy: f32, r: f32, points: usize) -> Vec<Vector2> {
    (0..points * 2).map(|i| {
        let a = i as f32 * std::f32::consts::PI / points as f32 - std::f32::consts::FRAC_PI_2;
        let rr = if i % 2 == 0 { r } else { r * 0.5 };
        Vector2::new(cx + rr * a.cos(), cy + rr * a.sin())
    }).collect()
}
```

```rust
// From CodeBrix.WebPlatform.GameEngine/samples/GameEngineDemo/frontend/src/games/drawing.rs
        // Shapes: a rounded, outlined rectangle, circles, a line, a polygon.
        l.rectangle(30.0, 75.0, 44.0, 26.0, Color::rgb(30, 120, 200), RectangleOptions { stroke: Color::WHITE, stroke_width: 2.0, corner_radius: 6.0, ..RectangleOptions::default() });
        l.circle(75.0, 75.0, 13.0, Color::rgb(240, 180, 40), CircleOptions { stroke: Color::rgb(120, 60, 0), stroke_width: 2.0, ..CircleOptions::default() });
        l.line(Vector2::new(100.0, 62.0), Vector2::new(140.0, 88.0), Color::rgb(255, 120, 160), 3.0, 1.0);
        l.polygon(&star(165.0, 75.0, 15.0, 5), Color::rgb(250, 230, 90), PolygonOptions { stroke: Color::rgb(180, 120, 0), stroke_width: 1.0, ..PolygonOptions::default() });
```

**Watch for.** Rectangle outlines lie inside the edge; circle outlines are centred on the radius
(AGENT-README, THE RENDERER CONTRACT).

### Turn a group of drawings with a transform and cut them with a clip

**Also seen in.** CodeBrix.WebPlatform.GameEngine/samples/GameEngineDemo/frontend/src/games/loop_time.rs (clock hands), CodeBrix.WebPlatform.GameEngine/samples/GameEngineDemo/frontend/src/games/pixels.rs (a clip under a scaling transform)

**When you want this.** Rotating or scaling several commands together, or showing a moving
drawing only through a window.

**The shape.** `push_transform(Transform2D::..)` / `pop_transform()` around the group;
`push_clip(RectangleF)` / `pop_clip()` around what must stay inside the window.

**Code.**

```rust
// From CodeBrix.WebPlatform.GameEngine/samples/GameEngineDemo/frontend/src/games/drawing.rs
        // A transform: a group of squares turning about a point.
        l.push_transform(Transform2D::rotation_degrees_about(self.angle * 0.5, Vector2::new(215.0, 75.0)));
        for (dx, dy) in [(-10.0, -10.0), (10.0, -10.0), (-10.0, 10.0), (10.0, 10.0)] {
            l.rectangle(215.0 + dx, 75.0 + dy, 12.0, 12.0, Color::rgb(90, 220, 160), RectangleOptions::default());
        }
        l.pop_transform();
        // A clip: a bar sliding through a window shows only inside it.
        l.rectangle(270.0, 75.0, 44.0, 28.0, Color::rgb(20, 20, 30), RectangleOptions { stroke: Color::rgb(150, 150, 150), stroke_width: 1.0, ..RectangleOptions::default() });
        l.push_clip(RectangleF::new(248.0, 61.0, 44.0, 28.0));
        let x = 240.0 + (self.angle * 0.8) % 70.0;
        l.rectangle(x, 75.0, 16.0, 40.0, Color::rgb(255, 80, 80), RectangleOptions::default());
        l.pop_clip();
```

**Watch for.** A clip pushed under a transform is transformed with it; the self-test checks that
case by reading pixels (`games/pixels.rs`, the "clip-inside" and "clip-outside" patches).

### Blend with Additive and Multiply

**Also seen in.** CodeBrix.WebPlatform.GameEngine/samples/GameEngineDemo/frontend/src/games/particle_test.rs (an additive fountain), CodeBrix.WebPlatform.GameEngine/samples/GameEngineDemo/frontend/src/games/pixels.rs

**When you want this.** Lights that add up (glows, sparks) and shades that darken what is under
them.

**The shape.** `set_blend(BlendMode::Additive | Multiply | Alpha)` changes the blend for the
commands that follow in the same list; set it back to `Alpha` afterwards.

**Code.**

```rust
// From CodeBrix.WebPlatform.GameEngine/samples/GameEngineDemo/frontend/src/games/drawing.rs
        // Blend modes: additive lights and a multiplied shade.
        l.set_blend(BlendMode::Additive);
        for (cx, c) in [(205.0, Color::rgb(160, 0, 0)), (219.0, Color::rgb(0, 160, 0)), (212.0, Color::rgb(0, 0, 160))] {
            l.circle(cx, 30.0 + if cx == 212.0 { 10.0 } else { 0.0 }, 13.0, c, CircleOptions::default());
        }
        l.set_blend(BlendMode::Multiply);
        l.rectangle(250.0, 30.0, 30.0, 40.0, Color::rgb(255, 160, 80), RectangleOptions::default());
        l.set_blend(BlendMode::Alpha);
        l.image(images, SHEET, Some("playerShip2_orange.png"), 250.0, 30.0, 24.0, 18.0, ImageOptions::default());
```

**Watch for.**
- Additive is `dst + src * a`; Multiply is `dst * src` and its alpha does NOT fade it
  (AGENT-README, THE RENDERER CONTRACT; checked by reading pixels in the self-test).
- A new sprite batch starts whenever the blend or the clip changes: group drawing by blend
  (PERFORMANCE TIPS).

### Draw a small scene into a render target and show it several times

**Also seen in.** CodeBrix.WebPlatform.GameEngine/samples/GameEngineDemo/frontend/src/games/pixels.rs (targets under each blend, one drawn into only once)

**When you want this.** A pre-drawn panel, a minimap or a picture-in-picture that is drawn once
(or each frame) into a texture and then shown, perhaps more than once, scaled or rotated.

**The shape.** The target is made once with `managers.textures.create_render_target(w, h)` (in a
fixed step, where the game has `&mut Engine`). In `on_render`, `begin_target(target,
Some(clear))` ... `end_target()` draws into it (coordinates are the target's pixels), and
`image_target(target, x, y, w, h, ImageOptions)` shows it.

**Code.**

```rust
// From CodeBrix.WebPlatform.GameEngine/samples/GameEngineDemo/frontend/src/games/drawing.rs
impl Game for Drawing {
    fn on_fixed_update(&mut self, engine: &mut Engine, step: FixedUpdateStep) {
        self.angle += 45.0 * step.delta_seconds as f32;
        if self.target.is_none() {
            self.target = engine.managers.textures.create_render_target(64, 64).ok();
        }
```

```rust
// From CodeBrix.WebPlatform.GameEngine/samples/GameEngineDemo/frontend/src/games/drawing.rs
        // A render target: a small scene drawn into it, its picture then drawn twice.
        if let Some(target) = self.target {
            l.begin_target(target, Some(Color::rgb(10, 30, 60)));
            l.circle(32.0, 32.0, 20.0, Color::rgb(80, 160, 255), CircleOptions::default());
            l.push_transform(Transform2D::rotation_degrees_about(-self.angle, Vector2::new(32.0, 32.0)));
            l.rectangle(32.0, 32.0, 30.0, 6.0, Color::WHITE, RectangleOptions::default());
            l.pop_transform();
            l.end_target();
            l.image_target(target, 295.0, 22.0, 32.0, 32.0, ImageOptions::default());
            l.image_target(target, 295.0, 125.0, 48.0, 48.0, ImageOptions { rotation: 15.0, ..ImageOptions::default() });
        }
```

**Watch for.**
- A target holds premultiplied colour, persists across frames, and is drawn with the
  premultiplied form of the list's blend; a target drawn into in ONE frame keeps its picture
  (the self-test checks it after the canvas is mounted again, too).
- Every render target is a render pass of its own (the Drawing page's read-out shows the pass
  count).
- Hit regions inside a render target are left out of hit testing.

### Keep the game's colours in one ARGB palette

**When you want this.** Every screen should use the same text, accent, panel
and warning colours, written in a compact form, with the clear colour of the
engine shared with the letterbox.

**The shape.** `u32` ARGB constants in one module, and one function that
turns a value into the engine's `Color`. The engine configuration's
`clear_color` uses the same palette value.

**Code.**

```rust
// Adapted from CodeBrix.WebPlatform.GameEngine/samples/BrixInvaders/frontend/crates/brixinvaders-game/src/palette.rs
/// Body text.
pub const TEXT: u32 = 0xFFF1_F5FF;
// ...
/// Headings and the selected menu item.
pub const ACCENT: u32 = 0xFF5C_E1FF;
// ...
/// A dimming veil over the playfield (pause, game over).
pub const VEIL: u32 = 0xB000_0000;

/// The letterbox and clear colour.
pub const SPACE: u32 = 0xFF02_040C;
// ...
/// A palette value as an engine colour.
pub fn color(argb: u32) -> Color {
    Color::from_argb(argb)
}
```

**Watch for.** Alpha is the top byte; a test checks it survives the
conversion (`color(VEIL).a == 0xB0`).

### Read what the renderer did last frame

**Also seen in.** CodeBrix.WebPlatform.GameEngine/samples/GameEngineDemo/frontend/src/pages/start.rs, CodeBrix.WebPlatform.GameEngine/samples/GameEngineDemo/frontend/src/selftest/checks_drawing.rs

**When you want this.** A debug read-out or a check of the render plan: passes, batches, items,
draw calls and uploads of the last frame.

**The shape.** `host.stats().last_render` (never waits). A render target adds a pass; a blend or
clip change adds a batch.

**Code.**

```rust
// From CodeBrix.WebPlatform.GameEngine/samples/GameEngineDemo/frontend/src/pages/drawing.rs
        p { id: "drawing-stats", class: READOUT, "last frame: {stats.last_render.passes} passes, {stats.last_render.batches} batches, {stats.last_render.items} items, {stats.last_render.draw_calls} draw calls, {stats.last_render.uploads} uploads" }
```

**Watch for.** `HostStats` also has `frames`, `started_by`, `audio_started_in_event`,
`input_events`, `keys_kept_from_page`, `links_opened`, `links_refused`, `live_layers`,
`mounts`, `renderers_made` and more (AGENT-README, GameHost).

## The playfield and its scaling

### Fix the playfield in world units and let the engine letterbox it

**When you want this.** Your rules need positions, speeds and hit boxes in
numbers that do not change with the window. A fixed logical playfield lets the
rules be written and tested once, and the drawing side scale it to whatever
canvas the page has.

**The shape.** The rules crate declares the playfield's size, the HUD band and
the margins as constants in world units, with the axis directions written down.
The game crate pins the engine's render resolution to the same size; the engine
letterboxes that resolution into the canvas.

**Code.**

```rust
// From CodeBrix.WebPlatform.GameEngine/samples/BrixInvaders/frontend/crates/brixinvaders-rules/src/playfield.rs
//! The fixed dimensions of the logical playfield and the fixed simulation step.
//!
//! Everything in this crate is in these world units: x grows to the right, y grows downwards, the
//! origin is the top-left corner. The game pins the engine's render resolution to the playfield
//! and the engine letterboxes it onto the canvas.

use crate::hit_box::HitBox;

/// Playfield width in world units.
pub const WIDTH: f64 = 1280.0;

/// Playfield height in world units.
pub const HEIGHT: f64 = 720.0;

/// Height of the HUD band at the top of the playfield (drawn over the play area; nothing spawns
/// in it).
pub const HUD_HEIGHT: f64 = 48.0;

/// Horizontal margin that formations, bosses and the player never cross.
pub const SIDE_MARGIN: f64 = 24.0;
```

```rust
// From CodeBrix.WebPlatform.GameEngine/samples/BrixInvaders/frontend/crates/brixinvaders-game/src/game.rs
/// The render width (the playfield).
pub const RENDER_WIDTH: u32 = 1280;

/// The render height (the playfield).
pub const RENDER_HEIGHT: u32 = 720;
```

**Watch for.**
- The game crate repeats the two numbers as `u32` constants rather than
  converting the rules' `f64` constants; if you change the playfield, change both.
- y grows downwards in the rules, the same way the engine's render resolution is
  laid out, so the drawing code needs no flip.

**See also.** "Advance the rules one fixed step at a time from the engine" in
BLUEPRINTS-GameRulesCratesAndState.md; "Fix the playfield size and switch between
smooth and sharp scaling at run time".

### Fix the playfield size and switch between smooth and sharp scaling at run time

**Also seen in.** CodeBrix.WebPlatform.GameEngine/samples/GameEngineDemo/frontend/src/games/scenes.rs (NearestNeighbor for pixel art), CodeBrix.WebPlatform.GameEngine/samples/GameEngineDemo/frontend/src/games/pixels.rs (integer_scaling)

**When you want this.** A game designed at one resolution (320 x 256 on the Drawing page) that must fill any
canvas: letterboxed into it, smoothed (Linear) or kept as sharp pixel squares
(NearestNeighbor).

**The shape.** `render_resolution: RenderResolution::Fixed { width, height }` and
`scaling_filter` in the configuration. At run time, clone `e.config()`, change it and
`e.set_config(c)`; a new playfield size also goes through `e.set_render_resolution(next)`.
A playfield of another aspect (4:3 in a 16:9 canvas) shows letterbox bars in the clear colour.

**Code.**

```rust
// From CodeBrix.WebPlatform.GameEngine/samples/GameEngineDemo/frontend/src/pages/drawing.rs
    let stats = host.stats();
    let hits = host.with_game(|g: &mut Drawing, _| format!("{:?}, misses {}", g.hits, g.misses)).unwrap_or_default();
    let (filter, resolution) = host.with_engine(|e| (e.config().scaling_filter, e.config().render_resolution)).unwrap_or((RenderScalingFilter::Linear, RenderResolution::default()));
    let (f, r) = (host.clone(), host.clone());
    rsx! {
        PageHead { title: "Drawing",
            p { "A draw list holds pictures (here from Kenney's texture atlas: plain, turning, tinted, faded), rectangles (rounded and outlined), circles, lines, polygons, transforms (the turning squares), clips (the bar sliding through a window), blend modes (additive lights, a multiplied shade), a RENDER TARGET (a small scene drawn into a texture, then shown twice), and text at several sizes - the snowman is a character the font lacks: its empty box is drawn and the console says so once." }
            p { "The playfield is 320 x 256 pixels, scaled up into the canvas: with Linear presentation it is smoothed, with NearestNeighbor every pixel stays a sharp square. A 4:3 playfield shows LETTERBOX bars. The three coloured shapes are HIT REGIONS: click one." }
        }
        PageCanvas { host: host.clone(), font, label: "The drawing demo: click a coloured shape" }
        Row {
            button { class: BUTTON_QUIET, onclick: move |_| { f.with_engine(|e| { let mut c = e.config().clone(); c.scaling_filter = if c.scaling_filter == RenderScalingFilter::Linear { RenderScalingFilter::NearestNeighbor } else { RenderScalingFilter::Linear }; e.set_config(c); }); }, "Presentation: {filter:?}" }
            button { class: BUTTON_QUIET, onclick: move |_| { r.with_engine(|e| { let next = if e.config().render_resolution == (RenderResolution::Fixed { width: 240, height: 180 }) { RenderResolution::Fixed { width: drawing::WIDTH, height: drawing::HEIGHT } } else { RenderResolution::Fixed { width: 240, height: 180 } }; e.set_render_resolution(next); let mut c = e.config().clone(); c.render_resolution = next; e.set_config(c); }); }, "Playfield: {resolution:?}" }
        }
```

**Watch for.**
- `integer_scaling: true` keeps whole-number scales for pixel art (the self-test's pixel page
  uses it so every playfield pixel is many device pixels wide).
- Positions reach the game in playfield pixels whatever the canvas size; a pointer over the
  bars keeps outside coordinates.

## Pictures, atlases and sprite catalogs

### Load a texture atlas into the engine's image library

**Also seen in.** CodeBrix.WebPlatform.GameEngine/samples/BrixInvaders/frontend/crates/brixinvaders-game (Kenney atlases)

**When you want this.** A sprite sheet with an XML atlas (the Kenney `<TextureAtlas><SubTexture>`
form): one texture, every frame drawn by name.

**The shape.** `host.load_image(key, &png, None)` decodes the PNG into the engine's texture
registry and returns its `TextureId`; `TextureAtlas::from_bytes(&xml)` reads the atlas;
`atlas.image_regions(texture)` gives `(name, ImageRegion)` pairs; the image library takes them
with `add_atlas(key, ..)` inside `with_engine`. Draw lists then name a frame:
`hud.image(&engine.managers.images, "space", Some("playerShip1_blue.png"), ..)`.

**Code.**

```rust
// From CodeBrix.WebPlatform.GameEngine/samples/GameEngineDemo/frontend/src/demo.rs
    /// Loads Kenney's sheet as a texture and its atlas into the image library under `key`.
    pub async fn add_sheet(&self, host: &GameHost, key: &str) -> Result<usize, String> {
        let png = self.file(names::SHEET_PNG).await?;
        let xml = self.file(names::SHEET_XML).await?;
        let texture = host.load_image(key, &png, None).map_err(|e| e.to_string())?;
        let atlas = TextureAtlas::from_bytes(&xml).map_err(|e| e.to_string())?;
        let regions: Vec<(String, ImageRegion)> = atlas.image_regions(texture);
        let count = regions.len();
        host.with_engine(|e| e.managers.images.add_atlas(key, regions.iter().map(|(n, r)| (n.as_str(), *r)))).ok_or("the game host is busy")?;
        Ok(count)
    }
```

**Watch for.**
- `load_image`'s last argument is a mask colour made transparent (None here).
- The atlas can also go to `atlas.add_to_library(..)` or, for tile frames,
  `atlas.add_to_registry(&mut engine.managers.tilesheets, ..)` (AGENT-README, PICTURES).
- An image key or frame the library does not know draws nothing, is listed in
  `images.missing()` and is warned once.

### Register atlas frames and loose pictures under one image key each

**Also seen in.** the engine's AGENT-README, PICTURES (`engine.managers.textures`)

**When you want this.** The painters should draw a picture by one string key,
whether it is a frame of an XML texture atlas or a whole loose PNG, and never
deal with texture ids or source rectangles.

**The shape.** The game registers the decoded RGBA with the engine's texture
registry, which returns a `TextureId`. For an atlas it then adds every
sub-texture to the game's `DrawImageLibrary` as an `ImageRegion` under
`"<atlas key>#<frame name>"` (and under the atlas key with the frame name, for
code that asks that way); a loose picture is one region covering its whole
texture under its own key.

**Code.**

```rust
// From CodeBrix.WebPlatform.GameEngine/samples/BrixInvaders/frontend/crates/brixinvaders-game/src/game.rs
    /// Registers an atlas: its sheet's straight-alpha sRGB RGBA pixels become a texture, every
    /// picture of the atlas an image key ([`loading::register_atlas`]). Returns how many pictures.
    pub fn add_atlas(&mut self, engine: &mut Engine, atlas_key: &str, atlas: &TextureAtlas, width: u32, height: u32, rgba: Vec<u8>) -> Result<usize, EngineError> {
        let texture = engine.managers.textures.register_rgba(atlas_key, width, height, rgba)?;
        Ok(loading::register_atlas(&mut self.frame.images, atlas_key, atlas, texture, width, height))
    }

    /// Registers a loose picture (straight-alpha sRGB RGBA pixels) under its key.
    pub fn add_picture(&mut self, engine: &mut Engine, key: &str, width: u32, height: u32, rgba: Vec<u8>) -> Result<(), EngineError> {
        let texture = engine.managers.textures.register_rgba(key, width, height, rgba)?;
        loading::register_picture(&mut self.frame.images, key, texture, width, height);
        Ok(())
    }
```

```rust
// From CodeBrix.WebPlatform.GameEngine/samples/BrixInvaders/frontend/crates/brixinvaders-game/src/assets/loading.rs
/// Separates an atlas key from a frame name in an image key.
pub const FRAME_SEPARATOR: char = '#';

/// The image key of an atlas frame.
pub fn frame_key(atlas_key: &str, frame_name: &str) -> String {
    format!("{atlas_key}{FRAME_SEPARATOR}{frame_name}")
}

/// Splits an image key into its atlas key and frame name (`None` for a loose picture's key).
pub fn split_frame_key(image_key: &str) -> (&str, Option<&str>) {
    match image_key.split_once(FRAME_SEPARATOR) {
        Some((atlas, frame)) => (atlas, Some(frame)),
        None => (image_key, None),
    }
}

/// An atlas picture's name as the game knows it: the XML name without a `.png` ending.
pub fn frame_name(sub_texture_name: &str) -> &str {
    sub_texture_name.strip_suffix(".png").unwrap_or(sub_texture_name)
}

/// Registers every picture of an atlas whose sheet is `texture` (`width` x `height` pixels) in
/// the library, under `"<atlas key>#<frame>"` and under (`atlas key`, `frame`). Pictures outside
/// the sheet are left out. Returns how many were registered.
pub fn register_atlas(images: &mut DrawImageLibrary, atlas_key: &str, atlas: &TextureAtlas, texture: TextureId, width: u32, height: u32) -> usize {
    let mut count = 0;
    for sub in &atlas.sub_textures {
        let r = sub.rect;
        if r.x < 0 || r.y < 0 || (r.x + r.width) as u32 > width || (r.y + r.height) as u32 > height {
            continue;
        }
        let region = ImageRegion::new(texture, RectangleF::new(r.x as f32, r.y as f32, r.width as f32, r.height as f32));
        let name = frame_name(&sub.name);
        images.add_image(&frame_key(atlas_key, name), None, region);
        images.add_image(atlas_key, Some(name), region);
        count += 1;
    }
    count
}

/// Registers a loose picture (the whole of `texture`, `width` x `height` pixels) under its key.
pub fn register_picture(images: &mut DrawImageLibrary, key: &str, texture: TextureId, width: u32, height: u32) {
    images.add_image(key, None, ImageRegion::new(texture, RectangleF::new(0.0, 0.0, width as f32, height as f32)));
}
```

**Watch for.**
- The engine takes straight-alpha sRGB RGBA; the WebGpu crate's `decode_png`
  produces exactly that (MAINTAINER-README, HOW THE ASSETS LOAD).
- Sub-textures outside the sheet are skipped, not registered with a bad
  rectangle.
- A test asserts every frame the sprite catalog draws is in the real atlas
  XML (`every_frame_the_game_draws_is_in_the_real_atlases`), so a typo in a
  frame name fails on the host.
- The library also reports missing keys at run time
  (`frame().images.missing()`), which the self-test reads.

### Name atlas frames and asset keys with constants and small builder functions

**When you want this.** Hundreds of frames follow a naming pattern
(`playerShip2_orange`, `enemyRed3`, `fire07`). You want the painters to ask
for "ship shape 1 in colour 2" rather than build strings, with the wrapping
rules in one tested place.

**The shape.** A `keys` module of nested modules: one per group of frames,
each with constants and small functions that format the frame name and wrap
or clamp their arguments. Sound keys sit in an `sfx` module; each key is also
the name the audio engine loaded the sound under.

**Code.**

```rust
// From CodeBrix.WebPlatform.GameEngine/samples/BrixInvaders/frontend/crates/brixinvaders-game/src/assets/keys.rs
/// The remastered pack's main atlas (ships, enemies, bolts, power-ups, interface).
pub const MAIN_ATLAS: &str = "kenney:space-shooter-remastered/Spritesheet/sheet";

/// The extension pack's atlas (boss cores, station pieces, ship parts, missiles, smoke).
pub const EXTENSION_ATLAS: &str = "kenney:space-shooter-extension/Spritesheet/spaceShooter2_spritesheet";

/// The player's ships and their life icons (main atlas).
pub mod ships {
    /// The four ship colours, as the frame names spell them.
    pub const COLOURS: [&str; 4] = ["blue", "green", "orange", "red"];

    /// A player ship frame ("playerShip2_orange"); shape 0..2, colour 0..3 (both wrap).
    pub fn player(shape: i32, colour: i32) -> String {
        format!("playerShip{}_{}", shape.rem_euclid(3) + 1, COLOURS[colour.rem_euclid(4) as usize])
    }
```

```rust
// From CodeBrix.WebPlatform.GameEngine/samples/BrixInvaders/frontend/crates/brixinvaders-game/src/assets/keys.rs
    #[test]
    fn frame_names_follow_the_kenney_patterns_and_wrap() {
        assert_eq!(ships::player(1, 2), "playerShip2_orange");
        assert_eq!(ships::player(3, -1), "playerShip1_red");
        assert_eq!(ships::life(2, 0), "playerLife3_blue");
        assert_eq!(ships::damage(0, 5), "playerShip1_damage3");
        assert_eq!(enemies::enemy(2, 3), "enemyRed3");
        assert_eq!(enemies::enemy(-1, 0), "enemyBlack5");
        assert_eq!(shields::for_strength(9), "shield3");
        assert_eq!(bosses::core_for_design(0), "spaceShips_001");
        assert_eq!(bosses::core_for_design(5), "spaceShips_007");
        assert_eq!(SpaceBackground::Purple.key(), BACKGROUNDS[3]);
    }
```

**Watch for.** Use `rem_euclid`, not `%`, so a negative index wraps to a valid
frame rather than panicking on a negative array index.

### Keep the picture of every game object in one sprite catalog

**When you want this.** Painters need "the picture for an enemy of this role
and colour", "the bolt when piercing", "the planet of this sector". You want
those choices in one module, and a full list of every key the game can draw
for the tests.

**The shape.** Functions over the keys module return image keys (atlas
frames through `frame_key`, loose pictures by their asset key). Two functions
list every loose picture and every atlas frame the game can draw; the tests
build their image library from them and check them against the real atlases.

**Code.**

```rust
// From CodeBrix.WebPlatform.GameEngine/samples/BrixInvaders/frontend/crates/brixinvaders-game/src/rendering/sprite_catalog.rs
/// How far the extension pack's ship art is turned (clockwise degrees) so a boss faces DOWN the
/// screen: the pack draws its ships nose-up.
pub const BOSS_SHIP_FACING: f64 = 180.0;

/// How far the pack's missile art is turned so rotation 0 means "flying right" (the art points up).
pub const MISSILE_ART_OFFSET: f64 = 90.0;

fn main(frame: &str) -> String {
    frame_key(MAIN_ATLAS, frame)
}

fn extension(frame: &str) -> String {
    frame_key(EXTENSION_ATLAS, frame)
}

fn wrap(index: i32, count: usize) -> usize {
    index.rem_euclid(count as i32) as usize
}

/// The player's ship; shape 0..2, colour 0..3.
pub fn player_ship(shape: i32, colour: i32) -> String {
    main(&keys::ships::player(shape, colour))
}
```

```rust
// From CodeBrix.WebPlatform.GameEngine/samples/BrixInvaders/frontend/crates/brixinvaders-game/src/rendering/sprite_catalog.rs
/// Every loose picture the game draws.
pub fn loose_pictures() -> Vec<String> {
    keys::PLANETS.iter().map(|(_, k)| *k).chain(keys::BACKGROUNDS).chain(PACK_PREVIEWS).chain([PROMO_CARD]).map(str::to_string).collect()
}
```

**Watch for.** Art orientation is a constant here (bosses turned 180 degrees,
missiles 90), so painters can reason in game directions.

### Make pictures in code and register them as textures and tilesheets

**Also seen in.** CodeBrix.WebPlatform.GameEngine/samples/GameEngineDemo/frontend/src/games/coordinates.rs (a sheet of cell shapes)

**When you want this.** Placeholder art, generated tiles or test patterns with no image file.

**The shape.** Fill a `Vec<u8>` of straight-alpha sRGB RGBA8 pixels;
`managers.textures.register_rgba(name, w, h, pixels)` makes the texture;
`managers.tilesheets.add(name, texture, size)` makes a tilesheet whose default region's
`tile_size` is set; `sheet.frame(x, y)` gives the `FrameRef` of a tile.

**Code.**

```rust
// From CodeBrix.WebPlatform.GameEngine/samples/GameEngineDemo/frontend/src/games/art.rs
/// The scene sheet's size: 4 x 2 tiles of 16 px.
pub const SHEET_W: u32 = 64;
/// Its height.
pub const SHEET_H: u32 = 32;
/// The tile size.
pub const TILE: u32 = 16;

fn put(px: &mut [u8], w: u32, x: u32, y: u32, c: [u8; 4]) {
    let i = ((y * w + x) * 4) as usize;
    px[i..i + 4].copy_from_slice(&c);
}

/// The scene sheet. Row 0: runner frames 0-2, a coin. Row 1: ground, a block, a background brick, a cloud.
pub fn scene_sheet() -> Vec<u8> {
    let mut px = vec![0u8; (SHEET_W * SHEET_H * 4) as usize];
    for ty in 0..2 {
        for tx in 0..4 {
            for y in 0..TILE {
                for x in 0..TILE {
                    let c = tile_pixel(tx, ty, x as i32, y as i32);
                    put(&mut px, SHEET_W, tx * TILE + x, ty * TILE + y, c);
                }
            }
        }
    }
    px
}
```

```rust
// From CodeBrix.WebPlatform.GameEngine/samples/GameEngineDemo/frontend/src/games/scenes.rs
/// Registers the scene sheet (made in code) as a texture and a 16 px tilesheet; its frames.
pub fn load_sheet(engine: &mut Engine) -> Option<Frames> {
    let m = &mut engine.managers;
    let texture = m.textures.register_rgba("scene-sheet", art::SHEET_W, art::SHEET_H, art::scene_sheet()).ok()?;
    let sheet = m.tilesheets.add("scene-sheet", texture, Size::new(art::SHEET_W as i32, art::SHEET_H as i32));
    let s = m.tilesheets.get_mut(sheet)?;
    s.default_region_mut().tile_size = Size::new(art::TILE as i32, art::TILE as i32);
    let s = m.tilesheets.get(sheet)?;
    Some(Frames { run: [s.frame(0, 0), s.frame(1, 0), s.frame(2, 0)], coin: s.frame(3, 0), ground: s.frame(0, 1), block: s.frame(1, 1), brick: s.frame(2, 1), cloud: s.frame(3, 1) })
}
```

**Watch for.** Registering again under the same name replaces the texture; the largest texture
side is `MAX_TEXTURE_DIMENSION` (AGENT-README, PICTURES).

## Fonts and text

### Show the game canvas only once its font is in

**Also seen in.** CodeBrix.WebPlatform.GameEngine/samples/BrixInvaders/frontend/src (font loaded before play)

**When you want this.** Every game that draws text. Text drawn before its font is added draws
nothing and the engine warns once; showing the canvas only after the font arrives avoids both
and gives the page a natural "loading..." box.

**The shape.** `use_font(&host)` starts a future that fetches the font bytes (through the shared
cache) and adds them to the host's fonts under the key "ui"; it returns a signal that is
`None` while loading, then the result. `PageCanvas` matches on it: the `GameCanvas`, an
error line, or a placeholder box of the canvas's own size.

**Code.**

```rust
// From CodeBrix.WebPlatform.GameEngine/samples/GameEngineDemo/frontend/src/demo.rs
    /// Adds the demo's font under the key "ui".
    pub async fn add_font(&self, host: &GameHost) -> Result<(), String> {
        let bytes = self.file(names::ROBOTO_TTF).await?;
        host.fonts().add_font("ui", (*bytes).clone()).map_err(|e| e.to_string())
    }
```

```rust
// From CodeBrix.WebPlatform.GameEngine/samples/GameEngineDemo/frontend/src/demo.rs
/// Loads the font into a page's host (every demo game writes its read-outs in it): `None` while it loads, then
/// `Some(Ok(()))` or the error. Show the game's canvas only once it is in - text drawn before the font is there is
/// not drawn, and the engine warns about it.
pub fn use_font(host: &GameHost) -> Signal<Option<Result<(), String>>> {
    let demo = use_demo();
    let mut state = use_signal(|| None);
    let host = host.clone();
    use_future(move || {
        let (demo, host) = (demo.clone(), host.clone());
        async move {
            state.set(Some(demo.add_font(&host).await));
        }
    });
    state
}
```

```rust
// From CodeBrix.WebPlatform.GameEngine/samples/GameEngineDemo/frontend/src/ui.rs
/// The game canvas of a page, in the page's standard box, once its font is in (`demo::use_font`).
#[component]
pub fn PageCanvas(host: codebrix_gameengine::browser::GameHost, label: String, font: Signal<Option<Result<(), String>>>) -> Element {
    match font() {
        Some(Ok(())) => rsx! {
            codebrix_gameengine::browser::GameCanvas { host, class: GAME_BOX, canvas_class: GAME_CANVAS, label, unavailable_class: UNAVAILABLE }
        },
        Some(Err(e)) => rsx! { p { class: "mt-4 text-red-700", "The demo's font could not be loaded: {e}" } },
        None => rsx! { div { class: "{GAME_BOX} {GAME_CANVAS} flex items-center justify-center text-slate-300", "loading..." } },
    }
}
```

**Watch for.**
- Fonts come as bytes only: no system font and no fallback font (AGENT-README, TEXT).
- The first-run game guards its waiting screen with a `ready` flag the page sets after all its
  assets are in, so not even the opening splash draws text early (see "Start a game behind a
  Continue button the game draws itself" in BLUEPRINTS-GameHostingAndLoop.md).

### Compile the game's font into the frontend and use it for the HUD, the table's labels and composed cards

**When you want this.** There is no system font: the engine draws text in fonts the game
adds, the table's dice labels need a font key, and composed cards need font bytes. One
`.ttf` compiled into the WebAssembly serves all three.

**The shape.** `include_bytes!` holds the font; the page adds it to the host's fonts under
the game's key and tells the game it is in; the table names the same key in `label_font`;
`WebCardFont::from_bytes` reads the same bytes for the card composer.

**Code.**

```rust
// From CodeBrix.WebPlatform.GameEngine/samples/CardsAndDiceDemo/frontend/src/main.rs
/// The game's font, compiled into the frontend (Roboto, SIL Open Font License: its licence file is beside it).
const ROBOTO: &[u8] = include_bytes!("../assets/fonts/Roboto/Roboto-Regular.ttf");
```

```rust
// From CodeBrix.WebPlatform.GameEngine/samples/CardsAndDiceDemo/frontend/src/game.rs
/// The font key the game adds (Roboto, compiled into the frontend).
pub const FONT: &str = "ui";
```

```rust
// From CodeBrix.WebPlatform.GameEngine/samples/CardsAndDiceDemo/frontend/src/main.rs
async fn start_page(page: Page) {
    let mut status = page.status;
    if let Err(e) = page.host.fonts().add_font(game::FONT, ROBOTO.to_vec()) {
        status.set(format!("Error: the font: {e}"));
        return;
    }
    while page.host.with_game::<FortuneTable, _>(|g, _| g.font_ready = true).is_none() {
        web::next_frame().await;
    }
```

```rust
// From CodeBrix.WebPlatform.GameEngine/samples/CardsAndDiceDemo/frontend/src/game.rs
        let mut table = CardsAndDiceTable::new(Some(2718));
        table.selection_mode = CardSelectionMode::Multiple;
        table.label_font = Some(FONT.to_string());
```

Until `font_ready` is set the game draws only its background, so no text is drawn in a font
that is not there yet:

```rust
// From CodeBrix.WebPlatform.GameEngine/samples/CardsAndDiceDemo/frontend/src/game.rs
        let mut hud = std::mem::take(&mut self.hud);
        hud.clear();
        hud.rectangle(CX, HEIGHT / 2.0, WIDTH, HEIGHT, FELT, RectangleOptions::default());
        if !self.font_ready {
            self.hud = hud;
            let snapshot = self.hud.publish();
            engine.submit(10, snapshot);
            return;
        }
```

**Watch for.**
- Labels without a font: without `label_font` naming a key the game added, the dice labels
  are not drawn (warned once).
- The font's licence file goes beside it (`assets/fonts/Roboto/OFL.txt`) and the sample's
  `THIRD-PARTY-NOTICES.txt` lists it, because no package's notices cover it.
- Roboto is the font of a CodeBrix font package, but the choice is the application's: an
  application may supply and use fonts of its own (BrixInvaders draws with KenVector
  Future, its own font), while the libraries use only fonts that ship in a CodeBrix.*
  NuGet package.

### Give the engine the game's fonts from bytes, and read the same fonts as glyph outlines

**When you want this.** The HUD's text is drawn by the engine (it needs the
font bytes under a key), and the card faces need the same fonts as vector
outlines - with no system font involved anywhere.

**The shape.** Each face is fetched once. Its bytes go to the engine through
`host.fonts().add_font(key, bytes)`; the same bytes are parsed by the WebGpu
package's text facility (`codebrix_webgpu::text::Font`, reached through the
engine's re-export) and wrapped in `WebFont`, which implements the game
crate's `GlyphSource` seam (units per em, character to glyph, advance,
outline). The game crate's `Face` enum names the engine's font keys, so the
HUD painter and the loader agree.

**Code.**

```rust
// From CodeBrix.WebPlatform.GameEngine/samples/GoddessTempleDiscovery/frontend/src/assets.rs
/// One font face as a glyph source (the WebGpu package's text facility over the font's bytes).
struct WebFont(Font);

impl GlyphSource for WebFont {
    fn units_per_em(&self) -> f32 {
        self.0.units_per_em()
    }
    fn glyph(&self, c: char) -> Option<u32> {
        self.0.glyph_for_char(c).filter(|g| *g != 0)
    }
    fn advance(&self, glyph: u32) -> f32 {
        let upem = self.0.units_per_em();
        self.0.glyph_advance(glyph, upem)
    }
    fn outline(&self, glyph: u32) -> Vec<OutlineCommand> {
        gputext::glyph_outline(&self.0, glyph)
            .commands
            .into_iter()
            .map(|c| match c {
                GpuCommand::MoveTo { x, y } => OutlineCommand::MoveTo(x, y),
                GpuCommand::LineTo { x, y } => OutlineCommand::LineTo(x, y),
                GpuCommand::QuadTo { cx, cy, x, y } => OutlineCommand::QuadTo(cx, cy, x, y),
                GpuCommand::CurveTo { c0x, c0y, c1x, c1y, x, y } => OutlineCommand::CurveTo(c0x, c0y, c1x, c1y, x, y),
                GpuCommand::Close => OutlineCommand::Close,
            })
            .collect()
    }
}
```

```rust
// From CodeBrix.WebPlatform.GameEngine/samples/GoddessTempleDiscovery/frontend/src/assets.rs
async fn font(name: &str) -> Result<(Vec<u8>, Rc<dyn GlyphSource>), String> {
    let bytes = files::game_bytes(name).await?;
    let f = Font::from_bytes(bytes.clone()).map_err(|e| format!("{name}: {e}"))?;
    Ok((bytes, Rc::new(WebFont(f))))
}
```

```rust
// From CodeBrix.WebPlatform.GameEngine/samples/GoddessTempleDiscovery/frontend/src/assets.rs
    set(0.03, "Reading the fonts…");
    let (regular_bytes, regular) = font(files::MERRIWEATHER_REGULAR).await?;
    let (bold_bytes, bold) = font(files::MERRIWEATHER_BOLD).await?;
    let (italic_bytes, italic) = font(files::MERRIWEATHER_ITALIC).await?;
    let fonts_api = host.fonts();
    for (face, bytes) in [(Face::Regular, regular_bytes), (Face::Bold, bold_bytes), (Face::Italic, italic_bytes)] {
        fonts_api.add_font(face.key(), bytes).map_err(|e| e.to_string())?;
    }
    let cuneiform = if has_cuneiform {
        let (_, c) = font(files::CUNEIFORM_FONT).await?;
        Some(VectorText::with_fallback(c, VectorText::new(regular.clone())))
    } else {
        None
    };
    let fonts = Fonts { regular: VectorText::new(regular), bold: VectorText::new(bold), italic: VectorText::new(italic), cuneiform };
```

```rust
// From CodeBrix.WebPlatform.GameEngine/samples/GoddessTempleDiscovery/frontend/crates/goddesstemplediscovery-game/src/hud.rs
/// The three faces of Merriweather the HUD draws with.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum Face {
    /// Merriweather Regular.
    Regular,
    /// Merriweather Bold.
    Bold,
    /// Merriweather Italic.
    Italic,
}

impl Face {
    /// The engine's font key the frontend adds the face under.
    pub fn key(self) -> &'static str {
        match self {
            Face::Regular => "merriweather-regular",
            Face::Bold => "merriweather-bold",
            Face::Italic => "merriweather-italic",
        }
    }
}
```

**Watch for.**
- ADD FONTS BEFORE DRAWING TEXT: text drawn before its font is added draws
  nothing and is warned once (AGENT-README, TEXT). The loader adds them before
  the title shows.
- The glyph source treats glyph 0 (`.notdef`) as "no glyph", so a character
  the face lacks falls to the fallback face instead of drawing a box.
- The fonts are the application's choice: an application may supply and use
  fonts of its own - that is intended and supported - while the libraries use
  only fonts that ship in a CodeBrix.* NuGet package. Merriweather here is the
  font of a CodeBrix font package; Noto Sans Cuneiform, which the card faces
  use for their cuneiform lines, is the application's own font, as BrixInvaders'
  KenVector Future is.

### Draw text at several sizes, rotated, and know what a missing character does

**Also seen in.** CodeBrix.WebPlatform.GameEngine/samples/GameEngineDemo/frontend/src/games/first_run.rs, CodeBrix.WebPlatform.GameEngine/samples/GameEngineDemo/frontend/src/games/hud.rs

**When you want this.** Labels, scores and messages in the game's own font.

**The shape.** `list.text(text, x, y, &FontKey::new("ui"), size, colour, TextOptions { align,
alpha, rotation })`. The font was added under "ui" before the canvas showed. A character the
font lacks draws the font's `.notdef` box and is warned once per (font, character).

**Code.**

```rust
// From CodeBrix.WebPlatform.GameEngine/samples/GameEngineDemo/frontend/src/games/drawing.rs
/// The text with a character Roboto has no glyph for (U+2603 SNOWMAN).
pub const MISSING_GLYPH_TEXT: &str = "Missing: \u{2603}";
```

```rust
// From CodeBrix.WebPlatform.GameEngine/samples/GameEngineDemo/frontend/src/games/drawing.rs
        // Text at several sizes, and a character the font lacks.
        let ui = hud::ui();
        let mut y = 102.0;
        for size in [7.0, 10.0, 14.0] {
            l.text(&format!("Text {size:.0} px"), 190.0, y, &ui, size, Color::WHITE, TextOptions { align: codebrix_gameengine::draw::TextAlign::Left, ..TextOptions::default() });
            y += size + 3.0;
        }
        l.text("Big 22", 230.0, 160.0, &ui, 22.0, Color::YELLOW, TextOptions { rotation: -8.0, ..TextOptions::default() });
        l.text(MISSING_GLYPH_TEXT, 150.0, 172.0, &ui, 9.0, Color::rgb(255, 200, 200), TextOptions::default());
```

**Watch for.**
- `text()` draws one line and never wraps; use `text_box` to wrap.
- Text is cached per (font, size, text); many different strings each frame fill the glyph
  atlas faster (PERFORMANCE TIPS).
- The one warning the sample expects in the console is this snowman (MAINTAINER-README, THE
  SELF-TEST).

### Wrap a paragraph in a box and shrink a label to fit

**When you want this.** Story text, help panels, buttons whose label length is not known in
advance.

**The shape.** `list.text_box(text, left, top, width, &font, size, colour, TextBoxOptions {
align, max_lines, shrink_to_fit, .. })`: the box's point is its TOP-LEFT corner; lines break at
`\n` and after spaces, measured in the real font, and are set left, centre or right in the
box. `shrink_to_fit: Some(min)` makes the text as large as it can be (up to `size`) so all of
it fits. `host.fonts().layout_box(..)` lays the same box out in advance (the self-test uses it
to compare line breaks and edges).

**Code.**

```rust
// From CodeBrix.WebPlatform.GameEngine/samples/GameEngineDemo/frontend/src/games/drawing.rs
/// The paragraph each of the three text boxes wraps.
pub const PARAGRAPH: &str = "A text box wraps its words to the width of the box, measured in the real font, and sets each line left, centre or right.";
/// The paragraph's size in pixels.
pub const PARAGRAPH_SIZE: f32 = 7.0;
/// The three text boxes: alignment and left edge (all at y [`BOX_TOP`], [`BOX_WIDTH`] wide).
pub const BOXES: [(TextAlign, f32); 3] = [(TextAlign::Left, 8.0), (TextAlign::Center, 112.0), (TextAlign::Right, 216.0)];
/// The text boxes' top.
pub const BOX_TOP: f32 = 184.0;
/// The text boxes' width.
pub const BOX_WIDTH: f32 = 96.0;
/// The label shrunk to fit its box (one line).
pub const LABEL: &str = "This label shrinks until it fits on one line";
/// The label's box: left, top, width; asked for at [`LABEL_SIZE`], never smaller than [`LABEL_MIN_SIZE`].
pub const LABEL_BOX: (f32, f32, f32) = (8.0, 232.0, 150.0);
/// The size the label asks for.
pub const LABEL_SIZE: f32 = 16.0;
/// The smallest size it may shrink to.
pub const LABEL_MIN_SIZE: f32 = 5.0;

/// The options of the paragraph box of one alignment.
pub fn box_options(align: TextAlign) -> TextBoxOptions {
    TextBoxOptions { align, ..TextBoxOptions::default() }
}

/// The options of the shrink-to-fit label.
pub fn label_options() -> TextBoxOptions {
    TextBoxOptions { align: TextAlign::Center, max_lines: Some(1), shrink_to_fit: Some(LABEL_MIN_SIZE), ..TextBoxOptions::default() }
}
```

```rust
// From CodeBrix.WebPlatform.GameEngine/samples/GameEngineDemo/frontend/src/games/drawing.rs
        // Text boxes: the same paragraph in each alignment (the box outlined), and a label shrunk to fit.
        for (align, x) in BOXES {
            l.rectangle(x + BOX_WIDTH / 2.0, BOX_TOP + 18.0, BOX_WIDTH + 2.0, 38.0, Color::rgb(28, 40, 72), RectangleOptions { stroke: Color::rgb(90, 110, 160), stroke_width: 1.0, ..RectangleOptions::default() });
            l.text_box(PARAGRAPH, x, BOX_TOP, BOX_WIDTH, &ui, PARAGRAPH_SIZE, Color::WHITE, box_options(align));
        }
        let (lx, ly, lw) = LABEL_BOX;
        l.rectangle(lx + lw / 2.0, ly + 9.0, lw + 2.0, 20.0, Color::rgb(28, 40, 72), RectangleOptions { stroke: Color::rgb(90, 110, 160), stroke_width: 1.0, ..RectangleOptions::default() });
        l.text_box(LABEL, lx, ly, lw, &ui, LABEL_SIZE, Color::rgb(255, 220, 120), label_options());
```

**Watch for.**
- Placing a box by the middle of its first line (as `text()` is placed) puts it half a line
  too low: a box's point is its top-left corner (AGENT-README, COMMON PITFALLS).
- Languages written without spaces need `break_anywhere: true`.

### Draw letter-spaced text one character at a time

**When you want this.** Headings in spaced capitals ("tracking"), which the
engine's `text` command does not do by itself.

**The shape.** The painter measures the whole run with the tracking added,
works out the start for the alignment, then draws each non-space character
as its own left-aligned text command and advances the pen by the character's
width plus the tracking.

**Code.**

```rust
// From CodeBrix.WebPlatform.GameEngine/samples/GoddessTempleDiscovery/frontend/crates/goddesstemplediscovery-game/src/hud.rs
    /// Text with extra space after every character (`tracking_em` of an em), drawn one character at a time.
    #[allow(clippy::too_many_arguments)]
    pub fn tracked(&self, list: &mut DrawList, text: &str, x: f32, y: f32, face: Face, size: f32, color: Color, tracking_em: f32, align: TextAlign, alpha: f32) {
        if text.is_empty() {
            return;
        }
        let total = self.measure(text, face, size, tracking_em);
        let mut pen = match align {
            TextAlign::Center => x - total / 2.0,
            TextAlign::Right => x - total,
            TextAlign::Left => x,
        };
        let font = FontKey::new(face.key());
        for c in text.chars() {
            let glyph = c.to_string();
            if !c.is_whitespace() {
                list.text(&glyph, pen, y, &font, size, color, TextOptions { align: TextAlign::Left, alpha, rotation: 0.0 });
            }
            pen += self.measure.width(face, &glyph, size) + tracking_em * size;
        }
    }
```

```rust
// From CodeBrix.WebPlatform.GameEngine/samples/GoddessTempleDiscovery/frontend/crates/goddesstemplediscovery-game/src/hud.rs
    #[test]
    fn tracked_text_is_drawn_a_character_at_a_time() {
        let mut list = DrawList::new();
        HudPainter::new(&Even).tracked(&mut list, "AB C", 0.0, 0.0, Face::Bold, 10.0, GOLD, 0.1, TextAlign::Left, 1.0);
        assert_eq!(list.count(), 3);
    }
```

### Set text as vector paths through a glyph-source seam

**When you want this.** Text must become part of an SVG document as shapes -
no `<text>`, no font reference - so the picture looks the same wherever it is
drawn, and the code that does it must be testable without a font file.

**The shape.** `GlyphSource` is the seam: units per em, character to glyph,
advance, outline commands in font units with y up. `VectorText` measures a
line as the sum of the glyphs' advances, writes SVG path data at a pen position
and baseline (y flipped, one decimal kept), wraps by words, caches outlines
per glyph, and sends characters the face lacks to an optional fallback face.
The browser gives it `WebFont`; host tests give it a box font.

**Code.**

```rust
// From CodeBrix.WebPlatform.GameEngine/samples/GoddessTempleDiscovery/frontend/crates/goddesstemplediscovery-game/src/text.rs
/// Where glyphs come from: one font face's character map, advances and outlines.
pub trait GlyphSource {
    /// The font's units per em.
    fn units_per_em(&self) -> f32;

    /// The glyph of a character, or `None` when the font has none (glyph 0, `.notdef`, counts as none).
    fn glyph(&self, character: char) -> Option<u32>;

    /// The advance of a glyph, in font units (glyph 0 is the font's `.notdef`).
    fn advance(&self, glyph: u32) -> f32;

    /// The outline of a glyph, in font units with y up.
    fn outline(&self, glyph: u32) -> Vec<OutlineCommand>;
}

/// Lines of text as SVG path data over one face, with an optional fallback face for characters it lacks.
#[derive(Clone)]
pub struct VectorText {
    face: Rc<dyn GlyphSource>,
    fallback: Option<Box<VectorText>>,
    outlines: Rc<RefCell<HashMap<u32, Rc<Vec<OutlineCommand>>>>>,
}

impl std::fmt::Debug for VectorText {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("VectorText").field("units_per_em", &self.face.units_per_em()).field("fallback", &self.fallback.is_some()).finish()
    }
}

impl VectorText {
    /// Vector text over a face.
    pub fn new(face: Rc<dyn GlyphSource>) -> VectorText {
        VectorText { face, fallback: None, outlines: Rc::new(RefCell::new(HashMap::new())) }
    }

    /// Vector text over a face, with a face for characters it lacks (the modifier letters in "ᵈ𒈹").
    pub fn with_fallback(face: Rc<dyn GlyphSource>, fallback: VectorText) -> VectorText {
        VectorText { face, fallback: Some(Box::new(fallback)), outlines: Rc::new(RefCell::new(HashMap::new())) }
    }
```

```rust
// From CodeBrix.WebPlatform.GameEngine/samples/GoddessTempleDiscovery/frontend/crates/goddesstemplediscovery-game/src/text.rs
    /// The SVG path data of one line of text whose left edge is `x` and whose baseline is `baseline` (empty for empty
    /// text). Numbers keep one decimal (see [`number`]).
    pub fn path_data(&self, text: &str, size: f32, x: f32, baseline: f32, tracking: f32) -> String {
        if text.is_empty() {
            return String::new();
        }
        let mut data = String::new();
        let mut pen = x;
        for (run, face) in self.runs(text, tracking != 0.0) {
            let k = face.scale(size);
            for c in run.chars() {
                let glyph = face.face.glyph(c).unwrap_or(0);
                let outline = face.glyph_outline(glyph);
                let px = |gx: f32| pen + gx * k;
                let py = |gy: f32| baseline - gy * k;
                for command in outline.iter() {
                    match *command {
                        OutlineCommand::MoveTo(a, b) => push_command(&mut data, 'M', &[px(a), py(b)]),
                        OutlineCommand::LineTo(a, b) => push_command(&mut data, 'L', &[px(a), py(b)]),
                        OutlineCommand::QuadTo(a, b, c2, d) => push_command(&mut data, 'Q', &[px(a), py(b), px(c2), py(d)]),
                        OutlineCommand::CurveTo(a, b, c2, d, e, f) => push_command(&mut data, 'C', &[px(a), py(b), px(c2), py(d), px(e), py(f)]),
                        OutlineCommand::Close => data.push('Z'),
                    }
                }
                pen += face.face.advance(glyph) * k;
            }
            if tracking != 0.0 {
                pen += tracking * size / 1000.0;
            }
        }
        data
    }
```

The host tests' stand-in font:

```rust
// From CodeBrix.WebPlatform.GameEngine/samples/GoddessTempleDiscovery/frontend/crates/goddesstemplediscovery-game/src/text.rs
    impl BoxFont {
        pub(crate) fn latin() -> Rc<dyn GlyphSource> {
            Rc::new(BoxFont { only: None, missing: "𒀭𒈹𒀀𒁀𒂗𒆠ᵈ".to_string(), advance: 600.0 })
        }
        pub(crate) fn cuneiform() -> Rc<dyn GlyphSource> {
            Rc::new(BoxFont { only: Some("𒀭𒈹𒀀𒁀𒂗𒆠".to_string()), missing: String::new(), advance: 900.0 })
        }
    }

    impl GlyphSource for BoxFont {
        fn units_per_em(&self) -> f32 {
            1000.0
        }
        fn glyph(&self, c: char) -> Option<u32> {
            if self.missing.contains(c) || self.only.as_ref().is_some_and(|o| !o.contains(c)) {
                return None;
            }
            Some(c as u32 + 1)
        }
        fn advance(&self, glyph: u32) -> f32 {
            if glyph == ' ' as u32 + 1 {
                250.0
            } else {
                self.advance
            }
        }
        fn outline(&self, glyph: u32) -> Vec<OutlineCommand> {
            if glyph == ' ' as u32 + 1 {
                return Vec::new();
            }
            vec![
                OutlineCommand::MoveTo(50.0, 0.0),
                OutlineCommand::LineTo(550.0, 0.0),
                OutlineCommand::QuadTo(560.0, 350.0, 550.0, 700.0),
                OutlineCommand::LineTo(50.0, 700.0),
                OutlineCommand::Close,
            ]
        }
    }
```

**Watch for.**
- No shaping and no kerning: a line is as wide as the sum of its glyphs'
  advances. The CardsAndDice crate ships its own card composer that lays text
  out with the WebGpu package's paragraph layout (shaping included) behind its
  own `CardFont` seam, with `FixedAdvanceCardFont` for host tests (CardsAndDice
  AGENT-README, TEXT ON CARDS); prefer it unless your cards need a layout of
  their own.

**See also.** "Compose cards with text drawn as outlines of the game's own
font" and "Compose self-contained SVG card faces and test them on the host" in
BLUEPRINTS-CardsAndDice.md.

## Scenes, tiles, sprites and cameras

### Build a scene of tile layers with parallax, wrapping, blocking tiles and a trigger

**Also seen in.** CodeBrix.WebPlatform.GameEngine/samples/GameEngineDemo/frontend/src/games/platformer.rs (layers from a Tiled map instead)

**When you want this.** A tile world the engine draws itself: a ground
layer the player stands on, a far background that moves slower than the camera, tiles that
block and tiles that only report a touch (coins, water, doors).

**The shape.** `managers.scenes.create_scene()` (the first scene becomes active), then
`scene.add_layer(columns, rows, tile_w, tile_h, z_order, parallax, CoordinateSystemType)`.
`layer_mut(id)` finds a layer in any scene; `set_wrap_horizontally(true)` repeats it
sideways; `tile_mut(c, r)` sets each tile's `frame` and `collision_type`
(`TileCollisionType::Blocking` or `Trigger`).

**Code.**

```rust
// From CodeBrix.WebPlatform.GameEngine/samples/GameEngineDemo/frontend/src/games/scenes.rs
/// Builds the world: the two layers, the runner with its animation and gravity, the camera following it.
pub fn build_world(engine: &mut Engine, f: Frames) -> Option<World> {
    let m = &mut engine.managers;
    let scene = m.scenes.create_scene();
    let s = m.scenes.scene_mut(scene)?;
    let back = s.add_layer(20, ROWS as u32, 16.0, 16.0, -1, 0.5, CoordinateSystemType::Orthogonal);
    let ground = s.add_layer(COLUMNS as u32, ROWS as u32, 16.0, 16.0, 0, 1.0, CoordinateSystemType::Orthogonal);
    {
        let layer = m.scenes.layer_mut(back)?;
        layer.set_wrap_horizontally(true);
        for c in 0..20 {
            for r in 6..ROWS {
                layer.tile_mut(c, r)?.frame = Some(f.brick);
            }
            if c % 5 == 1 {
                layer.tile_mut(c, 2)?.frame = Some(f.cloud);
            }
        }
    }
    {
        let layer = m.scenes.layer_mut(ground)?;
        for c in 0..COLUMNS {
            for r in 10..ROWS {
                let t = layer.tile_mut(c, r)?;
                t.frame = Some(f.ground);
                t.collision_type = TileCollisionType::Blocking;
            }
        }
        for (c, r) in [(BLOCK_COLUMN, 9), (BLOCK_COLUMN, 8), (22, 9), (30, 7), (31, 7), (32, 7)] {
            let t = layer.tile_mut(c, r)?;
            t.frame = Some(f.block);
            t.collision_type = TileCollisionType::Blocking;
        }
        let coin = layer.tile_mut(9, 9)?;
        coin.frame = Some(f.coin);
        coin.collision_type = TileCollisionType::Trigger;
    }
```

**Watch for.**
- `tile_mut` is bounds-checked and never wraps; `?` on it ends the build cleanly.
- Layers above `MAX_LAYER_CELLS` (2048 x 2048) are refused by `try_add_layer`; split large
  maps (PERFORMANCE TIPS). Tiles and sprites are culled to each view.

### Add an animated sprite with gravity that collides with the tiles

**Also seen in.** CodeBrix.WebPlatform.GameEngine/samples/GameEngineDemo/frontend/src/games/platformer.rs (the same runner on an imported map)

**When you want this.** A player character or enemy that walks on the ground, is stopped by
blocks and plays a walk cycle.

**The shape.** `sprites.create_sprite(layer, frame, Some(name), None)` (the "Actor" collision
profile by default); `set_position(grid)` in GRID CELLS of its layer;
`set_collision_type(TileCollisionType::Blocking)`; `movement.set_acceleration(..)` as gravity;
an `Animator` over a `FrameSequence` in a `Cycle` (a throttle in seconds per frame), started
and put on `sprite.animator`.

**Code.**

```rust
// From CodeBrix.WebPlatform.GameEngine/samples/GameEngineDemo/frontend/src/games/scenes.rs
    let runner = m.sprites.create_sprite(ground, f.run[0], Some("runner"), None).ok()?;
    {
        let p = m.sprites.get_mut(runner)?;
        p.set_position(Vector2::new(START.0, START.1)).ok()?;
        p.set_collision_type(TileCollisionType::Blocking);
        p.movement.set_acceleration(Vector2::new(0.0, 30.0));
        let sequence = FrameSequence::from_frames(f.run, CycleType::Repeating);
        let mut animator = Animator::with_cycle(Cycle::new(sequence, 0.12, "run"));
        animator.start_animation();
        p.animator = Some(animator);
    }
```

**Watch for.**
- A sprite collides ONLY once it has a collision type; the default is `None` (COMMON
  PITFALLS).
- Movement units are the mover's grid cells and seconds (velocity 6 is six cells a second).
- Collisions run automatically once per fixed step after movement; a solid mover is pushed
  back out and slides; a fast mover is swept in sub-steps.

### Make the camera follow the player inside the world's bounds, and zoom

**Also seen in.** CodeBrix.WebPlatform.GameEngine/samples/GameEngineDemo/frontend/src/games/platformer.rs (bounds from the imported map's size), CodeBrix.WebPlatform.GameEngine/samples/GameEngineDemo/frontend/src/games/coordinates.rs (center_on)

**When you want this.** A world larger than the screen.

**The shape.** The view manager starts with one full view (`first_view()`); its camera gets
`set_world_bounds_px(Some(rect))` and `follow_centered(FollowTarget::Sprite(id), None, true)`.
Zoom is the viewport's: `viewport().zoom()` and `viewport_mut().snap_zoom(z)` (or `zoom_to` for
a smooth change).

**Code.**

```rust
// From CodeBrix.WebPlatform.GameEngine/samples/GameEngineDemo/frontend/src/games/scenes.rs
    let view = m.views.first_view()?;
    let camera = m.views.view_mut(view)?.camera_mut();
    camera.set_world_bounds_px(Some(RectangleF::new(0.0, 0.0, COLUMNS as f32 * 16.0, ROWS as f32 * 16.0)));
    camera.follow_centered(FollowTarget::Sprite(runner), None, true);
    Some(World { back, ground, runner, view })
}
```

```rust
// From CodeBrix.WebPlatform.GameEngine/samples/GameEngineDemo/frontend/src/games/scenes.rs
    fn on_fixed_update(&mut self, engine: &mut Engine, step: FixedUpdateStep) {
        self.map.update(&mut engine.input, step.delta_seconds);
        let Some(world) = self.world else { return };
        let run = self.map.get_axis("Left", "Right", Some(GamepadStick::Left), false);
        let jump = self.map.was_pressed("Jump");
        if let Some(s) = engine.managers.sprites.get_mut(world.runner) {
            let v = s.movement.velocity();
            // A jump only from the ground (standing: no vertical speed).
            let vy = if jump && v.y.abs() < 0.01 { -11.0 } else { v.y };
            s.movement.set_velocity(Vector2::new(run * 6.0, vy));
        }
        if jump {
            self.jumps += 1;
        }
        let dt = step.delta_seconds as f32;
        if let Some(v) = engine.managers.views.view_mut(world.view) {
            let zoom = v.viewport().zoom();
            if self.map.is_held("ZoomIn") {
                v.viewport_mut().snap_zoom((zoom * (1.0 + dt)).min(4.0));
            }
            if self.map.is_held("ZoomOut") {
                v.viewport_mut().snap_zoom((zoom / (1.0 + dt)).max(0.5));
            }
        }
        if self.map.was_pressed("Boxes") {
```

**Watch for.** Zoom limits are 0.1 to 8 by default (`set_zoom_limits`); the sample clamps its own
range of 0.5 to 4.

### Show the collision boxes while debugging

**Also seen in.** CodeBrix.WebPlatform.GameEngine/samples/GameEngineDemo/frontend/src/games/save_restore.rs (the flag is saved and restored)

**When you want this.** Seeing why a sprite stops where it does.

**The shape.** A layer's `set_show_collision_boxes(on)` draws the collision boxes of its tiles and
sprites; `show_collision_boxes()` reads the flag back. `set_show_grid_lines` is the other
debug drawing.

**Code.**

```rust
// From CodeBrix.WebPlatform.GameEngine/samples/GameEngineDemo/frontend/src/games/scenes.rs
    /// Toggles the collision boxes of the ground layer.
    pub fn toggle_boxes(&mut self, engine: &mut Engine) {
        if let Some(l) = self.world.and_then(|w| engine.managers.scenes.layer_mut(w.ground)) {
            let on = l.show_collision_boxes();
            l.set_show_collision_boxes(!on);
        }
    }
```

### Split the screen into two views with their own cameras

**When you want this.** Two players, or a second camera looking at another part of the world at
another zoom.

**The shape.** `views.configure_vertical_split(left_zoom, right_zoom)` returns the two view ids;
each view's camera follows or snaps on its own. `configure_single_full_view(zoom, z)` joins
them again (a new view id: keep the game's copy of it up to date).

**Code.**

```rust
// From CodeBrix.WebPlatform.GameEngine/samples/GameEngineDemo/frontend/src/games/scenes.rs
    /// Splits the view in two (the left follows the runner, the right looks at the world's start zoomed 2x), or
    /// joins it again.
    pub fn toggle_split(&mut self, engine: &mut Engine) {
        let Some(world) = self.world else { return };
        let views = &mut engine.managers.views;
        if self.split.take().is_some() {
            let view = views.configure_single_full_view(1.0, 0);
            if let Some(v) = views.view_mut(view) {
                v.camera_mut().follow_centered(FollowTarget::Sprite(world.runner), None, true);
            }
            self.world = Some(World { view, ..world });
        } else {
            let (left, right) = views.configure_vertical_split(1.0, 2.0);
            if let Some(v) = views.view_mut(left) {
                v.camera_mut().follow_centered(FollowTarget::Sprite(world.runner), None, true);
            }
            if let Some(v) = views.view_mut(right) {
                v.camera_mut().snap_to(Vector2::ZERO);
            }
            self.split = Some((left, right));
            self.world = Some(World { view: left, ..world });
        }
    }
```

**Watch for.** The engine lays the full and split views out again when the render size changes;
`add_view(rect, zoom, z, bounds)` adds a view kept as placed (a minimap).

### Use the seven coordinate systems and pick the cell under the pointer

**When you want this.** Isometric, hexagonal or oblique boards - and clicking a cell on them.

**The shape.** `add_layer(.., CoordinateSystemType::..)` takes any of the seven systems
(`CoordinateSystemType::ALL`). One layer per system, all but one hidden with `set_visible`;
the camera is centred on `layer_bounds_world_px().center()`. A click is turned into a cell
with `views.view_at_screen_px(at)` and `view.screen_px_to_tile_cell(layer, at)`; the other way,
`world_px_to_screen_px(layer, cell_bounds_world_px(cell).center())`. Tiles are tinted per
cell (`tile.tint`).

**Code.**

```rust
// From CodeBrix.WebPlatform.GameEngine/samples/GameEngineDemo/frontend/src/games/coordinates.rs
impl CoordinatesGame {
    /// Makes the shapes sheet and the seven layers.
    pub fn build(&mut self, engine: &mut Engine) {
        let m = &mut engine.managers;
        let Ok(texture) = m.textures.register_rgba("shapes", art::SHAPES_W, art::SHAPES_H, art::shapes_sheet()) else { return };
        let sheet = m.tilesheets.add("shapes", texture, Size::new(art::SHAPES_W as i32, art::SHAPES_H as i32));
        if let Some(s) = m.tilesheets.get_mut(sheet) {
            s.default_region_mut().tile_size = Size::new(32, 32);
        }
        let Some(s) = m.tilesheets.get(sheet) else { return };
        let frames: Vec<_> = (0..5).map(|i| s.frame(i, 0)).collect();
        let scene = m.scenes.create_scene();
        for kind in CoordinateSystemType::ALL {
            let shape = match kind {
                CoordinateSystemType::Orthogonal => 0,
                CoordinateSystemType::IsometricRhombic | CoordinateSystemType::IsometricAxial => 1,
                CoordinateSystemType::HexAxialFlatTop => 2,
                CoordinateSystemType::HexAxialPointedTop => 3,
                _ => 4,
            };
            let (tw, th) = match kind {
                CoordinateSystemType::IsometricRhombic | CoordinateSystemType::IsometricAxial => (32.0, 16.0),
                _ => (24.0, 24.0),
            };
            let Some(sc) = m.scenes.scene_mut(scene) else { return };
            let id = sc.add_layer(SIDE as u32, SIDE as u32, tw, th, 0, 1.0, kind);
            if let Some(layer) = m.scenes.layer_mut(id) {
                for c in 0..SIDE {
                    for r in 0..SIDE {
                        if let Some(t) = layer.tile_mut(c, r) {
                            t.frame = Some(frames[shape]);
                            t.tint = Color::rgb(70 + 30 * c as u8, 90, 120 + 25 * r as u8);
                        }
                    }
                }
                layer.set_visible(false);
            }
            self.layers.push((kind, id));
        }
        self.show(engine, 0);
    }

    /// Shows one system's layer and centres the camera on it.
    pub fn show(&mut self, engine: &mut Engine, index: usize) {
        self.shown = index % self.layers.len().max(1);
        for (i, (_, id)) in self.layers.iter().enumerate() {
            if let Some(l) = engine.managers.scenes.layer_mut(*id) {
                l.set_visible(i == self.shown);
            }
        }
        let Some(&(_, id)) = self.layers.get(self.shown) else { return };
        let centre = engine.managers.scenes.layer(id).map(|l| l.layer_bounds_world_px().center()).unwrap_or_default();
        if let Some(view) = engine.managers.views.first_view() {
            if let Some(v) = engine.managers.views.view_mut(view) {
                v.camera_mut().center_on(centre);
                v.viewport_mut().snap_zoom(1.4);
            }
        }
    }

    /// The cell of the shown layer under a playfield point.
    pub fn cell_at(&self, engine: &Engine, at: Vector2) -> Option<Point> {
        let &(_, id) = self.layers.get(self.shown)?;
        let layer = engine.managers.scenes.layer(id)?;
        let view = engine.managers.views.view_at_screen_px(at)?;
        engine.managers.views.view(view)?.screen_px_to_tile_cell(layer, at)
    }

    /// The playfield point where a cell of the shown layer is drawn (its centre).
    pub fn cell_on_screen(&self, engine: &Engine, cell: Point) -> Option<Vector2> {
        let &(_, id) = self.layers.get(self.shown)?;
        let layer = engine.managers.scenes.layer(id)?;
        let view = engine.managers.views.first_view()?;
        let v = engine.managers.views.view(view)?;
        Some(v.world_px_to_screen_px(layer, layer.cell_bounds_world_px(cell).center()))
    }
```

```rust
// From CodeBrix.WebPlatform.GameEngine/samples/GameEngineDemo/frontend/src/games/coordinates.rs
        for event in engine.input.mouse.events().to_vec() {
            if event.kind == MouseEventKind::ButtonPressed(MouseButton::Left) {
                let kind = self.layers[self.shown].0;
                if let Some(cell) = self.cell_at(engine, event.position) {
                    self.picked = Some((kind, cell));
                    if let Some(l) = engine.managers.scenes.layer_mut(self.layers[self.shown].1) {
                        for c in 0..SIDE {
                            for r in 0..SIDE {
                                if let Some(t) = l.tile_mut(c, r) {
                                    t.tint = if (c, r) == (cell.x, cell.y) { Color::YELLOW } else { Color::rgb(70 + 30 * c as u8, 90, 120 + 25 * r as u8) };
                                }
                            }
                        }
                    }
                }
            }
        }
```

**Watch for.**
- Isometric layers here use a 2:1 tile (32 x 16); the others square tiles.
- Picking ignores display effects (AGENT-README, VIEWS AND CAMERAS).
- Check the shear of the two oblique systems before sharing oblique maps (AGENT-README).

### Import a Tiled map with an external tile set and read its spawn points

**When you want this.** Levels designed in the Tiled editor: layers, tile collisions from a
tile property, and an object layer with spawn points and goals.

**The shape.** `TiledMap::from_bytes(&tmx, &mut |source| ..)` asks a closure for each external
tile set by its file name. `map.import_into_managers(name, &mut engine.managers, scene, &mut
|tileset| Ok((texture, size)), &TiledMapImportOptions::default())` makes one layer per tile
layer and sets the cells' collision types from the `collision` property. The object groups
come back as DATA: nothing is spawned; the game reads its spawn point and goal and makes its
own sprite.

**Code.**

```rust
// From CodeBrix.WebPlatform.GameEngine/samples/GameEngineDemo/frontend/src/games/platformer.rs
impl Platformer {
    /// Imports the map (bytes the page loaded) with the tile set's texture, and places the runner at the map's
    /// "player" spawn object.
    pub fn import(&mut self, engine: &mut Engine, tmx: &[u8], tsx: &[u8], texture: codebrix_gameengine::ids::TextureId, texture_size: Size) -> Result<(), EngineError> {
        let tsx = tsx.to_vec();
        let map = TiledMap::from_bytes(tmx, &mut |source: &str| if source == "meadow.tsx" { Ok(tsx.clone()) } else { Err(EngineError::not_found(format!("the tile set {source}"))) })?;
        let frames = scenes::load_sheet(engine).ok_or_else(|| EngineError::invalid("the scene sheet"))?;
        let scene = engine.managers.scenes.create_scene();
        let import = map.import_into_managers("meadow", &mut engine.managers, scene, &mut |_set| Ok((texture, texture_size)), &TiledMapImportOptions::default())?;
        self.layers = import.layers.clone();
        let ground = *import.layers.first().ok_or_else(|| EngineError::invalid("the map has no layer"))?;

        // The spawn point and the goal are DATA of the object layer.
        for group in &import.object_groups {
            for o in &group.objects {
                match o.name.as_str() {
                    "player" => self.spawn = Vector2::new(o.bounds.x / 16.0, o.bounds.y / 16.0 - 1.0),
                    "goal" => self.goal = Some(o.bounds),
                    _ => {}
                }
            }
        }
        if let Some(l) = engine.managers.scenes.layer(ground) {
            self.coins_total = (0..24).flat_map(|c| (0..12).map(move |r| (c, r))).filter(|&(c, r)| l.tile(c, r).is_some_and(|t| t.frame.is_some_and(|f| (f.x, f.y) == (2, 1)))).count() as u32;
        }
        let m = &mut engine.managers;
        let runner = m.sprites.create_sprite(ground, frames.run[0], Some("runner"), None)?;
        if let Some(p) = m.sprites.get_mut(runner) {
            p.set_position(self.spawn)?;
            p.set_collision_type(TileCollisionType::Blocking);
            p.movement.set_acceleration(Vector2::new(0.0, 30.0));
            let mut animator = Animator::with_cycle(Cycle::new(FrameSequence::from_frames(frames.run, CycleType::Repeating), 0.12, "run"));
            animator.start_animation();
            p.animator = Some(animator);
        }
        if let Some(v) = m.views.first_view().and_then(|v| m.views.view_mut(v)) {
            v.camera_mut().set_world_bounds_px(Some(RectangleF::new(0.0, 0.0, import.map_size_px.width, import.map_size_px.height)));
            v.camera_mut().follow_centered(FollowTarget::Sprite(runner), None, true);
        }
        self.runner = Some(runner);
        self.import = Some(import);
        self.map = Some(InputActionMap::new(scenes::profile()));
        Ok(())
    }
```

What the map holds is described beside it, in `backend/GameEngineDemo.Assets/Files/Maps/MAPS.txt`
(a 24 x 12 orthogonal map of 16 px cells in CSV, the layers "ground" and "decor", an object
layer "spawns" with a point "player" and a rectangle "goal"; the tile set marks blocking
ground, dirt and stone, water and coins as triggers, and an animated water tile).

**Watch for.**
- Animated tiles are shown on their first frame; the game attaches animators
  (`import.animated_tiles`).
- Compressed layer data (zlib, gzip, zstd) is read; staggered-along-x maps and image-collection
  tile sets in tile layers are refused with `EngineError::Unsupported`.
- Placing a sprite somewhere new on purpose needs `collisions.forget_motion(..)` (see
  "Restore a save into a fresh engine with public setters" in
  BLUEPRINTS-SavesSettingsAndAssets.md); here the runner is created at the spawn point, so
  nothing is swept.

## Particles, lighting and display effects

### Emit particles on a layer and burst them where the player clicks

**Also seen in.** CodeBrix.WebPlatform.GameEngine/samples/GameEngineDemo/frontend/src/games/particle_test.rs

**When you want this.** Fountains, sparks, smoke, explosions in the world.

**The shape.** `particles.create_surface(ParticleSurfaceMode::Layer(layer), bounds, name,
max_particles)`; `surface_mut(id)` gets a seeded `random` and `add_emitter(ParticleEmitter {
.. })`. A one-off burst is `particles.burst(surface, &mut emitter, count)` with a burst emitter
(speed and angle ranges instead of velocity ranges). The mouse position is turned into world
pixels through the view (`screen_px_to_world_px`).

**Code.**

```rust
// From CodeBrix.WebPlatform.GameEngine/samples/GameEngineDemo/frontend/src/games/effects.rs
    pub fn build(engine: &mut Engine) -> EffectsGame {
        let mut g = EffectsGame::default();
        let Some(frames) = scenes::load_sheet(engine) else { return g };
        let Some(world) = scenes::build_world(engine, frames) else { return g };
        g.world = Some(world);
        let m = &mut engine.managers;
        let surface = m.particles.create_surface(ParticleSurfaceMode::Layer(world.ground), RectangleF::new(0.0, 0.0, 960.0, 192.0), Some("fountain"), 600);
        if let Some(s) = m.particles.surface_mut(surface) {
            s.random = SeededRandom::new(11);
            s.add_emitter(ParticleEmitter {
                position: Vector2::new(200.0, 158.0),
                emit_rate: 60.0,
                life_range: (0.6, 1.2),
                velocity_range_x: (-25.0, 25.0),
                velocity_range_y: (-110.0, -70.0),
                size_range: (1.5, 3.0),
                gravity_y: 120.0,
                color: Color::rgb(120, 200, 255),
                end_color: Some(Color::rgb(255, 255, 255)),
                alpha_end: 0.0,
                ..ParticleEmitter::default()
            });
        }
        g.surface = Some(surface);
```

```rust
// From CodeBrix.WebPlatform.GameEngine/samples/GameEngineDemo/frontend/src/games/effects.rs
    fn on_fixed_update(&mut self, engine: &mut Engine, _step: FixedUpdateStep) {
        // The torch follows the mouse (playfield -> world through the view).
        let mouse = engine.input.mouse.position();
        if let (Some(world), Some(torch)) = (self.world, self.torch) {
            let at = engine.managers.scenes.layer(world.ground).and_then(|l| engine.managers.views.view(world.view).map(|v| v.screen_px_to_world_px(l, mouse)));
            if let (Some(at), Some(t)) = (at, engine.managers.lighting.light_mut(torch)) {
                if engine.input.mouse.has_position() {
                    t.move_to(at);
                }
            }
            for event in engine.input.mouse.events().to_vec() {
                if event.kind == MouseEventKind::ButtonPressed(MouseButton::Left) {
                    if let (Some(s), Some(at)) = (self.surface, at) {
                        let mut burst = ParticleEmitter { position: at, life_range: (0.4, 0.9), speed_range: Some((40.0, 120.0)), angle_range_degrees: (0.0, 360.0), size_range: (1.5, 3.5), color: Color::rgb(255, 210, 80), end_color: Some(Color::rgb(255, 60, 30)), alpha_end: 0.0, ..ParticleEmitter::default() };
                        self.burst += engine.managers.particles.burst(s, &mut burst, 80);
                    }
                }
            }
        }
```

**Watch for.**
- A particle's size is its DIAMETER; set `max_particles` (CPU particles cost per particle).
- Each surface has its own `SeededRandom`: a seeded surface replays exactly. Particles freeze
  with a pause.
- Set the emitter and surface fields you need rather than relying on their default values
  (AGENT-README).

### Draw a free particle surface yourself and change every emitter's rate

**When you want this.** Particles in screen space (a menu's fireworks), or particles drawn at a z
order of the game's choosing.

**The shape.** `ParticleSurfaceMode::Free` makes a surface nobody draws for you; in `on_render`,
`particles.draw_surface(id, Transform2D::IDENTITY, &mut list)` fills a list the game submits.
An emitter's `blend_mode` makes one fountain additive. `surface.emitter_ids()` and
`emitter_mut(id)` change emitters later; `particles.clear(id)` empties the surface.

**Code.**

```rust
// From CodeBrix.WebPlatform.GameEngine/samples/GameEngineDemo/frontend/src/games/particle_test.rs
fn fountain(x: f32, color: Color, blend: BlendMode, rate: f32) -> ParticleEmitter {
    ParticleEmitter { position: Vector2::new(x, 170.0), emit_rate: rate, life_range: (0.8, 1.6), velocity_range_x: (-20.0, 20.0), velocity_range_y: (-140.0, -90.0), size_range: (1.5, 3.5), gravity_y: 110.0, color, end_color: Some(Color::rgb(255, 255, 255)), alpha_end: 0.0, blend_mode: blend, ..ParticleEmitter::default() }
}

impl Game for ParticleTest {
    fn on_fixed_update(&mut self, engine: &mut Engine, _step: FixedUpdateStep) {
        let p = &mut engine.managers.particles;
        if self.surface.is_none() {
            self.rate = 60.0;
            let s = p.create_surface(ParticleSurfaceMode::Free, RectangleF::new(0.0, 0.0, 320.0, 180.0), Some("test"), 2000);
            if let Some(surface) = p.surface_mut(s) {
                surface.random = SeededRandom::new(3);
                surface.add_emitter(fountain(70.0, Color::rgb(80, 160, 255), BlendMode::Alpha, self.rate));
                surface.add_emitter(fountain(160.0, Color::rgb(255, 120, 40), BlendMode::Additive, self.rate));
                surface.add_emitter(fountain(250.0, Color::rgb(140, 255, 120), BlendMode::Alpha, self.rate));
            }
            self.surface = Some(s);
        }
        let Some(s) = self.surface else { return };
        let k = &engine.input.keyboard;
        let change = if k.was_pressed_this_frame(KeyCode::ArrowUp) { 2.0 } else if k.was_pressed_this_frame(KeyCode::ArrowDown) { 0.5 } else { 1.0 };
        if change != 1.0 {
            self.rate = (self.rate * change).clamp(5.0, 640.0);
            if let Some(surface) = p.surface_mut(s) {
                for id in surface.emitter_ids() {
                    if let Some(e) = surface.emitter_mut(id) {
                        e.emit_rate = self.rate;
                    }
                }
            }
        }
        if k.was_pressed_this_frame(KeyCode::Space) {
            p.clear(s);
        }
        for event in engine.input.mouse.events().to_vec() {
            if event.kind == MouseEventKind::ButtonPressed(MouseButton::Left) {
                let mut burst = ParticleEmitter { position: event.position, life_range: (0.5, 1.2), speed_range: Some((30.0, 140.0)), angle_range_degrees: (0.0, 360.0), size_range: (1.5, 3.0), gravity_y: 40.0, color: Color::rgb(255, 230, 120), end_color: Some(Color::rgb(255, 40, 120)), alpha_end: 0.0, blend_mode: BlendMode::Additive, ..ParticleEmitter::default() };
                p.burst(s, &mut burst, 150);
                self.fireworks += 1;
            }
        }
    }

    fn on_render(&mut self, engine: &mut Engine, _frame: &FrameTime) {
        let count = self.surface.and_then(|s| engine.managers.particles.surface(s)).map(|s| s.particles().len()).unwrap_or(0);
        self.particles.clear();
        if let Some(s) = self.surface {
            engine.managers.particles.draw_surface(s, codebrix_gameengine::math::Transform2D::IDENTITY, &mut self.particles);
        }
        let snapshot = self.particles.publish();
        engine.submit(5, snapshot);
        let l = &mut self.hud;
        l.clear();
        hud::lines(l, &[format!("particles {count}  rate {:.0}/s each  fireworks {}", self.rate, self.fireworks), "click: fireworks   Up / Down: rate   Space: clear".to_string()]);
        let snapshot = l.publish();
        engine.submit(10, snapshot);
    }
```

### Turn game events into particle bursts on an engine particle surface

**Also seen in.** the engine's AGENT-README (particles)

**When you want this.** Explosions, pickups and hits should throw sparks
that the engine simulates, drawn between the world and the interface.

**The shape.** At start-up the game makes one FREE particle surface the size
of the playfield in the engine's `ParticleManager` (the engine advances it
every frame). A pure function maps each rules-crate event to zero or more
`Burst`s (count, speed, size, life, colour). `emit` turns each burst into a
one-off `ParticleEmitter` and calls `burst` on the surface; `draw` asks the
manager to draw the surface into the game's particle list, which is submitted
at the middle z-order.

**Code.**

```rust
// From CodeBrix.WebPlatform.GameEngine/samples/BrixInvaders/frontend/crates/brixinvaders-game/src/rendering/particle_effects.rs
impl ParticleEffects {
    /// Makes the free surface (1280 x 720, at most [`MAX_PARTICLES`], no surface gravity) in the
    /// engine's particle manager.
    pub fn new(particles: &mut ParticleManager) -> ParticleEffects {
        let surface = particles.create_surface(
            ParticleSurfaceMode::Free,
            RectangleF::new(0.0, 0.0, brixinvaders_rules::playfield::WIDTH as f32, brixinvaders_rules::playfield::HEIGHT as f32),
            Some(SURFACE_NAME),
            MAX_PARTICLES,
        );
        if let Some(s) = particles.surface_mut(surface) {
            s.gravity_x = 0.0;
            s.gravity_y = 0.0;
        }
        ParticleEffects { surface }
    }

    /// The surface.
    pub fn surface(&self) -> ParticleSurfaceId {
        self.surface
    }

    /// Bursts for every event that sparkles; returns the particles spawned.
    pub fn emit(&self, particles: &mut ParticleManager, events: &[GameEvent]) -> usize {
        let mut spawned = 0;
        for event in events {
            for b in bursts_for(event) {
                let mut emitter = ParticleEmitter {
                    position: Vector2::new(b.x as f32, b.y as f32),
                    emit_rate: 0.0,
                    life_range: b.life,
                    velocity_range_x: (-b.speed, b.speed),
                    velocity_range_y: (-b.speed, b.speed),
                    size_range: b.size,
                    color: color(b.colour),
                    gravity_x: 0.0,
                    gravity_y: 60.0,
                    jitter_x: 6.0,
                    jitter_y: 6.0,
                    spawn_distribution: ParticleSpawnDistribution::Gaussian,
                    ..ParticleEmitter::default()
                };
                spawned += particles.burst(self.surface, &mut emitter, b.count);
            }
        }
        spawned
    }

    /// Draws the live particles into a list (playfield pixels).
    pub fn draw(&self, particles: &ParticleManager, out: &mut DrawList) {
        particles.draw_surface(self.surface, Transform2D::IDENTITY, out);
    }

    /// Removes every particle (a new screen that should start clean).
    pub fn clear(&self, particles: &mut ParticleManager) {
        particles.clear(self.surface);
    }
}
```

```rust
// Adapted from CodeBrix.WebPlatform.GameEngine/samples/BrixInvaders/frontend/crates/brixinvaders-game/src/rendering/particle_effects.rs
/// The bursts one event makes (none for most events).
pub fn bursts_for(event: &GameEvent) -> Vec<Burst> {
    let (x, y) = (event.x, event.y);
    match event.kind {
        GameEventKind::EnemyDestroyed => vec![
            burst(x, y, 26, 220.0, (2.0, 5.0), (0.25, 0.6), burst_colour(event.colour)),
            burst(x, y, 10, 90.0, (4.0, 8.0), (0.2, 0.4), 0xFFFF_E9A8),
        ],
        // ...
        GameEventKind::BombDetonated => {
            (0..8).map(|i| burst(80.0 + f64::from(i) * 160.0, 300.0, 30, 380.0, (3.0, 9.0), (0.4, 0.9), 0xFFFF_FFFF)).collect()
        }
        _ => Vec::new(),
    }
}
```

```rust
// From CodeBrix.WebPlatform.GameEngine/samples/BrixInvaders/frontend/crates/brixinvaders-game/src/rendering/particle_effects.rs
    #[test]
    fn bursts_spawn_on_the_surface_draw_and_are_capped() {
        let mut manager = ParticleManager::new();
        let effects = ParticleEffects::new(&mut manager);
        let spawned = effects.emit(&mut manager, &[GameEvent::new(GameEventKind::PlayerDestroyed).at(640.0, 360.0)]);
        assert_eq!(spawned, 200);
        let mut list = DrawList::new();
        effects.draw(&manager, &mut list);
        assert!(list.count() >= 200);
        let many: Vec<GameEvent> = (0..40).map(|_| GameEvent::new(GameEventKind::BossDefeated).at(640.0, 360.0)).collect();
        effects.emit(&mut manager, &many);
        assert!(manager.active_particle_count() <= MAX_PARTICLES);
        manager.update(5.0);
        assert_eq!(manager.active_particle_count(), 0, "every burst dies within its life");
        effects.emit(&mut manager, &[GameEvent::new(GameEventKind::PowerUpCollected)]);
        effects.clear(&mut manager);
        assert_eq!(manager.active_particle_count(), 0);
    }
```

**Watch for.**
- `emit_rate: 0.0` with `burst(.., count)` gives a one-off burst rather than
  a continuous emitter.
- The surface's cap (`MAX_PARTICLES`) bounds the cost of a screen full of
  explosions; the test fires forty boss explosions to prove it holds.
- The events are taken from the session once per fixed step and emitted
  then; drawing happens in `on_render`.

### Draw short-lived impact flashes from hit events

**When you want this.** A brief flash where a bolt hits - not a particle
effect, just a sprite that grows, turns and fades for a fraction of a second.

**The shape.** The playfield painter keeps a bounded list of flashes (image,
position, age). Hit events add flashes; `update(dt)` ages them and drops the
expired ones; `paint_game` draws each one scaled, rotated and faded by its
age.

**Code.**

```rust
// From CodeBrix.WebPlatform.GameEngine/samples/BrixInvaders/frontend/crates/brixinvaders-game/src/rendering/playfield_painter.rs
    /// Advances the scrolling and the flashes.
    pub fn update(&mut self, dt: f64) {
        self.scroll_time += dt * self.star_speed;
        for flash in &mut self.flashes {
            flash.age += dt;
        }
        self.flashes.retain(|f| f.age < FLASH_SECONDS);
    }

    /// Turns hit events into impact flashes.
    pub fn add_flashes(&mut self, events: &[GameEvent]) {
        for event in events {
            let image = match event.kind {
                GameEventKind::EnemyShieldBroken | GameEventKind::BossHit | GameEventKind::MeteorHit => sprite_catalog::player_impact(),
                GameEventKind::PlayerHit | GameEventKind::ShieldAbsorbed => sprite_catalog::enemy_impact(),
                _ => continue,
            };
            if self.flashes.len() < MAX_FLASHES {
                self.flashes.push(Flash { image, x: event.x, y: event.y, age: 0.0 });
            }
        }
    }
```

```rust
// From CodeBrix.WebPlatform.GameEngine/samples/BrixInvaders/frontend/crates/brixinvaders-game/src/rendering/playfield_painter.rs
        for flash in &self.flashes {
            let size = 34.0 + (flash.age / FLASH_SECONDS * 24.0);
            frame.image(Layer::World, &flash.image, flash.x, flash.y, size, size, flash.age * 400.0, 1.0 - (flash.age / FLASH_SECONDS));
        }
```

**Watch for.** The game clears the flashes when play begins after a briefing
(`clear_flashes` in the step's screen-change loop), so a flash from the demo
or the last game does not linger.

### Light the world with a torch and darken it around the light

**When you want this.** Night scenes, caves, fog of war: darkness over the view with a hole where a
light is, the hole following the light.

**The shape.** `lighting.add_radial_light(colour, layer, centre, radius, name)` adds glow
(`light_mut(id)` sets `flicker_enabled`, moves it with `move_to`); `add_view_darkness(view,
layer, name)` darkens a view; `track_light(darkness, light, TrackOptions::default())` punches
the light through it; `remove_darkness(id)` lifts it.

**Code.**

```rust
// From CodeBrix.WebPlatform.GameEngine/samples/GameEngineDemo/frontend/src/games/effects.rs
        g.torch = Some(m.lighting.add_radial_light(Color::rgb(255, 200, 130), world.ground, Vector2::new(120.0, 120.0), 50.0, Some("torch")));
        if let Some(t) = g.torch.and_then(|t| m.lighting.light_mut(t)) {
            t.flicker_enabled = true;
        }
```

```rust
// From CodeBrix.WebPlatform.GameEngine/samples/GameEngineDemo/frontend/src/games/effects.rs
    /// Switches the darkness over the view (revealed around the torch).
    pub fn toggle_darkness(&mut self, engine: &mut Engine) {
        let Some(world) = self.world else { return };
        let m = &mut engine.managers;
        if let Some(d) = self.darkness.take() {
            m.lighting.remove_darkness(d);
        } else {
            let d = m.lighting.add_view_darkness(world.view, world.ground, Some("night"));
            if let Some(t) = self.torch {
                let _ = m.lighting.track_light(d, t, TrackOptions::default());
            }
            self.darkness = Some(d);
        }
    }
```

The torch follows the mouse in world pixels:

```rust
// From CodeBrix.WebPlatform.GameEngine/samples/GameEngineDemo/frontend/src/games/effects.rs
    fn on_fixed_update(&mut self, engine: &mut Engine, _step: FixedUpdateStep) {
        // The torch follows the mouse (playfield -> world through the view).
        let mouse = engine.input.mouse.position();
        if let (Some(world), Some(torch)) = (self.world, self.torch) {
            let at = engine.managers.scenes.layer(world.ground).and_then(|l| engine.managers.views.view(world.view).map(|v| v.screen_px_to_world_px(l, mouse)));
            if let (Some(at), Some(t)) = (at, engine.managers.lighting.light_mut(torch)) {
                if engine.input.mouse.has_position() {
                    t.move_to(at);
                }
            }
```

**Watch for.** Overlays are composited through render targets with the Multiply blend (the
effects self-test checks that the light map reaches the renderer).
`add_layer_darkness(layer, bounds, name)` darkens a room instead of the view.

### Run display effects on a view: fades, slides, fills, zooms and an earthquake

**When you want this.** Transitions between screens and moments of drama, without touching the
world.

**The shape.** `effects.run(EffectTarget::View(view) | Layer(layer), DisplayEffect::..)` returns
an `EffectId`; `effects.status(id)` reads its progress; `cancel` / `cancel_all` restore.

**Code.**

```rust
// From CodeBrix.WebPlatform.GameEngine/samples/GameEngineDemo/frontend/src/games/effects.rs
/// The display effects the page offers, by name.
pub const EFFECTS: [&str; 9] = ["fade out", "fade in", "slide in", "slide out", "fill", "erase", "zoom in", "zoom out", "earthquake"];

/// A display effect by its name (1 second each; the zoom to 2x).
pub fn effect_named(name: &str) -> Option<DisplayEffect> {
    Some(match name {
        "fade out" => DisplayEffect::fade_out(1.0),
        "fade in" => DisplayEffect::fade_in(1.0),
        "slide in" => DisplayEffect::slide_in(EffectDirection::FromLeftToRight, 1.0),
        "slide out" => DisplayEffect::slide_out(EffectDirection::FromLeftToRight, 1.0),
        "fill" => DisplayEffect::fill(EffectDirection::FromLeftToRight, 1.0),
        "erase" => DisplayEffect::erase(EffectDirection::FromLeftToRight, 1.0),
        "zoom in" => DisplayEffect::zoom_in(2.0, 1.0),
        "zoom out" => DisplayEffect::zoom_out(2.0, 1.0),
        "earthquake" => DisplayEffect::earthquake(1.0),
        _ => return None,
    })
}
```

```rust
// From CodeBrix.WebPlatform.GameEngine/samples/GameEngineDemo/frontend/src/games/effects.rs
    /// Runs a display effect on the view.
    pub fn run_effect(&mut self, engine: &mut Engine, name: &str) -> Option<EffectId> {
        let world = self.world?;
        let effect = effect_named(name)?;
        self.effect = engine.managers.effects.run(EffectTarget::View(world.view), effect).ok();
        self.effect
    }
```

**Watch for.**
- One effect per target per channel: a second replaces the first, carrying on from its value;
  what a finished effect leaves stays (a faded-out view stays transparent).
- Zoom and earthquake work on views only. Effects freeze with a pause.

### Show a splash overlay and a health bar over a sprite

**When you want this.** A logo or "Level 2" card that fades in, holds and fades out over the view;
a health bar that follows a character.

**The shape.** `SplashOverlay::new(view, SplashImage::Region(region), SplashOptions { .. })` added
with `components.add_splash`; `HealthBar::new(layer, HealthBarAnchor::Sprite(id), max, size,
offset)` added with `add_health_bar`, later `health_bar_mut(id).set_value(v)`.
`components.take_events()` reports `SplashHolding`, `SplashCompleted`, `HealthBarRemoved`.

**Code.**

```rust
// From CodeBrix.WebPlatform.GameEngine/samples/GameEngineDemo/frontend/src/games/effects.rs
    /// Shows a splash (Kenney's ship from the atlas; short timings).
    pub fn show_splash(&mut self, engine: &mut Engine) -> bool {
        let Some(world) = self.world else { return false };
        let Some(region) = engine.managers.images.get(SHEET, Some(SHIP)) else { return false };
        let options = SplashOptions { fade_in_seconds: 0.3, hold_seconds: 0.8, fade_out_seconds: 0.3, background: Color::from_rgba(0, 0, 0, 140), ..SplashOptions::default() };
        match SplashOverlay::new(world.view, SplashImage::Region(region), options) {
            Ok(s) => {
                self.splash = Some(engine.managers.components.add_splash(s));
                true
            }
            Err(_) => false,
        }
    }
```

```rust
// From CodeBrix.WebPlatform.GameEngine/samples/GameEngineDemo/frontend/src/games/effects.rs
        if let Ok(bar) = HealthBar::new(world.ground, HealthBarAnchor::Sprite(world.runner), 100.0, None, None) {
            g.bar = Some(m.components.add_health_bar(bar));
        }
```

**Watch for.** `SplashHolding` is the moment to load content behind the splash
(`wait_for_hold_work` keeps it holding until the game is ready).

## Screens, splashes and HUDs

### Give every screen its own painter, opened by a screen director

**When you want this.** A game with many screens (title, menus, briefing,
play, pause, game over, name entry, high scores, settings, credits). Each
screen draws differently and some animate from the moment they open.

**The shape.** A `PaintContext` carries everything a painter reads (the
session, the frame lists, the playfield painter, the device and profile for
prompts, a status line). A `ScreenDirector` follows the session's screen
changes, keeps the open screen's clock, and calls the one `paint` function
that dispatches to the screen's painter. A function says every screen has a
painter, and a test checks it.

**Code.**

```rust
// From CodeBrix.WebPlatform.GameEngine/samples/BrixInvaders/frontend/crates/brixinvaders-game/src/screens/mod.rs
/// Everything a screen needs to draw one frame.
pub struct PaintContext<'a> {
    /// The session.
    pub session: &'a GameSession,
    /// The frame being built.
    pub frame: &'a mut FrameLists,
    /// The playfield painter (worlds, flashes, stars).
    pub playfield: &'a mut PlayfieldPainter,
    /// The device the prompts are shown for.
    pub device: InputDevice,
    /// The gamepad profile (which buttons fire and bomb).
    pub profile: GamepadProfile,
    /// The gamepad status line on the settings screen.
    pub gamepad_status: &'a str,
}
```

```rust
// From CodeBrix.WebPlatform.GameEngine/samples/BrixInvaders/frontend/crates/brixinvaders-game/src/screens/mod.rs
    /// Opens the painter of `screen` when it is not already open.
    pub fn follow(&mut self, screen: GameScreen) {
        if self.open && screen == self.current {
            return;
        }
        self.open = true;
        self.current = screen;
        self.open_time = 0.0;
        if screen == GameScreen::Credits {
            self.credits = credits_lines();
        }
    }

    /// Advances the open painter's clock.
    pub fn update(&mut self, dt: f64) {
        self.open_time += dt;
    }

    /// Draws the open screen.
    pub fn paint(&self, context: &mut PaintContext<'_>) {
        if self.open {
            painters::paint(self.current, self.open_time, &self.credits, context);
        }
    }
```

```rust
// Adapted from CodeBrix.WebPlatform.GameEngine/samples/BrixInvaders/frontend/crates/brixinvaders-game/src/screens/painters.rs
/// Draws a screen.
pub fn paint(screen: GameScreen, open_time: f64, credits: &[CreditsLine], context: &mut PaintContext<'_>) {
    match screen {
        GameScreen::Splash => splash(context),
        GameScreen::Title => title(context, open_time),
        // ...
        GameScreen::Playing => playing(context, open_time),
        GameScreen::Paused => paused(context),
        // ...
        GameScreen::Settings => settings(context),
        GameScreen::Credits => credits_screen(context, credits),
    }
}
```

A typical painter: a backdrop, a pulsing title, a menu panel built from the
rules crate's menu items, a footer with device-specific prompts and the
transient message:

```rust
// From CodeBrix.WebPlatform.GameEngine/samples/BrixInvaders/frontend/crates/brixinvaders-game/src/screens/painters.rs
fn title(c: &mut PaintContext<'_>, open_time: f64) {
    let time = c.time();
    c.playfield.star_speed = 0.35;
    c.playfield.paint_backdrop(c.frame, SpaceBackground::DarkPurple, Some(sprite_catalog::planet(7)), CENTER_X, 900.0, 1000.0, 0.95);
    paint_fleet(c.frame, time);
    let pulse = 0.85 + (0.15 * (open_time * 2.0).sin());
    c.frame.text(GAME_TITLE, CENTER_X + 4.0, 134.0, Face::Future, 84.0, 0xB000_0000, TextAlign::Center, 1.0);
    c.frame.text(GAME_TITLE, CENTER_X, 130.0, Face::Future, 84.0, palette::ACCENT, TextAlign::Center, pulse);
    c.frame.centred("DEFEND THE SECTORS", CENTER_X, 190.0, Face::Thin, 20.0, palette::TEXT);
    let screens = c.session.screens();
    let best = c.session.high_scores().best_score(screens.difficulty());
    if best > 0 {
        let text = format!("BEST ON {}: {}", screens.difficulty().name().to_uppercase(), ui::format_score(best));
        c.frame.centred(&text, CENTER_X, 226.0, Face::Future, 16.0, palette::GOLD);
    }
    let items = screens.title_items();
    let panel_height = 30.0 + 60.0 * items.len() as f64;
    ui::panel(c.frame, CENTER_X, 280.0 + panel_height / 2.0, 480.0, panel_height, 0.85);
    for (i, item) in items.iter().enumerate() {
        ui::menu_row(c.frame, title_item_text(*item), CENTER_X, 310.0 + i as f64 * 60.0, screens.title_cursor() == *item, time);
    }
    c.frame.centred(CREDIT_LINE, CENTER_X, 634.0, Face::Thin, 14.0, palette::TEXT);
    ui::footer(c.frame, &format!("{} Choose    {} Select", prompts::navigate(c.device), prompts::confirm(c.device)));
    ui::message(c.frame, c.session);
}
```

**Watch for.**
- Painters read the session and never change it; everything that changes
  happens in the fixed step.
- The title menu's items come from the rules crate's machine
  (`title_items()`), so the browser's missing Quit item disappears from the
  painted menu without a painter change.
- The credits are built once when their screen opens, not every frame.

### Share overlay furniture: panels, headings, menu rows, footers, messages

**When you want this.** Every menu screen uses the same panel, heading with a
shadow, highlighted row with a bobbing cursor, a prompt footer along the
bottom and a fading message box.

**The shape.** A `ui` module of free functions over `FrameLists`, positioned
in playfield coordinates from the rules crate's playfield size.

**Code.**

```rust
// From CodeBrix.WebPlatform.GameEngine/samples/BrixInvaders/frontend/crates/brixinvaders-game/src/screens/ui.rs
/// The centre x of the playfield.
pub const CENTER_X: f64 = playfield::WIDTH / 2.0;

/// Draws a panel centred on x, y.
pub fn panel(frame: &mut FrameLists, x: f64, y: f64, width: f64, height: f64, alpha: f64) {
    frame.rectangle(Layer::Overlay, x, y, width, height, palette::PANEL, palette::PANEL_EDGE, 2.0, 12.0, alpha);
}

/// Dims the whole playfield.
pub fn veil(frame: &mut FrameLists, alpha: f64) {
    frame.rectangle(Layer::Overlay, CENTER_X, playfield::HEIGHT / 2.0, playfield::WIDTH, playfield::HEIGHT, palette::VEIL, palette::NONE, 0.0, 0.0, alpha);
}

/// Draws a screen heading (with its shadow) centred at y.
pub fn heading(frame: &mut FrameLists, text: &str, y: f64, size: f64) {
    frame.text(text, CENTER_X + 2.0, y + 3.0, Face::Future, size, 0xC000_0000, TextAlign::Center, 1.0);
    frame.text(text, CENTER_X, y, Face::Future, size, palette::ACCENT, TextAlign::Center, 1.0);
}

/// Draws one menu row (28 px text), highlighted with the cursor when selected.
pub fn menu_row(frame: &mut FrameLists, text: &str, x: f64, y: f64, selected: bool, time: f64) {
    let size = 28.0;
    if selected {
        frame.rectangle(Layer::Overlay, x, y, 420.0, size + 20.0, palette::ROW_HIGHLIGHT, palette::ACCENT, 1.5, 8.0, 1.0);
        let bob = (time * 8.0).sin() * 4.0;
        frame.image(Layer::Overlay, &sprite_catalog::cursor(), x - 190.0 + bob, y, 26.0, 26.0, 0.0, 1.0);
    }
    frame.text(text, x, y, Face::Future, size, if selected { palette::TEXT } else { palette::DIM }, TextAlign::Center, 1.0);
}

/// Draws the control prompts along the bottom.
pub fn footer(frame: &mut FrameLists, text: &str) {
    frame.text(text, CENTER_X, playfield::HEIGHT - 24.0, Face::Thin, 15.0, palette::DIM, TextAlign::Center, 1.0);
}

/// Draws the transient message (a link that could not be opened), when there is one.
pub fn message(frame: &mut FrameLists, session: &GameSession) {
    let Some(text) = session.message() else { return };
    let alpha = session.message_time_left().min(1.0);
    frame.rectangle(Layer::Overlay, CENTER_X, 640.0, 520.0, 44.0, 0xE040_0A0A, palette::DANGER, 2.0, 8.0, alpha);
    frame.text(text, CENTER_X, 640.0, Face::Future, 18.0, palette::TEXT, TextAlign::Center, alpha);
}
```

**Watch for.** The message fades over its last second because its alpha is
the time it has left, capped at one.

### Draw a scrolling backdrop and parallax stars as a pure function of time

**When you want this.** A moving space backdrop on every screen, with no
per-object state to update and identical output for the same time (so tests
can compare draw commands).

**The shape.** A star field is laid out once from a seed (far dots, middle
dots, a few near star sprites); `paint` computes every star's position from
the scroll time and layer speed and adds it to the world list. The backdrop
tiles a background picture across the playfield with a slow offset, adds an
optional slowly turning planet, then the stars. The painter's `star_speed`
lets each screen choose how fast it drifts.

**Code.**

```rust
// From CodeBrix.WebPlatform.GameEngine/samples/BrixInvaders/frontend/crates/brixinvaders-game/src/rendering/star_field.rs
    /// Adds the stars to the world list for `time` seconds of scrolling.
    pub fn paint(&self, frame: &mut FrameLists, time: f64, speed_factor: f64) {
        for star in &self.stars {
            let y = wrap(star.y + (time * LAYER_SPEEDS[star.layer] * speed_factor), playfield::HEIGHT + 20.0) - 10.0;
            let twinkle = 0.65 + (0.35 * ((time * (1.5 + (star.phase * 2.0))) + (star.phase * 10.0)).sin());
            match star.layer {
                0 => frame.circle(Layer::World, star.x, y, 1.0, 0xFF9D_B4D8, 0.55 * twinkle),
                1 => frame.circle(Layer::World, star.x, y, 1.6, 0xFFE6_EEFF, 0.8 * twinkle),
                _ => frame.image(Layer::World, &sprite_catalog::star(star.kind), star.x, y, 16.0, 16.0, time * 20.0 * (star.phase - 0.5), twinkle),
            }
        }
    }
}

fn wrap(value: f64, period: f64) -> f64 {
    ((value % period) + period) % period
}
```

```rust
// From CodeBrix.WebPlatform.GameEngine/samples/BrixInvaders/frontend/crates/brixinvaders-game/src/rendering/playfield_painter.rs
    /// Draws the space backdrop: a tiled Kenney background, a planet (or none) and the stars.
    #[allow(clippy::too_many_arguments)]
    pub fn paint_backdrop(&self, frame: &mut FrameLists, background: SpaceBackground, planet: Option<&str>, planet_x: f64, planet_y: f64, planet_size: f64, planet_alpha: f64) {
        let tile = BACKGROUND_TILE;
        let offset = (self.scroll_time * 6.0) % tile;
        let image = sprite_catalog::background(background);
        let mut y = -tile + offset;
        while y < playfield::HEIGHT + tile {
            let mut x = 0.0;
            while x < playfield::WIDTH {
                frame.image(Layer::World, image, x + (tile / 2.0), y + (tile / 2.0), tile + 1.0, tile + 1.0, 0.0, 1.0);
                x += tile;
            }
            y += tile;
        }
        if let Some(planet) = planet {
            frame.image(Layer::World, planet, planet_x, planet_y, planet_size, planet_size, self.scroll_time * 0.6, planet_alpha);
        }
        self.stars.paint(frame, self.scroll_time, 1.0);
    }
```

```rust
// From CodeBrix.WebPlatform.GameEngine/samples/BrixInvaders/frontend/crates/brixinvaders-game/src/rendering/star_field.rs
    #[test]
    fn the_field_is_a_pure_function_of_time() {
        let mut a = FrameLists::default();
        let mut b = FrameLists::default();
        StarField::new(5).paint(&mut a, 7.0, 0.5);
        StarField::new(5).paint(&mut b, 7.0, 0.5);
        assert_eq!(a.world.commands(), b.world.commands());
    }
```

**Watch for.**
- Tiles are drawn one pixel larger than their spacing (`tile + 1.0`) so no
  seam shows between them.
- The rules crate's seeded random source lays out the stars, so the field is
  the same on every run and on every machine.

### Compose a timed splash from sprites and text with fades

**When you want this.** A title card that fades in, holds and fades out,
composed from the game's own art (a gradient sky, a planet, a silhouetted
fleet, the title) and drawn every frame rather than pre-rendered.

**The shape.** Two pure functions of the time since the splash began: its
opacity and whether it is over. The fixed step advances a splash clock and
tells the session when it is complete; `on_render` paints the splash over the
current screen at the current opacity. Tinted images give the silhouettes.

**Code.**

```rust
// From CodeBrix.WebPlatform.GameEngine/samples/BrixInvaders/frontend/crates/brixinvaders-game/src/rendering/splash.rs
/// The splash's opacity `seconds` after it began (0 before and after).
pub fn alpha_at(seconds: f64) -> f64 {
    if !(0.0..TOTAL_SECONDS).contains(&seconds) {
        0.0
    } else if seconds < FADE_IN_SECONDS {
        seconds / FADE_IN_SECONDS
    } else if seconds < FADE_IN_SECONDS + HOLD_SECONDS {
        1.0
    } else {
        (TOTAL_SECONDS - seconds) / FADE_OUT_SECONDS
    }
}

/// Whether the splash is over `seconds` after it began.
pub fn is_complete(seconds: f64) -> bool {
    seconds >= TOTAL_SECONDS
}
```

```rust
// From CodeBrix.WebPlatform.GameEngine/samples/BrixInvaders/frontend/crates/brixinvaders-game/src/rendering/splash.rs
    // The fleet, as a silhouette with a cyan rim.
    for row in 0..4 {
        let columns = 11 - row;
        let size = 50.0 + f64::from(row) * 6.0;
        for column in 0..columns {
            let role = EnemyRole::ALL[((row + column) % 5) as usize];
            let colour = EnemyColour::ALL[(row % 4) as usize];
            let key = sprite_catalog::enemy(role, colour);
            let x = (WIDTH / 2.0) + ((f64::from(column) - (f64::from(columns - 1) / 2.0)) * (size + 26.0));
            let y = 330.0 + f64::from(row) * (size + 12.0);
            frame.image_tinted(Layer::Overlay, &key, x, y - 2.0, size, size, rgba(92, 225, 255, 255), alpha * 110.0 / 255.0);
            frame.image_tinted(Layer::Overlay, &key, x, y, size, size, rgba(10, 8, 24, 255), alpha * 235.0 / 255.0);
        }
    }
```

```rust
// From CodeBrix.WebPlatform.GameEngine/samples/BrixInvaders/frontend/crates/brixinvaders-game/src/game.rs
        if self.session.current_screen() == GameScreen::Splash {
            self.splash_time += dt;
            if splash::is_complete(self.splash_time) {
                self.session.notify_splash_complete();
            }
        }
```

**Watch for.**
- `paint` returns at once when the opacity is zero, so the splash costs
  nothing after it ends (a test checks an empty list at alpha 0).
- A tinted copy offset by two pixels under a dark tinted copy gives the rim
  light without any shader.

### Paint a heads-up display and stage banners from the running simulation

**When you want this.** In play, the score, chain, sector and wave, lives,
bombs, power-up timers, a boss health bar and short banners ("WAVE 3",
"WARNING - BOSS INCOMING") belong in a band over the playfield, drawn from
the rules crate's state every frame.

**The shape.** A `hud` module reads the `GameSimulation` (never changes it)
and draws into the overlay list: a translucent band, text on the left, centre
and right, repeated small icons for lives and bombs (with a count once there
are too many to show), and helpers for the timers, the boss bar and the
banner. A pure `banner_for` picks the banner text from the stage phase.

**Code.**

```rust
// From CodeBrix.WebPlatform.GameEngine/samples/BrixInvaders/frontend/crates/brixinvaders-game/src/hud.rs
/// The banner for the current stage, if any.
pub fn banner_for(game: &GameSimulation) -> Option<String> {
    match game.phase() {
        StagePhase::WaveIntro => Some(format!("WAVE {}", game.wave())),
        StagePhase::WaveIntermission if game.meteors().is_shower_active() => Some("METEOR SHOWER".to_string()),
        StagePhase::BossWarning => Some("WARNING - BOSS INCOMING".to_string()),
        StagePhase::SectorComplete => Some("SECTOR CLEAR".to_string()),
        _ => None,
    }
}
```

```rust
// From CodeBrix.WebPlatform.GameEngine/samples/BrixInvaders/frontend/crates/brixinvaders-game/src/hud.rs
    // Lives and bombs, right.
    let life = sprite_catalog::life_icon(game.setup().ship_shape(), game.setup().ship_colour());
    let lives = game.player().lives().max(0);
    let shown = lives.min(5);
    for i in 0..shown {
        frame.image(Layer::Overlay, &life, width - 36.0 - f64::from(i) * 30.0, 16.0, 26.0, 20.0, 0.0, 1.0);
    }
    if lives > shown {
        frame.text(&format!("x{lives}"), width - 36.0 - f64::from(shown) * 30.0, 17.0, Face::Future, 14.0, palette::TEXT, TextAlign::Right, 1.0);
    }
```

**Watch for.**
- The band's height is the rules crate's `HUD_HEIGHT`, the strip where
  nothing spawns, so the HUD never covers play.
- The same HUD is painted over the attract demo, from the demo's simulation.

### Enable HUD buttons from the rules engine's legal actions

**When you want this.** A game-drawn button must look disabled and take no
click when its action is not legal - and the HUD should never work a rule out
for itself.

**The shape.** `buttons` asks the engine for its legal actions (only on a human
turn with the table idle) and enables each button when an action of its kind
is among them. `button` draws the plate at full or half alpha and adds a hit
region only when enabled, so a disabled button is simply not hit. Host tests
read the published snapshot's hit regions.

**Code.**

```rust
// From CodeBrix.WebPlatform.GameEngine/samples/GoddessTempleDiscovery/frontend/crates/goddesstemplediscovery-game/src/hud.rs
    #[allow(clippy::too_many_arguments)]
    fn buttons(&self, list: &mut DrawList, deco: &mut dyn DecoDrawer, layout: TableLayout, session: &TableSession, table: &TableSnapshot, controls: &PlayerControls, frame: &HudFrame) {
        let engine = session.engine();
        let human = frame.is_human_turn && !table.busy;
        let legal = if human { engine.legal_actions() } else { Vec::new() };
        if controls.mode == ControlMode::Publish {
            let preview = engine.preview_report(controls.publish_selection());
            let label = if controls.publish_selection().is_empty() { "PICK FINDS".to_string() } else { format!("PUBLISH {} · {} PTS", controls.publish_selection().len(), preview.points) };
            self.button(list, deco, layout.button(0), &label, ids::CONFIRM, human && preview.can_publish, true);
            self.button(list, deco, layout.button(1), "CANCEL", ids::CANCEL, true, false);
            return;
        }
        if controls.mode == ControlMode::Survey {
            self.button(list, deco, layout.button(0), "PICK A TRENCH", ids::SURVEY, false, true);
            self.button(list, deco, layout.button(1), "CANCEL", ids::CANCEL, true, false);
            return;
        }
        let state = engine.state();
        let rolling = matches!(state.phase(), GamePhase::AwaitRoll | GamePhase::SeasonStart);
        let any = |f: fn(&GameAction) -> bool| legal.iter().any(f);
        self.button(list, deco, layout.button(0), "ROLL", ids::ROLL, any(|a| matches!(a, GameAction::Roll)), rolling && human);
        self.button(list, deco, layout.button(1), "END TURN", ids::END_TURN, any(|a| matches!(a, GameAction::EndTurn)), !rolling && human);
        self.button(list, deco, layout.button(2), "STUDY", ids::STUDY, any(|a| matches!(a, GameAction::Study { .. })), false);
        self.button(list, deco, layout.button(3), if engine.free_survey_available() { "SURVEY · FREE" } else { "SURVEY" }, ids::SURVEY, any(|a| matches!(a, GameAction::Survey { .. })), false);
        self.button(list, deco, layout.button(4), "PUBLISH", ids::PUBLISH, any(|a| matches!(a, GameAction::Publish { .. })), false);
        self.button(list, deco, layout.button(5), "RE-ROLL", ids::REROLL, any(|a| matches!(a, GameAction::Reroll { .. })), false);
```

```rust
// From CodeBrix.WebPlatform.GameEngine/samples/GoddessTempleDiscovery/frontend/crates/goddesstemplediscovery-game/src/hud.rs
    #[allow(clippy::too_many_arguments)]
    fn button(&self, list: &mut DrawList, deco: &mut dyn DecoDrawer, r: Rect, label: &str, id: &str, enabled: bool, primary: bool) {
        deco.fill(list, if primary && enabled { "deco-button-plate-active" } else { "deco-button-plate" }, r, if enabled { 1.0 } else { 0.45 }, 0.0);
        let mut size = 11.5;
        while size > 8.0 && self.measure(label, Face::Bold, size, 0.1) > r.width() - 34.0 {
            size -= 0.5;
        }
        self.tracked(list, label, r.mid_x(), r.mid_y(), Face::Bold, size, if primary && enabled { NIGHT } else { LIMESTONE }, 0.1, TextAlign::Center, if enabled { 1.0 } else { 0.5 });
        if enabled {
            list.hit_region(r.mid_x(), r.mid_y(), r.width(), r.height(), id);
        }
    }
```

```rust
// From CodeBrix.WebPlatform.GameEngine/samples/GoddessTempleDiscovery/frontend/crates/goddesstemplediscovery-game/src/hud.rs
    #[test]
    fn the_buttons_follow_the_legal_actions_of_a_human_turn() {
        let (session, table) = started_human(2718);
        let mut list = DrawList::new();
        let mut deco = Recording::default();
        let frame = HudFrame { is_human_turn: true, ..HudFrame::default() };

        HudPainter::new(&Even).paint_over(&mut list, &mut deco, &TableSnapshot::of(&table, &session), Some(&session), &PlayerControls::new(), &frame, session.layout());
        let snap = list.publish();

        assert!(snap.hit_region(ids::ROLL).is_some(), "a human turn starts by rolling");
        assert!(snap.hit_region(ids::END_TURN).is_none());
        assert!(snap.hit_region(ids::JOURNAL).is_some() && snap.hit_region(ids::SETTINGS).is_some() && snap.hit_region(ids::GALLERY).is_some());
        assert!(deco.drawn.iter().any(|k| k == "deco-button-plate-active"));
    }

    #[test]
    fn a_computer_turn_offers_no_action_button() {
        let (session, table) = started_human(2718);
        let mut list = DrawList::new();
        let frame = HudFrame { is_human_turn: false, ..HudFrame::default() };

        HudPainter::new(&Even).paint_over(&mut list, &mut Recording::default(), &TableSnapshot::of(&table, &session), Some(&session), &PlayerControls::new(), &frame, session.layout());
        let snap = list.publish();

        assert!(snap.hit_region(ids::ROLL).is_none());
        assert!(snap.hit_region(ids::SETTINGS).is_some());
    }
```

**Watch for.** `list.hit_region` is never drawn; the snapshot's `hit_test`
answers the last region added that holds the point (AGENT-README, DRAWING).

**See also.** "Paint a HUD into draw lists around the table and submit it" in
BLUEPRINTS-CardsAndDice.md, where `paint_over` is called.

### Keep credits as styled data lines that painters and tests both read

**When you want this.** A credits screen with headings, body lines, spacers
and clickable links, whose content a test can check (every art pack named,
every link present) without painting.

**The shape.** A `CreditsLine` holds text, a style and an optional URL, with
constructors per style; `credits_lines()` builds the list from constants.
The credits painter walks the list (adding a hit region per link line), and a
unit test checks the content.

**Code.**

```rust
// From CodeBrix.WebPlatform.GameEngine/samples/BrixInvaders/frontend/crates/brixinvaders-game/src/credits.rs
/// One line of the credits screen.
#[derive(Clone, Debug, PartialEq, Eq, Hash)]
pub struct CreditsLine {
    /// The text shown.
    pub text: String,
    /// How it is drawn.
    pub style: CreditsLineStyle,
    /// The address a link opens.
    pub url: Option<String>,
}
```

```rust
// From CodeBrix.WebPlatform.GameEngine/samples/BrixInvaders/frontend/crates/brixinvaders-game/src/credits.rs
    #[test]
    fn the_credits_carry_every_pack_the_kenney_links_and_the_music_card() {
        let lines = credits_lines();
        for pack in PACK_CREDITS {
            assert!(lines.iter().any(|l| l.text == pack));
        }
        let links: Vec<&str> = lines.iter().filter_map(|l| l.url.as_deref()).collect();
        assert_eq!(links, vec![KENNEY_SITE_URL, PATREON_URL, BUNDLE_URL]);
        assert!(lines.iter().any(|l| l.style == CreditsLineStyle::Heading && l.text == "MUSIC"));
        assert!(lines.iter().filter(|l| l.style == CreditsLineStyle::Link).all(|l| l.url.is_some()));
    }
```

**Watch for.** The pack credits are copied from each pack's own licence text,
so the credits and the site's notices name the art the same way.

### Make a clickable credits card and credits screen out of hit regions

**When you want this.** The game credits the art it uses, on a card with
pictures and on a scrolling credits screen, and the links in them should open
when clicked or tapped.

**The shape.** The painter draws the card's pictures and text and adds a hit
region over the link area whose id is the URL. The credits screen walks a
list of styled lines and adds a hit region for each link line. The fixed step
hit-tests clicks and taps against the published overlay (see "Open links from
overlay hit regions and show a message when the browser refuses" in
BLUEPRINTS-ApplicationAndBuild-PagesAndPanes.md).

**Code.**

```rust
// From CodeBrix.WebPlatform.GameEngine/samples/BrixInvaders/frontend/crates/brixinvaders-game/src/screens/kenney_card.rs
/// Draws the card centred on x, y and registers the bundle link as a hit region.
pub fn paint(context: &mut PaintContext<'_>, x: f64, y: f64) {
    let device = context.device;
    let frame = &mut *context.frame;
    ui::panel(frame, x, y, WIDTH, HEIGHT, 0.95);
    let left = x - (WIDTH / 2.0);
    let top = y - (HEIGHT / 2.0);
    let mut preview_x = left + 90.0;
    for preview in sprite_catalog::PACK_PREVIEWS {
        frame.image(Layer::Overlay, preview, preview_x, top + 70.0, 150.0, 100.0, 0.0, 1.0);
        preview_x += 160.0;
    }
    frame.text(CREDIT_LINE, left + 20.0, top + 150.0, Face::Future, 17.0, palette::TEXT, TextAlign::Left, 1.0);
    frame.text(PACKS_LINE, left + 20.0, top + 180.0, Face::Thin, 14.0, palette::DIM, TextAlign::Left, 1.0);

    let promo_x = x + (WIDTH / 2.0) - 170.0;
    let promo_y = top + 88.0;
    frame.image(Layer::Overlay, sprite_catalog::PROMO_CARD, promo_x, promo_y, 230.0, 153.0, 0.0, 1.0);
    frame.text(BUNDLE_CAPTION, promo_x, top + 186.0, Face::Future, 11.0, palette::ACCENT, TextAlign::Center, 1.0);
    let hint = format!("{} or click to open", prompts::link(device));
    frame.text(&hint, promo_x, top + 208.0, Face::Thin, 11.0, palette::DIM, TextAlign::Center, 1.0);
    frame.hit_region(promo_x, top + 110.0, 300.0, 210.0, BUNDLE_URL);
}
```

```rust
// From CodeBrix.WebPlatform.GameEngine/samples/BrixInvaders/frontend/crates/brixinvaders-game/src/screens/painters.rs
            CreditsLineStyle::Link => {
                c.frame.centred(&line.text, CENTER_X, y, Face::Future, 17.0, palette::GOLD);
                if let Some(url) = &line.url {
                    c.frame.hit_region(CENTER_X, y, 820.0, 26.0, url);
                }
                y += 28.0;
            }
```

**Watch for.** A keyboard or gamepad shortcut (K, Y) asks for the same link
through the screen machine's `OpenKenneyLink` command; from a gamepad the
browser will usually refuse the tab, and the game shows its message.

## Drawing every pixel yourself

### Draw every pixel yourself with the pixel-frame presenter

**When you want this.** A retro game or an emulator that renders whole frames into a byte buffer
(indexed with a palette, or RGBA) at its own tic rate.

**The shape.** The render resolution IS the frame size and the fixed step runs at the tic rate.
A `PixelFramePresenter` is configured (size, format, orientation, scale mode, filter) and given
a palette; each fixed step builds a frame and `present_frame(&bytes)`. In `on_render`, a
`PixelFrameHost` uploads the newest frame into a texture (`update`) and `draw(render_size)`
gives a snapshot to submit.

**Code.**

```rust
// From CodeBrix.WebPlatform.GameEngine/samples/GameEngineDemo/frontend/src/games/pixel_frames.rs
/// The engine's configuration: the render resolution IS the frame's size; the fixed step at the tic rate.
pub fn configuration() -> EngineConfiguration {
    EngineConfiguration { render_resolution: RenderResolution::Fixed { width: FRAME_W, height: FRAME_H }, scaling_filter: RenderScalingFilter::NearestNeighbor, fixed_update_rate: TIC_RATE, wait_for_start_action: false, clear_color: Color::BLACK, ..EngineConfiguration::default() }
}
```

```rust
// From CodeBrix.WebPlatform.GameEngine/samples/GameEngineDemo/frontend/src/games/pixel_frames.rs
impl PixelGame {
    fn configure(&mut self) {
        let format = if self.rgba { PixelFrameFormat::Rgba8888 } else { PixelFrameFormat::Indexed8 };
        let _ = self.presenter.configure(FRAME_W, FRAME_H, format, FrameOrientation::Identity, PixelFrameScaleMode::Fit, RenderScalingFilter::NearestNeighbor);
        self.palette();
    }

    fn palette(&mut self) {
        let mut p = [Color::BLACK; 256];
        for (i, c) in p.iter_mut().enumerate() {
            let t = i as f32 / 255.0 * std::f32::consts::TAU;
            let (r, g, b) = if self.warm { (0.5 + 0.5 * t.sin(), 0.5 + 0.5 * (t + 2.0).sin() * 0.6, 0.3 + 0.3 * (t + 4.0).sin()) } else { (0.2 + 0.2 * t.sin(), 0.5 + 0.5 * (t + 1.0).sin(), 0.6 + 0.4 * (t + 3.0).sin()) };
            *c = Color::rgb((r * 255.0) as u8, (g * 255.0) as u8, (b * 255.0) as u8);
        }
        self.presenter.set_palette(p);
    }
```

```rust
// From CodeBrix.WebPlatform.GameEngine/samples/GameEngineDemo/frontend/src/games/pixel_frames.rs
impl Game for PixelGame {
    fn on_fixed_update(&mut self, engine: &mut Engine, _step: FixedUpdateStep) {
        if engine.input.keyboard.was_pressed_this_frame(KeyCode::KeyP) {
            self.warm = !self.warm;
            self.palette();
        }
        if engine.input.keyboard.was_pressed_this_frame(KeyCode::KeyF) {
            self.rgba = !self.rgba;
            self.configure();
        }
        // One frame per tic (the fixed step runs at the tic rate).
        self.tic += 1;
        let mut frame = Vec::with_capacity((FRAME_W * FRAME_H * if self.rgba { 4 } else { 1 }) as usize);
        for y in 0..FRAME_H {
            for x in 0..FRAME_W {
                let i = self.plasma(x, y).wrapping_add((self.tic * 2) as u8);
                if self.rgba {
                    let c = self.presenter.palette()[i as usize];
                    frame.extend_from_slice(&[c.r, c.g, c.b, 255]);
                } else {
                    frame.push(i);
                }
            }
        }
        if self.presenter.present_frame(&frame).is_ok() {
            self.frames_presented += 1;
        }
    }

    fn on_render(&mut self, engine: &mut Engine, _frame: &FrameTime) {
        if let Ok(true) = self.host.update(&mut self.presenter, &mut engine.managers.textures) {
            self.uploads = self.host.uploads();
        }
        if let Some(snapshot) = self.host.draw(engine.render_size()) {
            engine.submit(self.host.z_order, snapshot);
        }
        let l = &mut self.hud;
        l.clear();
        hud::line(l, &format!("{} {}  frames {}", if self.rgba { "RGBA" } else { "indexed" }, if self.warm { "warm" } else { "cool" }, self.frames_presented), 3.0, 5.0, 6.0, Color::WHITE);
        let snapshot = l.publish();
        engine.submit(self.host.z_order + 1, snapshot);
    }
```

**Watch for.** The latest frame wins: frames presented faster than the display are not queued.
`FixedRateGameLoop::new(tics)` is the alternative when the fixed step must stay at another rate
(AGENT-README, PIXEL FRAMES).
