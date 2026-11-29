//! The test frontend of the real-Materialize tests: it names codebrix-gameengine-cardsanddice and
//! uses its public API - the browser-free table, decks and dice, and the browser part (the artwork
//! store with its GPU layer, the table attached to an engine, the table sounds) - so that the
//! wasm32 check compiles the real use. It is checked, never run.

use std::rc::Rc;

use codebrix_gameengine_cardsanddice::browser::codebrix_webgpu_animation::svg::DrawingSvg;
use codebrix_gameengine_cardsanddice::browser::{load_table_sounds, AttachOptions, CardsAndDice, CardsArtwork, WebCardFont};
use codebrix_gameengine_cardsanddice::compose::{compose_text_svg, CardComposer, CardFace, CardTextAlign, CardTextBox, TextOverflow};
use codebrix_gameengine_cardsanddice::cards::{BuiltInDecks, PlayingCardsOptions};
use codebrix_gameengine_cardsanddice::layout::CardLayout;
use codebrix_gameengine_cardsanddice::table::DealOptions;
use codebrix_gameengine_cardsanddice::{AssetCatalog, CardsAndDiceTable, Die, RectangleF, Vector2};
use codebrix_gameengine_cardsanddice::codebrix_gameengine::draw::{DrawImageFit, DrawList};
use codebrix_gameengine_cardsanddice::codebrix_gameengine::browser::codebrix_audio::browser::{AudioEngine, EngineOptions};
use codebrix_gameengine_cardsanddice::codebrix_gameengine::{Engine, FrameTime, Game};

/// A game that holds an attached table.
struct Table {
    cards: CardsAndDice,
    list: DrawList,
}

impl Game for Table {
    fn on_frame(&mut self, engine: &mut Engine, _frame: &FrameTime) {
        self.cards.update(engine);
    }

    fn on_paused_frame(&mut self, engine: &mut Engine, _frame: &FrameTime) {
        self.cards.update(engine);
    }

    fn on_render(&mut self, engine: &mut Engine, _frame: &FrameTime) {
        self.list.clear();
        self.cards.draw(engine, &mut self.list);
        let _ = self.cards.draw_artwork(engine, &mut self.list, "backs/royal.svg", Vector2::new(50.0, 50.0), codebrix_gameengine_cardsanddice::SizeF::new(40.0, 60.0), 0.0, 1.0, DrawImageFit::Contain);
        let snapshot = self.list.publish();
        engine.submit(0, snapshot);
    }
}

fn table() -> Result<Table, String> {
    let catalog = Rc::new(AssetCatalog::from_entries(Vec::new()).map_err(|e| e.to_string())?);
    let artwork = CardsArtwork::new(Some(catalog));
    let _layer = artwork.gpu_layer();
    let _ = artwork.add_svg("backs/royal.svg", br#"<svg xmlns="http://www.w3.org/2000/svg" width="10" height="16"/>"#);
    let _: Option<std::sync::Arc<DrawingSvg>> = artwork.document("backs/royal.svg");
    let mut t = CardsAndDiceTable::new(Some(7));
    t.label_font = Some("ui".to_string());
    let deck = BuiltInDecks::playing_cards(&mut t.cards, PlayingCardsOptions::default()).map_err(|e| e.to_string())?;
    let hand = t.cards.create_pile("Hand").map_err(|e| e.to_string())?;
    let draw = t.cards.deck(deck).map(|d| d.draw_pile()).ok_or("no deck")?;
    t.add_area(draw, RectangleF::from_ltrb(40.0, 200.0, 220.0, 510.0), CardLayout::Stack).map_err(|e| e.to_string())?;
    let area = t.add_area(hand, RectangleF::from_ltrb(260.0, 200.0, 1030.0, 545.0), CardLayout::Fan).map_err(|e| e.to_string())?;
    t.add_die(Die::traditional(), Vector2::new(300.0, 600.0), None).map_err(|e| e.to_string())?;
    let _ = t.deal_round_robin(deck, &[area], 5, DealOptions::default());
    let mut cards = CardsAndDice::attach(t, artwork, AttachOptions::default());
    let keys = cards.table.artwork_keys_for_cards(&cards.table.cards.deck(deck).map(|d| d.cards().to_vec()).unwrap_or_default());
    let _ = cards.prepare(keys.iter().map(String::as_str));
    Ok(Table { cards, list: DrawList::new() })
}

/// A composed card in a font from bytes (none here: the call answers an error), and a text box on artwork of one's own.
fn composed(artwork: &CardsArtwork, ttf: Vec<u8>) -> Result<usize, String> {
    let font = WebCardFont::from_bytes(ttf).map_err(|e| e.to_string())?;
    let mut face = CardFace::new("FIRE", Some(6));
    face.description = "A wrapped description".to_string();
    face.description_align = CardTextAlign::Right;
    face.description_overflow = TextOverflow::Cut;
    let card = CardComposer::new(&font).compose(&face).map_err(|e| e.to_string())?;
    artwork.add_svg("my/fire-6", card.svg.as_bytes()).map_err(|e| e.to_string())?;
    let text = compose_text_svg(&font, "On my own art", &CardTextBox::new(10.0, 10.0, 100.0, 12.0)).map_err(|e| e.to_string())?;
    Ok(card.missing.len() + text.layout.lines.len() + usize::from(card.description_cut()))
}

fn main() {
    // The platform's shared crate (its timeline registry is the one the audio engine registers with).
    let _registered = codebrix_webplatform::timeline::clock_provider().is_some();
    let _ = table();
    let _ = composed(&CardsArtwork::new(None), Vec::new());
    if let Ok(audio) = AudioEngine::new(EngineOptions::default()) {
        let _future = async move { load_table_sounds(&audio, |key| async move { Err::<Vec<u8>, String>(key) }).await };
    }
}
