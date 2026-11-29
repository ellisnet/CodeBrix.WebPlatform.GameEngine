//! THE UNATTENDED WALKTHROUGH (the sample's self-test): every table played through its own buttons, by REAL input -
//! clicks, drags, right clicks and touches - one PASS or FAIL line per check, in the page and the console, timings
//! in the lines, and the page's title "DONE n passed, m failed" at the end.
//!
//! THE DRIVER. What only a user can do the page asks its driver for with a console line `ACTION <what> ...`
//! (`ACTION click X Y`, `ACTION drag X0 Y0 X1 Y1 STEPS`, `ACTION right-click X Y`, `ACTION touch-down ID X Y`,
//! `ACTION touch-move ID X Y`, `ACTION touch-up ID`, in page coordinates, CSS pixels), and the driver (a headless
//! Chrome over its debugging protocol) does it as real input. Then the check reads what the game and the table did.
//! Without a driver a person can do each action by hand while the page waits.
//!
//! Nothing here judges how the table LOOKS or SOUNDS: the checks read state, counts, texture pixels against
//! reference drawings, and times.

pub mod probe;

use std::future::Future;
use std::sync::Arc;

use codebrix_gameengine::logging::LogLevel;
use codebrix_gameengine::math::Vector2;
use codebrix_gameengine::Engine;
use codebrix_gameengine_cardsanddice::artwork::PixelSize;
use codebrix_gameengine_cardsanddice::browser::codebrix_webgpu_animation::svg::{DrawingSvg, DrawingSvgOptions};
use codebrix_gameengine_cardsanddice::table::DealSequenceId;
use codebrix_gameengine_cardsanddice::CardId;
use dioxus::prelude::*;

use crate::game::{self, FortuneTable};
use crate::{files, web, Page, BOX_ID};

/// What a check reports: Ok(details) for PASS, Err(details) for FAIL.
pub type Outcome = Result<String, String>;

fn verdict(condition: bool, detail: String) -> Outcome {
    if condition {
        Ok(detail)
    } else {
        Err(detail)
    }
}

/// Waits until `condition` holds (checked every 20 ms), at most `seconds`; true when it held.
async fn wait_for(seconds: f64, mut condition: impl FnMut() -> bool) -> bool {
    let until = web::now_ms() + seconds * 1000.0;
    while web::now_ms() < until {
        if condition() {
            return true;
        }
        web::sleep_ms(20.0).await;
    }
    condition()
}

async fn frames(n: u32) {
    for _ in 0..n {
        web::next_frame().await;
    }
}

fn action(what: &str) {
    web::console_log(&format!("ACTION {what}"));
}

/// The running report.
struct Report {
    lines: Signal<Vec<String>>,
    passed: usize,
    failed: usize,
}

impl Report {
    fn line(&mut self, text: String) {
        web::console_log(&text);
        self.lines.write().push(text);
    }

    async fn run<F: Future<Output = Outcome>>(&mut self, name: &str, check: F) {
        web::console_log(&format!("RUNNING {name}"));
        match check.await {
            Ok(detail) => {
                self.passed += 1;
                self.line(format!("PASS {name}: {detail}"));
            }
            Err(detail) => {
                self.failed += 1;
                self.line(format!("FAIL {name}: {detail}"));
            }
        }
    }
}

/// The walkthrough's handle on the page.
#[derive(Clone)]
struct Drive {
    page: Page,
}

impl Drive {
    fn game<R>(&self, f: impl FnOnce(&mut FortuneTable, &mut Engine) -> R) -> Option<R> {
        self.page.host.with_game::<FortuneTable, R>(f)
    }

    /// Waits for the host to be free and runs `f` (the host is busy only inside a frame).
    async fn with<R>(&self, f: impl FnOnce(&mut FortuneTable, &mut Engine) -> R) -> R {
        let mut f = Some(f);
        loop {
            if let Some(r) = self.page.host.with_game::<FortuneTable, R>(|g, e| (f.take().expect("once"))(g, e)) {
                return r;
            }
            web::next_frame().await;
        }
    }

    /// Where a playfield point is on the page.
    fn client(&self, p: Vector2) -> Result<(f64, f64), String> {
        probe::client_point(&self.page.host, BOX_ID, p.x, p.y).ok_or_else(|| "the canvas is not in the page".to_string())
    }

    async fn click_at(&self, p: Vector2) -> Result<(), String> {
        let (x, y) = self.client(p)?;
        action(&format!("click {x:.1} {y:.1}"));
        frames(3).await;
        Ok(())
    }

    /// Clicks one of the game's buttons (by its hit region) and waits until the game saw it.
    async fn press(&self, id: &str) -> Result<(), String> {
        let center = self.with(|g, _| g.hud().published().hit_region(id).map(|h| h.bounds.center())).await.ok_or_else(|| format!("no button \"{id}\" is shown"))?;
        let before = self.with(|g, _| g.clicks.len()).await;
        let (x, y) = self.client(center)?;
        action(&format!("click {x:.1} {y:.1}"));
        let seen = wait_for(5.0, || self.game(|g, _| g.clicks.len() > before).unwrap_or(false)).await;
        frames(2).await;
        verdict(seen, String::new()).map(|_| ()).map_err(|_| format!("the click on \"{id}\" did not reach the game"))
    }

    async fn wait_textures(&self, seconds: f64) -> bool {
        wait_for(seconds, || self.game(|g, _| g.textures_ready() && g.timing.textures_at.is_some()).unwrap_or(false)).await
    }

    /// Clicks the main button and measures the shuffle (from the click to the deal's start) and the deal (from its
    /// start until the table is still), in milliseconds.
    async fn shuffle_and_deal(&self) -> Result<(f64, f64), String> {
        let at = web::now_ms();
        self.press("act").await?;
        if !wait_for(15.0, || self.game(|g, _| g.stage == 1).unwrap_or(false)).await {
            return Err("the deal did not start".to_string());
        }
        let dealing = web::now_ms();
        if !wait_for(10.0, || self.game(|g, _| !g.cards.table.is_animating()).unwrap_or(false)).await {
            return Err("the deal did not settle".to_string());
        }
        Ok((dealing - at, web::now_ms() - dealing))
    }

    async fn wait_settled(&self, seconds: f64) -> bool {
        wait_for(seconds, || self.game(|g, _| !g.cards.table.is_animating()).unwrap_or(false)).await
    }

    /// How many of the table's deck keys have a texture, and how many keys there are.
    async fn textures(&self) -> (usize, usize) {
        self.with(|g, _| (g.deck_keys.iter().filter(|k| g.cards.texture_of(k).is_some()).count(), g.deck_keys.len())).await
    }

    async fn hand(&self) -> Vec<CardId> {
        self.with(|g, _| g.hand.and_then(|h| g.cards.table.cards.pile(h)).map(|p| p.cards().to_vec()).unwrap_or_default()).await
    }

    async fn card_at(&self, card: CardId) -> Option<Vector2> {
        self.with(|g, _| g.cards.table.card_visual(card).map(|v| g.cards.playfield_point(v.position))).await
    }

    async fn faces(&self, cards: &[CardId]) -> Vec<String> {
        let cards = cards.to_vec();
        self.with(move |g, _| cards.iter().filter_map(|c| g.cards.table.cards.card(*c)).map(|c| c.definition().face.clone()).collect()).await
    }

    /// The timings of the table's preparation, as text.
    async fn timings(&self) -> String {
        self.with(|g, _| {
            let t = g.timing;
            let since = |at: Option<f64>| at.map_or("-".to_string(), |a| format!("{:.0} ms", a - t.setup_at));
            format!("documents fetched and read {}, first artwork on the table {}, every texture drawn {} ({} frames)", since(t.documents_at), since(t.first_artwork_at), since(t.textures_at), t.frames_to_textures)
        })
        .await
    }

    async fn budget(&self) -> String {
        self.with(|g, _| {
            let c = g.cards.cache();
            format!("texture memory {:.1} MiB of a {:.0} MiB budget, {} textures cached", c.used_bytes() as f64 / 1048576.0, c.policy().budget_bytes as f64 / 1048576.0, c.len())
        })
        .await
    }
}

/// The mean absolute difference of two RGBA pictures, per channel (0 to 255).
fn difference(a: &[u8], b: &[u8]) -> f64 {
    if a.len() != b.len() || a.is_empty() {
        return 255.0;
    }
    a.iter().zip(b).map(|(x, y)| (*x as i32 - *y as i32).unsigned_abs() as u64).sum::<u64>() as f64 / a.len() as f64
}

/// The share of pixels with any coverage.
fn covered(rgba: &[u8]) -> f64 {
    let n = rgba.len() / 4;
    rgba.chunks_exact(4).filter(|p| p[3] > 0).count() as f64 / n.max(1) as f64
}

/// The document text with a viewBox of the given rectangle on its root element (the reference drawing: what a
/// browser shows of a document that states this box itself).
fn with_view_box(text: &str, x: f32, y: f32, w: f32, h: f32) -> Option<String> {
    let at = text.find("<svg")? + 4;
    Some(format!("{} viewBox=\"{x} {y} {w} {h}\"{}", &text[..at], &text[at..]))
}

async fn run(drive: Drive, mut report: Report) {
    report.line("START walkthrough".to_string());
    let started_at = web::now_ms();

    report
        .run("start: the Continue click starts the game, its sound and the first table", async {
            if !wait_for(30.0, || drive.game(|g, _| g.font_ready && g.has_catalog() && g.hud().published().hit_region(game::CONTINUE).is_some()).unwrap_or(false)).await {
                return Err("the opening screen (font, catalog, Continue button) never became ready".to_string());
            }
            let center = drive.with(|g, _| g.hud().published().hit_region(game::CONTINUE).map(|h| h.bounds.center())).await.ok_or("no Continue button")?;
            drive.click_at(center).await?;
            let started = wait_for(5.0, || drive.game(|g, _| g.started.is_some()).unwrap_or(false)).await;
            // The audio engine is ASKED to start inside the click; the browser resumes it a moment later
            // (asynchronously): wait for that outcome rather than read it once.
            let asked = drive.page.host.stats().audio_start_asked_in_event;
            let running = wait_for(3.0, || drive.page.host.stats().audio_started_in_event).await;
            let stats = drive.page.host.stats();
            verdict(started && asked && running, format!("started by {:?}; sound asked to start inside the click: {asked}, running since: {running}", stats.started_by))
        })
        .await;

    report
        .run("classic: every card of the deck becomes a texture (fetched, read and drawn after the click)", async {
            let ready = drive.wait_textures(90.0).await;
            let (drawn, keys) = drive.textures().await;
            let timings = drive.timings().await;
            verdict(ready && drawn == keys && keys == 53, format!("{drawn} of {keys} deck artworks (52 faces and the back) are textures; {timings}"))
        })
        .await;

    report
        .run("footer: a real click on SOUND OFF turns the table's sound on", async {
            let before = drive.with(|g, _| g.cards.table.sound_enabled).await;
            drive.press("sound").await?;
            let after = drive.with(|g, _| g.cards.table.sound_enabled).await;
            verdict(!before && after, format!("sound {before} -> {after}"))
        })
        .await;

    let mut one_x = (0.0, 0.0);
    report
        .run("classic: a real click on SHUFFLE & DEAL shuffles (3.06 s) and deals five cards face up", async {
            one_x = drive.shuffle_and_deal().await?;
            let hand = drive.hand().await;
            let up = drive.with(|g, _| hand_up(g)).await;
            let first_face = drive.with(|g, _| g.timing.first_face_at.map(|t| t - g.timing.setup_at)).await;
            verdict(hand.len() == 5 && up == 5 && (one_x.0 - 3063.0).abs() < 450.0, format!("hand {} cards, {up} face up; shuffle {:.0} ms, deal {:.0} ms; first face on the table {:.0} ms after the setup", hand.len(), one_x.0, one_x.1, first_face.unwrap_or(-1.0)))
        })
        .await;

    report
        .run("classic: the table's sounds reached the engine's sound facade", async {
            let s = drive.with(|g, _| g.cards.stats()).await;
            verdict(s.sounds_played >= 3 && s.sounds_refused == 0, format!("{} played, {} refused (the shuffle, the slide and the flips)", s.sounds_played, s.sounds_refused))
        })
        .await;

    report
        .run("classic: a real click on a card selects it (KEEP)", async {
            let hand = drive.hand().await;
            let card = *hand.first().ok_or("no hand")?;
            let at = drive.card_at(card).await.ok_or("no visual")?;
            drive.click_at(at).await?;
            let selected = wait_for(2.0, || drive.game(|g, _| g.cards.table.cards.card(card).is_some_and(|c| c.selected)).unwrap_or(false)).await;
            verdict(selected, format!("card at ({:.0}, {:.0}) selected: {selected}", at.x, at.y))
        })
        .await;

    report
        .run("classic: FLIP SELECTED turns the selected card over and back", async {
            let card = *drive.hand().await.first().ok_or("no hand")?;
            drive.press("flip").await?;
            let down = wait_for(3.0, || drive.game(|g, _| g.cards.table.cards.card(card).is_some_and(|c| !c.face_up) && !g.cards.table.is_animating()).unwrap_or(false)).await;
            drive.press("flip").await?;
            let up = wait_for(3.0, || drive.game(|g, _| g.cards.table.cards.card(card).is_some_and(|c| c.face_up) && !g.cards.table.is_animating()).unwrap_or(false)).await;
            verdict(down && up, format!("face down: {down}, face up again: {up}"))
        })
        .await;

    report
        .run("classic: a real drag puts a hand card on the discards", async {
            let hand = drive.hand().await;
            let card = *hand.get(2).ok_or("no third card")?;
            let from = drive.card_at(card).await.ok_or("no visual")?;
            let to = Vector2::new(1147.0, 370.0);
            let (x0, y0) = drive.client(from)?;
            let (x1, y1) = drive.client(to)?;
            let discards_before = drive.with(|g, _| discards(g)).await;
            action(&format!("drag {x0:.1} {y0:.1} {x1:.1} {y1:.1} 14"));
            let moved = wait_for(4.0, || drive.game(|g, _| discards(g) == discards_before + 1).unwrap_or(false)).await;
            drive.wait_settled(3.0).await;
            let hand_after = drive.hand().await.len();
            verdict(moved && hand_after == hand.len() - 1, format!("discards {discards_before} -> {}, hand {} -> {hand_after}", drive.with(|g, _| discards(g)).await, hand.len()))
        })
        .await;

    report
        .run("classic: a right click inspects a card, and its texture is drawn again larger", async {
            let card = *drive.hand().await.get(1).ok_or("no card")?;
            let face = drive.faces(&[card]).await.pop().ok_or("no face")?;
            let before = drive.with(|g, _| g.cards.texture_size(&face)).await.ok_or("the face has no texture")?;
            let at = drive.card_at(card).await.ok_or("no visual")?;
            let (x, y) = drive.client(at)?;
            action(&format!("right-click {x:.1} {y:.1}"));
            let shown = wait_for(3.0, || drive.game(|g, _| g.inspect.as_deref() == Some(face.as_str())).unwrap_or(false)).await;
            let larger = wait_for(5.0, || drive.game(|g, _| g.cards.texture_size(&face).is_some_and(|s| s.width > before.width)).unwrap_or(false)).await;
            let after = drive.with(|g, _| g.cards.texture_size(&face)).await.unwrap_or_default();
            drive.click_at(Vector2::new(640.0, 400.0)).await?;
            let closed = wait_for(2.0, || drive.game(|g, _| g.inspect.is_none()).unwrap_or(false)).await;
            let device = drive.with(|_, e| e.presentation().device_transform().scale).await;
            verdict(shown && larger && closed, format!("{face}: inspector shown {shown}, its 520 x 675 box is {:.0} x {:.0} device pixels; texture {}x{} -> {}x{}; closed by a click {closed}", 520.0 * device, 675.0 * device, before.width, before.height, after.width, after.height))
        })
        .await;

    report
        .run("classic: REPLACE discards the unkept cards, deals as many new ones, keeps the kept card, and scores the hand", async {
            let before = drive.hand().await;
            let kept: Vec<CardId> = drive.with(|g, _| before.iter().copied().filter(|c| g.cards.table.cards.card(*c).is_some_and(|c| c.selected)).collect()).await;
            let discards_before = drive.with(|g, _| discards(g)).await;
            drive.press("act").await?;
            let done = wait_for(8.0, || drive.game(|g, _| g.stage == 2 && !g.cards.table.is_animating()).unwrap_or(false)).await;
            let after = drive.hand().await;
            let unkept = before.len() - kept.len();
            let new_cards = after.iter().filter(|c| !before.contains(c)).count();
            let discards_after = drive.with(|g, _| discards(g)).await;
            let (score, sum, message) = drive.with(|g, _| (g.score, after.iter().filter_map(|c| g.cards.table.cards.card(*c)).map(|c| c.definition().value).sum::<i32>(), g.message.clone())).await;
            let kept_stay = kept.iter().all(|c| after.contains(c));
            verdict(
                done && !kept.is_empty() && unkept > 0 && kept_stay && after.len() == before.len() && new_cards == unkept && discards_after == discards_before + unkept && score == sum && message.contains("points"),
                format!("kept {} of {}, {unkept} replaced by {new_cards} new; discards {discards_before} -> {discards_after}; score {score} (the hand sums to {sum}); \"{message}\"", kept.len(), before.len()),
            )
        })
        .await;

    report
        .run("seeded replay: the same table set up twice deals the same cards in the same order", async {
            let mut runs = Vec::new();
            for _ in 0..2 {
                drive.press("reset").await?;
                drive.shuffle_and_deal().await?;
                let hand = drive.hand().await;
                let faces = drive.faces(&hand).await;
                let rest = drive.with(|g, _| draw_faces(g)).await;
                runs.push((faces, rest));
            }
            // The deck really was shuffled (not in the order the deck is made in: spades A, 2, 3 ...).
            let made: Vec<String> = drive.with(|g, _| g.deck.and_then(|d| g.cards.table.cards.deck(d)).map(|d| d.definitions().iter().map(|x| x.face.clone()).collect()).unwrap_or_default()).await;
            let shuffled = runs[0].1.len() == 47 && runs[0].1.as_slice() != &made[5..];
            verdict(runs[0] == runs[1] && runs[0].0.len() == 5 && shuffled, format!("hand {:?} both times; the 47 left in the deck in the same order: {}; shuffled (not the made order): {shuffled}", runs[0].0, runs[0].1 == runs[1].1))
        })
        .await;

    report
        .run("speed setting: at 2x the deal takes about half as long, the shuffle stays with its sound (3.06 s)", async {
            drive.press("speed").await?;
            let speed = drive.with(|g, _| g.cards.table.animation_speed()).await;
            drive.press("reset").await?;
            let two_x = drive.shuffle_and_deal().await?;
            drive.press("speed").await?;
            drive.press("speed").await?;
            let back = drive.with(|g, _| g.cards.table.animation_speed()).await;
            verdict(speed == 2.0 && two_x.1 < one_x.1 * 0.75 && (two_x.0 - 3063.0).abs() < 450.0 && back == 1.0, format!("speed {speed}x: shuffle {:.0} ms, deal {:.0} ms (at 1x: {:.0} ms, {:.0} ms); back to {back}x", two_x.0, two_x.1, one_x.0, one_x.1))
        })
        .await;

    report
        .run("reduced motion: the deal does not wait for the shuffle animation", async {
            drive.press("motion").await?;
            let reduced = drive.with(|g, _| g.cards.table.reduced_motion).await;
            drive.press("reset").await?;
            let at = web::now_ms();
            drive.press("act").await?;
            let dealt = wait_for(15.0, || drive.game(|g, _| g.stage == 1 && !g.cards.table.is_animating()).unwrap_or(false)).await;
            let took = web::now_ms() - at;
            drive.press("motion").await?;
            verdict(dealt && reduced && took < 1500.0, format!("reduced motion {reduced}: {took:.0} ms from the click to the settled deal"))
        })
        .await;

    report
        .run("minimal: a second deck is fetched and drawn when its table is chosen", async {
            let before = drive.with(|g, _| g.cards.artwork.contains("playing/simple/AS.svg")).await;
            drive.press(&format!("mode:{}", game::MINIMAL)).await?;
            let ready = drive.wait_textures(90.0).await;
            let (drawn, keys) = drive.textures().await;
            let timings = drive.timings().await;
            verdict(!before && ready && drawn == keys && keys == 53, format!("loaded before the click: {before}; {drawn} of {keys} artworks are textures; {timings}"))
        })
        .await;

    report
        .run("tarot: the 78 cards are fetched lazily, only now, and every one becomes a texture", async {
            let before = drive.with(|g, _| g.cards.artwork.catalog().map(|c| c.tarot_keys().iter().filter(|k| g.cards.artwork.contains(k)).count()).unwrap_or(0)).await;
            let bytes_before = drive.with(|g, _| g.cards.artwork.stats().svg_bytes).await;
            drive.press(&format!("mode:{}", game::TAROT)).await?;
            let ready = drive.wait_textures(240.0).await;
            let (drawn, keys) = drive.textures().await;
            let timings = drive.timings().await;
            let bytes = drive.with(|g, _| g.cards.artwork.stats().svg_bytes).await - bytes_before;
            let budget = drive.budget().await;
            verdict(before == 0 && ready && drawn == keys && keys == 79, format!("tarot documents read before the click: {before}; {drawn} of {keys} artworks (78 faces and the back) are textures; {:.1} MB of SVG read; {timings}; {budget}", bytes as f64 / 1e6))
        })
        .await;

    report
        .run("tarot: a spread of three is dealt face up", async {
            drive.press("act").await?;
            let dealt = wait_for(15.0, || drive.game(|g, _| g.stage == 1 && !g.cards.table.is_animating()).unwrap_or(false)).await;
            let hand = drive.hand().await;
            let up = drive.with(|g, _| hand_up(g)).await;
            let faces = drive.faces(&hand).await;
            verdict(dealt && hand.len() == 3 && up == 3, format!("{faces:?}"))
        })
        .await;

    report
        .run("elements: the 24 composed cards are in the artwork store and become textures", async {
            let composed = drive.with(|g, _| g.elements.iter().map(|c| c.key.clone()).collect::<Vec<_>>()).await;
            let stored = drive.with(|g, _| g.elements.iter().filter(|c| g.cards.artwork.contains(&c.key)).count()).await;
            drive.press(&format!("mode:{}", game::ELEMENTS)).await?;
            let ready = drive.wait_textures(60.0).await;
            let (drawn, keys) = drive.textures().await;
            let faces = drive.with(|g, _| g.deck_keys.iter().filter(|k| k.starts_with("custom/") && g.cards.texture_of(k).is_some()).count()).await;
            verdict(composed.len() == 24 && stored == 24 && ready && drawn == keys && faces == 24, format!("{} composed, {stored} in the store; {drawn} of {keys} artworks are textures ({faces} composed faces and the backs)", composed.len()))
        })
        .await;

    report
        .run("elements: the SVG reader reports nothing for a composed card", async {
            let reports = drive.with(|g, _| g.elements.iter().map(|c| (c.key.clone(), g.cards.artwork.document(&c.key).map(|d| d.report()))).collect::<Vec<_>>()).await;
            let read = reports.iter().filter(|(_, r)| r.is_some()).count();
            let problems: Vec<String> = reports.iter().filter_map(|(k, r)| r.as_ref().filter(|r| !r.is_empty()).map(|r| format!("{k}: {r:?}"))).collect();
            verdict(read == 24 && problems.is_empty(), format!("{read} documents read; reports: {problems:?}"))
        })
        .await;

    report
        .run("elements: a composed card's texture is its opaque background where nothing else is drawn", async {
            let found = drive.with(|g, _| g.cards.texture_of("custom/fire-1").map(|t| (t.gpu_texture().clone(), t.size))).await;
            let (texture, size) = found.ok_or("custom/fire-1 is not a texture")?;
            let pixels = drive.page.artwork.read_pixels(&texture).await.map_err(|e| e.to_string())?;
            // Left of the symbol, inside the inner frame: card units (30, 220) of 250 x 400.
            let (x, y) = ((size.width as f32 * 30.0 / 250.0) as usize, (size.height as f32 * 220.0 / 400.0) as usize);
            let at = (y * size.width as usize + x) * 4;
            let p = pixels.get(at..at + 4).ok_or("outside the texture")?.to_vec();
            let near = |a: u8, b: u8| (a as i32 - b as i32).abs() <= 3;
            // And any opaque document: a plain square of the same colour, drawn by the store.
            let artwork = drive.page.artwork.clone();
            let square = Arc::new(DrawingSvg::from_svg(r##"<svg xmlns="http://www.w3.org/2000/svg" width="10" height="10" viewBox="0 0 10 10"><rect width="10" height="10" fill="#182638"/></svg>"##, &DrawingSvgOptions::default())?);
            let square_texture = artwork.draw_document(&square, None, PixelSize::new(64, 64)).map_err(|e| e.to_string())?;
            let square_pixels = artwork.read_pixels(&square_texture).await.map_err(|e| e.to_string())?;
            let c = (32 * 64 + 32) * 4;
            let s = square_pixels.get(c..c + 4).ok_or("outside the square")?.to_vec();
            let opaque = |q: &[u8]| near(q[0], 0x18) && near(q[1], 0x26) && near(q[2], 0x38) && q[3] == 255;
            verdict(opaque(&p) && opaque(&s), format!("{}x{} texture; pixel ({x}, {y}) = {p:?}; a plain square of #182638 drawn by the store: {s:?} (want [24, 38, 56, 255], opaque)", size.width, size.height))
        })
        .await;

    report
        .run("elements: the composed SVGs hold no <text element, every letter is an outline", async {
            let (with_text, missing, largest) = drive.with(|g, _| (g.elements.iter().filter(|c| c.has_text_element).count(), g.elements.iter().flat_map(|c| c.missing.clone()).collect::<Vec<_>>(), g.elements.iter().map(|c| c.bytes).max().unwrap_or(0))).await;
            verdict(with_text == 0 && missing.is_empty(), format!("{with_text} with <text; characters the font lacks: {missing:?}; the largest document {largest} bytes"))
        })
        .await;

    report
        .run("elements: a long description wraps to more than one line, inside its box, in each alignment", async {
            let cards = drive.with(|g, _| g.elements.clone()).await;
            let ok = cards.iter().all(|c| c.description_lines > 1 && c.description_inside && c.lines_aligned && !c.description_cut);
            let per_align: Vec<String> = cards.iter().step_by(6).map(|c| format!("{} {:?}: {} lines at {:.2} px", c.key, c.align, c.description_lines, c.description_size)).collect();
            verdict(ok && cards.len() == 24, per_align.join("; "))
        })
        .await;

    report
        .run("elements: three cards and a bonus card are dealt, and the score counts both", async {
            drive.press("act").await?;
            let dealt = wait_for(15.0, || drive.game(|g, _| g.stage == 1 && !g.cards.table.is_animating()).unwrap_or(false)).await;
            let hand = drive.hand().await;
            let faces = drive.faces(&hand).await;
            let (bonus, score, sum) = drive
                .with(|g, _| {
                    let t = &g.cards.table;
                    let values = |p: Option<codebrix_gameengine_cardsanddice::PileId>| p.and_then(|p| t.cards.pile(p)).map(|p| p.cards().iter().filter_map(|c| t.cards.card(*c)).map(|c| c.definition().value).collect::<Vec<_>>()).unwrap_or_default();
                    let bonus = values(g.bonus);
                    (bonus.clone(), g.score, values(g.hand).iter().sum::<i32>() + bonus.iter().sum::<i32>())
                })
                .await;
            verdict(dealt && hand.len() == 3 && faces.iter().all(|f| f.starts_with("custom/")) && bonus.len() == 1 && score == sum, format!("hand {faces:?}, bonus values {bonus:?}, score {score}"))
        })
        .await;

    let mut first_roll = Vec::new();
    report
        .run("dice: a roll, a real click holds a die, and the reroll leaves it as it was", async {
            drive.press(&format!("mode:{}", game::DICE)).await?;
            if !drive.wait_textures(60.0).await {
                return Err("the dice artwork was not drawn".to_string());
            }
            let (drawn, keys) = drive.textures().await;
            if drawn != keys || keys == 0 {
                return Err(format!("{drawn} of {keys} dice artworks are textures"));
            }
            drive.press("act").await?;
            if !drive.wait_settled(6.0).await {
                return Err("the roll did not settle".to_string());
            }
            first_roll = drive.with(|g, _| dice(g)).await;
            let center = drive.with(|g, _| g.cards.table.dice().first().map(|d| g.cards.playfield_point(d.center))).await.ok_or("no die")?;
            drive.click_at(center).await?;
            let held = wait_for(2.0, || drive.game(|g, _| g.cards.table.dice().first().is_some_and(|d| d.die.held)).unwrap_or(false)).await;
            drive.press("act").await?;
            drive.wait_settled(6.0).await;
            let second = drive.with(|g, _| dice(g)).await;
            let stage = drive.with(|g, _| g.stage).await;
            verdict(first_roll.iter().all(|v| v.is_some()) && held && second.first() == first_roll.first() && stage == 2, format!("{drawn} of {keys} dice artworks are textures; first roll {first_roll:?}, die 1 held {held}, reroll {second:?}"))
        })
        .await;

    report
        .run("seeded replay: the same dice table set up twice rolls the same faces", async {
            let mut rolls = Vec::new();
            for _ in 0..2 {
                drive.press("reset").await?;
                drive.press("act").await?;
                drive.wait_settled(6.0).await;
                rolls.push(drive.with(|g, _| dice(g)).await);
            }
            verdict(rolls[0] == rolls[1] && rolls[0] == first_roll, format!("{:?} both times (the first roll of the table was {first_roll:?})", rolls[0]))
        })
        .await;

    report
        .run("dealer: DEAL 3 EACH deals around three players, one card at a time", async {
            drive.press(&format!("mode:{}", game::DEALER)).await?;
            if !drive.wait_textures(60.0).await {
                return Err("the deck was not drawn".to_string());
            }
            let (drawn, keys) = drive.textures().await;
            if drawn != keys || keys != 53 {
                return Err(format!("{drawn} of {keys} deck artworks are textures"));
            }
            drive.press("deal-players").await?;
            let done = wait_for(20.0, || drive.game(|g, _| g.dealer_sequence.and_then(|s| g.cards.table.deal_sequence(s)).is_some_and(|s| s.is_complete()) && !g.cards.table.is_animating()).unwrap_or(false)).await;
            let counts = drive.with(|g, _| players(g)).await;
            // Round robin: card k of each of the three deals went to player k; the middle round face down.
            let (round_robin, hidden) = drive
                .with(|g, _| {
                    let t = &g.cards.table;
                    let Some(last) = g.dealer_sequence else { return (false, vec![]) };
                    let deals: Vec<Vec<CardId>> = (0..3).filter_map(|i| t.deal_sequence(DealSequenceId(last.0 - 2 + i)).map(|s| s.cards().to_vec())).collect();
                    let piles: Vec<Vec<CardId>> = g.players.iter().filter_map(|a| t.area(*a)).filter_map(|a| t.cards.pile(a.pile())).map(|p| p.cards().to_vec()).collect();
                    let ok = deals.len() == 3 && piles.len() == 3 && (0..3).all(|p| deals.iter().all(|d| d.get(p).is_some_and(|c| piles[p].contains(c))));
                    let hidden = piles.iter().map(|p| p.iter().filter(|c| t.cards.card(**c).is_some_and(|c| !c.face_up)).count()).collect();
                    (ok, hidden)
                })
                .await;
            verdict(done && counts == vec![3, 3, 3] && round_robin && hidden == vec![1, 1, 1], format!("{drawn} of {keys} deck artworks are textures; players hold {counts:?}; dealt round robin: {round_robin}; face down per player {hidden:?}"))
        })
        .await;

    report
        .run("dealer: DEAL TO A POINT tosses the top card onto the free board", async {
            drive.press("deal-point").await?;
            let done = wait_for(8.0, || drive.game(|g, _| board(g) == 1 && !g.cards.table.is_animating()).unwrap_or(false)).await;
            let pose = drive.with(|g, _| g.board.and_then(|a| g.cards.table.area(a)).and_then(|a| g.cards.table.cards.pile(a.pile())).and_then(|p| p.peek()).and_then(|c| g.cards.table.card_target_pose(c))).await;
            let exact = pose.is_some_and(|p| p.center.distance(Vector2::new(game::WIDTH / 2.0 + 180.0, 270.0)) < 0.5 && (p.rotation - 18.0).abs() < 0.01);
            verdict(done && exact, format!("{} card on the board, at {pose:?} (asked: ({:.0}, 270), 18 degrees)", drive.with(|g, _| board(g)).await, game::WIDTH / 2.0 + 180.0))
        })
        .await;

    report
        .run("dealer: a real click on a hidden card flips it face up", async {
            let hidden = drive.with(|g, _| hidden_player_card(g)).await.ok_or("no hidden card")?;
            let at = drive.card_at(hidden).await.ok_or("no visual")?;
            drive.click_at(at).await?;
            let up = wait_for(3.0, || drive.game(|g, _| g.cards.table.cards.card(hidden).is_some_and(|c| c.face_up)).unwrap_or(false)).await;
            verdict(up, format!("card at ({:.0}, {:.0}) face up: {up}", at.x, at.y))
        })
        .await;

    report
        .run("dealer: a real drag places a card freely on the board where it was let go", async {
            drive.wait_settled(3.0).await;
            let card = drive.with(|g, _| first_card_of(g, 0)).await.ok_or("player 1 has no card")?;
            let from = drive.card_at(card).await.ok_or("no visual")?;
            let to = Vector2::new(1000.0, 600.0);
            let (x0, y0) = drive.client(from)?;
            let (x1, y1) = drive.client(to)?;
            action(&format!("drag {x0:.1} {y0:.1} {x1:.1} {y1:.1} 16"));
            let placed = wait_for(4.0, || drive.game(|g, _| board(g) == 2).unwrap_or(false)).await;
            drive.wait_settled(3.0).await;
            let rest = drive.with(|g, _| g.cards.table.card_target_pose(card).map(|p| g.cards.playfield_point(p.center))).await.unwrap_or_default();
            let near = rest.distance(to) < 40.0;
            verdict(placed && near, format!("board holds {}; the card rests at ({:.0}, {:.0}), let go at ({:.0}, {:.0})", drive.with(|g, _| board(g)).await, rest.x, rest.y, to.x, to.y))
        })
        .await;

    report
        .run("touch: a long press on a card inspects it, a tap closes the inspector", async {
            let card = drive.with(|g, _| first_card_of(g, 1)).await.ok_or("player 2 has no card")?;
            let at = drive.card_at(card).await.ok_or("no visual")?;
            let (x, y) = drive.client(at)?;
            let presses = drive.with(|g, _| g.cards.stats().long_presses).await;
            action(&format!("touch-down 7 {x:.1} {y:.1}"));
            web::sleep_ms(900.0).await;
            action("touch-up 7");
            let shown = wait_for(3.0, || drive.game(|g, _| g.inspect.is_some()).unwrap_or(false)).await;
            let after = drive.with(|g, _| g.cards.stats().long_presses).await;
            let (cx, cy) = drive.client(Vector2::new(640.0, 400.0))?;
            action(&format!("tap {cx:.1} {cy:.1}"));
            let closed = wait_for(3.0, || drive.game(|g, _| g.inspect.is_none()).unwrap_or(false)).await;
            verdict(shown && after == presses + 1 && closed, format!("long presses {presses} -> {after}, inspector shown {shown}, closed by a tap {closed}"))
        })
        .await;

    report
        .run("pause: an engine pause cancels a touch drag in progress", async {
            let card = drive.with(|g, _| first_card_of(g, 1)).await.ok_or("player 2 has no card")?;
            let at = drive.card_at(card).await.ok_or("no visual")?;
            let (x, y) = drive.client(at)?;
            action(&format!("touch-down 8 {x:.1} {y:.1}"));
            frames(4).await;
            action(&format!("touch-move 8 {:.1} {:.1}", x + 40.0, y + 30.0));
            frames(2).await;
            action(&format!("touch-move 8 {:.1} {:.1}", x + 80.0, y + 60.0));
            let dragging = wait_for(2.0, || drive.game(|g, _| g.cards.table.is_dragging()).unwrap_or(false)).await;
            let cancelled_before = drive.with(|g, _| g.cards.stats().drags_cancelled_by_pause).await;
            drive.with(|_, e| e.pause()).await;
            let cancelled = wait_for(2.0, || drive.game(|g, _| g.cards.table.dragged_card().is_none()).unwrap_or(false)).await;
            let count = drive.with(|g, _| g.cards.stats().drags_cancelled_by_pause).await;
            drive.with(|_, e| e.resume()).await;
            action("touch-up 8");
            frames(3).await;
            verdict(dragging && cancelled && count == cancelled_before + 1, format!("dragging {dragging}; after the pause the drag is gone {cancelled}; cancelled by pauses {cancelled_before} -> {count}"))
        })
        .await;

    report
        .run("touch: a finger lifted DURING a pause does not block touch afterwards", async {
            let card = drive.with(|g, _| first_card_of(g, 2)).await.ok_or("player 3 has no card")?;
            let at = drive.card_at(card).await.ok_or("no visual")?;
            let (x, y) = drive.client(at)?;
            action(&format!("touch-down 9 {x:.1} {y:.1}"));
            frames(4).await;
            action(&format!("touch-move 9 {:.1} {:.1}", x + 30.0, y + 20.0));
            let dragging = wait_for(2.0, || drive.game(|g, _| g.cards.table.is_dragging()).unwrap_or(false)).await;
            drive.with(|_, e| e.pause()).await;
            frames(3).await;
            action("touch-up 9");
            frames(4).await;
            drive.with(|_, e| e.resume()).await;
            frames(3).await;
            let let_go = drive.with(|g, _| g.cards.pointer_feed().held().is_none()).await;
            // A new finger on a card drags it again.
            let other = drive.with(|g, _| first_card_of(g, 0)).await.ok_or("player 1 has no card")?;
            let at = drive.card_at(other).await.ok_or("no visual")?;
            let (x, y) = drive.client(at)?;
            action(&format!("touch-down 10 {x:.1} {y:.1}"));
            frames(4).await;
            action(&format!("touch-move 10 {:.1} {:.1}", x + 30.0, y + 25.0));
            let again = wait_for(2.0, || drive.game(|g, _| g.cards.table.is_dragging() && g.cards.table.dragged_card() == Some(other)).unwrap_or(false)).await;
            action(&format!("touch-move 10 {x:.1} {y:.1}"));
            frames(2).await;
            action("touch-up 10");
            frames(3).await;
            let let_go_after = drive.with(|g, _| g.cards.stats().contacts_let_go).await;
            verdict(dragging && let_go && again, format!("dragging before the pause {dragging}; the contact lifted while paused let go {let_go}; a new touch drags again {again}; contacts let go so far {let_go_after}"))
        })
        .await;

    report
        .run("gallery: a size-less symbol is drawn WHOLE through its natural source (texture pixels against reference drawings)", async {
            let key = "symbols/info/ages.svg";
            drive.press(&format!("mode:{}", game::GALLERY)).await?;
            let index = drive.with(|g, _| g.svg_keys().iter().position(|k| k == key)).await.ok_or("the symbol is not in the catalog")?;
            for _ in 0..index / game::GALLERY_PAGE {
                drive.press("act").await?;
            }
            let shown = wait_for(30.0, || drive.game(|g, _| g.cards.texture_of(key).is_some()).unwrap_or(false)).await;
            if !shown {
                return Err(format!("{key} never became a texture (page {})", drive.with(|g, _| g.gallery_page).await));
            }
            let (found, fit) = drive.with(|g, _| (g.cards.texture_of(key).map(|t| (t.gpu_texture().clone(), t.size)), g.cards.artwork.fit_of(key))).await;
            let (texture, size) = found.ok_or("no texture")?;
            let source = fit.and_then(|f| f.source).ok_or("the symbol has no natural source (it would be drawn by its document box)")?;
            let artwork = drive.page.artwork.clone();
            let table_pixels = artwork.read_pixels(&texture).await.map_err(|e| e.to_string())?;
            let text = String::from_utf8(files::bytes(key.to_string()).await?).map_err(|_| "not text")?;
            let reference_text = with_view_box(&text, source.x, source.y, source.width, source.height).ok_or("no <svg> element")?;
            let reference = Arc::new(DrawingSvg::from_svg(&reference_text, &DrawingSvgOptions::default())?);
            let plain = artwork.document(key).ok_or("not loaded")?;
            let size = PixelSize::new(size.width, size.height);
            let reference_texture = artwork.draw_document(&reference, None, size).map_err(|e| e.to_string())?;
            let plain_texture = artwork.draw_document(&plain, None, size).map_err(|e| e.to_string())?;
            let reference_pixels = artwork.read_pixels(&reference_texture).await.map_err(|e| e.to_string())?;
            let plain_pixels = artwork.read_pixels(&plain_texture).await.map_err(|e| e.to_string())?;
            let whole = difference(&table_pixels, &reference_pixels);
            let quarter = difference(&table_pixels, &plain_pixels);
            let coverage = covered(&table_pixels);
            let draws = artwork.stats().natural_source_draws;
            verdict(whole < 2.0 && quarter > 8.0 && coverage > 0.05, format!("{key} ({}x{} texture, source {:.0},{:.0} {:.0}x{:.0}): mean difference from the drawing with that viewBox {whole:.2}, from the document-box drawing (the cut-off quarter) {quarter:.2}; {:.0} % of its pixels covered; {draws} natural-source textures drawn so far", size.width, size.height, source.x, source.y, source.width, source.height, coverage * 100.0))
        })
        .await;

    report
        .run("gallery: a real click on an artwork opens it in the inspector", async {
            let first = drive.with(|g, _| g.gallery_keys().first().cloned()).await.ok_or("an empty page")?;
            drive.press(&format!("asset:{first}")).await?;
            let shown = drive.with(|g, _| g.inspect.clone()).await;
            drive.click_at(Vector2::new(640.0, 400.0)).await?;
            let closed = wait_for(2.0, || drive.game(|g, _| g.inspect.is_none()).unwrap_or(false)).await;
            verdict(shown.as_deref() == Some(first.as_str()) && closed, format!("inspected {shown:?}, closed {closed}"))
        })
        .await;

    report
        .run("the texture policy changes at run time: a lower budget evicts down to it at once", async {
            let (used, evicted_before, budget_before) = drive.with(|g, _| (g.cards.cache().used_bytes(), g.cards.stats().textures_evicted, g.cards.options.policy.budget_bytes)).await;
            let lower = (used / 2).max(48 * 1024 * 1024);
            drive.with(move |g, _| g.cards.options.policy.budget_bytes = lower).await;
            let kept = wait_for(3.0, || drive.game(|g, _| g.cards.cache().policy().budget_bytes == lower && !g.cards.cache().over_budget()).unwrap_or(false)).await;
            frames(3).await;
            let (after, evicted) = drive.with(|g, _| (g.cards.cache().used_bytes(), g.cards.stats().textures_evicted)).await;
            drive.with(move |g, e| g.cards.set_policy(e, codebrix_gameengine_cardsanddice::artwork::TexturePolicy { budget_bytes: budget_before, ..g.cards.options.policy })).await;
            let back = drive.with(|g, _| g.cards.cache().policy().budget_bytes).await;
            verdict(
                used > lower && kept && after <= lower && evicted > evicted_before && back == budget_before,
                format!("{:.1} MiB in use, budget lowered to {:.1} MiB: {:.1} MiB after, {} textures evicted; budget back to {:.0} MiB", used as f64 / 1048576.0, lower as f64 / 1048576.0, after as f64 / 1048576.0, evicted - evicted_before, back as f64 / 1048576.0),
            )
        })
        .await;

    report
        .run("the texture cache and its budget", async {
            let budget = drive.budget().await;
            let (stats, over, evicted) = drive.with(|g, _| (g.cards.artwork.stats(), g.cards.cache().over_budget(), g.cards.stats().textures_evicted)).await;
            verdict(!over && stats.failures == 0 && stats.textures_released >= evicted as usize, format!("{budget}; {} documents read ({:.1} MB of SVG), {} textures drawn, {} let go ({evicted} evicted over the budget), {:.1} MiB drawn in all, {} failures", stats.documents, stats.svg_bytes as f64 / 1e6, stats.textures_drawn, stats.textures_released, stats.texture_bytes_drawn as f64 / 1048576.0, stats.failures))
        })
        .await;

    report
        .run("the engine's log has no warning and no error", async {
            let bad: Vec<String> = crate::log_lines().into_iter().filter(|(l, _)| matches!(l, LogLevel::Warning | LogLevel::Error)).map(|(_, m)| m).collect();
            verdict(bad.is_empty(), if bad.is_empty() { "nothing warned".to_string() } else { bad.join(" | ") })
        })
        .await;

    report.line(format!("TIME walkthrough {:.1} s", (web::now_ms() - started_at) / 1000.0));
    let summary = format!("DONE {} passed, {} failed", report.passed, report.failed);
    web::set_title(&summary);
    report.line(summary);
}

fn hand_up(g: &FortuneTable) -> usize {
    let t = &g.cards.table;
    g.hand.and_then(|h| t.cards.pile(h)).map(|p| p.cards().iter().filter(|c| t.cards.card(**c).is_some_and(|c| c.face_up)).count()).unwrap_or(0)
}

fn discards(g: &FortuneTable) -> usize {
    let t = &g.cards.table;
    g.deck.and_then(|d| t.cards.deck(d)).and_then(|d| t.cards.pile(d.discard_pile())).map_or(0, |p| p.count())
}

fn draw_faces(g: &FortuneTable) -> Vec<String> {
    let t = &g.cards.table;
    g.deck.and_then(|d| t.cards.deck(d)).and_then(|d| t.cards.pile(d.draw_pile())).map(|p| p.cards().iter().filter_map(|c| t.cards.card(*c)).map(|c| c.definition().face.clone()).collect()).unwrap_or_default()
}

fn dice(g: &FortuneTable) -> Vec<Option<i32>> {
    g.cards.table.dice().iter().map(|d| d.die.result().map(|f| f.value)).collect()
}

fn players(g: &FortuneTable) -> Vec<usize> {
    let t = &g.cards.table;
    g.players.iter().map(|a| t.area(*a).and_then(|a| t.cards.pile(a.pile())).map_or(0, |p| p.count())).collect()
}

fn board(g: &FortuneTable) -> usize {
    let t = &g.cards.table;
    g.board.and_then(|a| t.area(a)).and_then(|a| t.cards.pile(a.pile())).map_or(0, |p| p.count())
}

fn hidden_player_card(g: &FortuneTable) -> Option<CardId> {
    let t = &g.cards.table;
    g.players.iter().filter_map(|a| t.area(*a)).filter_map(|a| t.cards.pile(a.pile())).flat_map(|p| p.cards().iter().copied()).find(|c| t.cards.card(*c).is_some_and(|c| !c.face_up))
}

fn first_card_of(g: &FortuneTable, player: usize) -> Option<CardId> {
    let t = &g.cards.table;
    let area = t.area(*g.players.get(player)?)?;
    t.cards.pile(area.pile())?.cards().iter().copied().find(|c| t.cards.card(*c).is_some_and(|c| c.face_up))
}

/// The walkthrough's lines (it starts by itself: the page has `?selftest`).
#[component]
pub fn Walkthrough() -> Element {
    let page = use_context::<Page>();
    let lines = use_signal(Vec::<String>::new);
    use_hook(move || {
        let drive = Drive { page: page.clone() };
        spawn(async move {
            run(drive, Report { lines, passed: 0, failed: 0 }).await;
        });
    });
    rsx! {
        div { id: "walkthrough-lines", class: "mt-4 space-y-0.5 font-mono text-xs text-slate-700",
            for line in lines() {
                p { class: if line.starts_with("FAIL") { "text-red-700" } else { "" }, "{line}" }
            }
        }
    }
}
