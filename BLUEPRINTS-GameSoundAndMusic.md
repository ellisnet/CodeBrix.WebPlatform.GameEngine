# CodeBrix.WebPlatform.GameEngine Blueprints: Game sound and music

These recipes cover sound effects and music in a game built on
CodeBrix.WebPlatform.GameEngine. A browser lets a page start sound only inside
the handler of a user action, so the first recipes show one audio engine made
at start-up without starting, handed to every game host and started by the
first game's start action - or by a click on an HTML title pane - and music
asked for at the start action that begins the moment the player clicks.

Sound effects are loaded into the audio engine once, under a key, and
registered with the engine's sound facade under the same key; the facade then
plays them with a volume, a pan and a priority inside a bounded voice pool,
with per-effect copy limits and buses the player's mixer sets, mutes and
fades. In a complete game one table maps every game event to a cue, with a
test that no event kind was forgotten, and a setting can silence the table's
sounds and the game's together.

Music is streamed: a track of many megabytes is registered as a stream the
audio engine reads in bounded ranges as it plays, through two closures over
the generated file-source client, and never downloaded up front. The music
director plays, cross-fades and quantises tracks to a beat grid, ducks under a
stinger or a pause menu, plays layered stems and playlists, and reports
events that must be drained while running and while paused; a game-side
director turns the session's musical moments into those calls. Reach for this
file when a game must make a sound, when sound does not start, or when music
should follow what happens in the game.

This file is one of the CodeBrix.WebPlatform.GameEngine blueprints. The [index](BLUEPRINTS-Index.md)
lists every recipe across all of the blueprint files and explains the
conventions the code blocks follow.

## Recipes in this file

- [Keep one audio engine for the whole application and hand it to every game host](#keep-one-audio-engine-for-the-whole-application-and-hand-it-to-every-game-host)
- [Start the engine and the sound from the title's first click](#start-the-engine-and-the-sound-from-the-titles-first-click)
- [Start music from the start action](#start-music-from-the-start-action)
- [Load sound effects into the audio engine once and register them with the game's facade](#load-sound-effects-into-the-audio-engine-once-and-register-them-with-the-games-facade)
- [Register every manifest sound with the engine's sound facade under the same key](#register-every-manifest-sound-with-the-engines-sound-facade-under-the-same-key)
- [Play sound effects with volume, pan and priority, within a voice pool and copy limits](#play-sound-effects-with-volume-pan-and-priority-within-a-voice-pool-and-copy-limits)
- [Keep every sound cue in one table from game events to effects](#keep-every-sound-cue-in-one-table-from-game-events-to-effects)
- [Play a sound effect for a game moment, honouring the sound setting](#play-a-sound-effect-for-a-game-moment-honouring-the-sound-setting)
- [Set bus volumes, mutes and fades for the player's mixer](#set-bus-volumes-mutes-and-fades-for-the-players-mixer)
- [Stream music from the backend in parts as it plays](#stream-music-from-the-backend-in-parts-as-it-plays)
- [Map game moments to music tracks in one table](#map-game-moments-to-music-tracks-in-one-table)
- [Play, cross-fade and quantise music with the music director](#play-cross-fade-and-quantise-music-with-the-music-director)
- [Turn musical moments into cross-fades, stingers and ducks over the engine's music director](#turn-musical-moments-into-cross-fades-stingers-and-ducks-over-the-engines-music-director)
- [Duck the music and play a stinger over it](#duck-the-music-and-play-a-stinger-over-it)
- [Play stems in lock and a playlist](#play-stems-in-lock-and-a-playlist)
- [Drain the music director's events while running and while paused](#drain-the-music-directors-events-while-running-and-while-paused)

## Related blueprints

- [BLUEPRINTS-GameHostingAndLoop.md](BLUEPRINTS-GameHostingAndLoop.md) - the start action that starts the audio engine, and a page that stops its sound when it is left
- [BLUEPRINTS-GameRulesCratesAndState.md](BLUEPRINTS-GameRulesCratesAndState.md) - the events and the session requests the sound table and the music director answer
- [BLUEPRINTS-SavesSettingsAndAssets.md](BLUEPRINTS-SavesSettingsAndAssets.md) - fetching the sound files and the stored volume settings
- [BLUEPRINTS-TestingGames-InPageSelfTests.md](BLUEPRINTS-TestingGames-InPageSelfTests.md) - in-page checks of what plays, how loud, and how a stream reads in parts
- [BLUEPRINTS-CardsAndDice.md](BLUEPRINTS-CardsAndDice.md) - the table's own deal, flip and roll sounds
- [BLUEPRINTS-NotYetCovered.md](BLUEPRINTS-NotYetCovered.md) - the engine's sound and music features no sample uses yet

---

## Starting sound

### Keep one audio engine for the whole application and hand it to every game host

**Also seen in.** CodeBrix.WebPlatform.GameEngine/samples/BrixInvaders/frontend/src (one host for the application)

**When you want this.** Several pages, each with a game of its own, and sound on all of them. A
browser lets a page start sound only inside a user action, so the page should have ONE audio
engine, made at start-up without starting, started by the first game's start action, and
shared by every later game - which then plays sound at once.

**The shape.** `Demo` holds `Option<AudioEngine>` (None when the browser gives no audio) and
caches. It is made once in `App` and provided as context. `host_options()` gives every game
host `HostAudio::Use(engine)` and turns the host's own console sink off (the application has
installed its own). `use_demo()` reads it back.

**Code.**

```rust
// From CodeBrix.WebPlatform.GameEngine/samples/GameEngineDemo/frontend/src/demo.rs
/// The shared state of the application.
#[derive(Clone)]
pub struct Demo {
    /// The page's one audio engine (None when the browser has no audio).
    pub audio: Option<AudioEngine>,
    /// Files fetched once, by name.
    cache: Rc<RefCell<HashMap<String, Rc<Vec<u8>>>>>,
    /// Sounds the audio engine holds already.
    loaded_sounds: Rc<RefCell<HashSet<String>>>,
    /// File sizes from the source's list.
    sizes: Rc<RefCell<HashMap<String, u64>>>,
}

impl Demo {
    /// The application's shared state (the audio engine made here; it starts at a game's start action).
    pub fn new() -> Demo {
        let options = EngineOptions { start_on_first_action: false, ..EngineOptions::default() };
        let audio = match AudioEngine::new(options) {
            Ok(a) => Some(a),
            Err(e) => {
                crate::web::console_log(&format!("no audio: {e}"));
                None
            }
        };
        Demo { audio, cache: Rc::default(), loaded_sounds: Rc::default(), sizes: Rc::default() }
    }

    /// The options of a page's game host: the shared audio engine (or none).
    pub fn host_options(&self) -> GameHostOptions {
        // The engine's log goes to the console through the application's own sink (`install_log`), which also keeps
        // the lines for the self-test: the host must not replace it with its plain console sink.
        GameHostOptions { audio: self.audio.clone().map(HostAudio::Use).unwrap_or(HostAudio::Off), console_log: false, ..GameHostOptions::default() }
    }
```

```rust
// From CodeBrix.WebPlatform.GameEngine/samples/GameEngineDemo/frontend/src/demo.rs
/// The application's shared state.
pub fn use_demo() -> Demo {
    use_context::<Demo>()
}
```

**Watch for.**
- `start_on_first_action: false`: the audio engine does not start itself; the engine's start
  action starts it inside the click's handler. While a host waits for its start action the
  host turns the audio engine's own start-at-first-action off anyway (AGENT-README, GameHost).
- `HostAudio::Create(..)` is the alternative when one page and one host are the whole
  application; `HostAudio::Off` when there is no audio engine.
- `tick_audio` stays at its default (true): the host's canvas layer ticks the audio engine
  once per animation frame. Turn it off only when the application drives that engine itself.

**See also.** "Give each page its own game host and stop its sound when the page is left" and
"Start a game behind a Continue button the game draws itself" in
BLUEPRINTS-GameHostingAndLoop.md.

### Start the engine and the sound from the title's first click

**Also seen in.** CodeBrix.WebPlatform.GameEngine/samples/BrixInvaders/frontend/crates/brixinvaders-game/src/game.rs (the engine's own start gate on a canvas button instead)

**When you want this.** The first screen is an HTML pane, not the canvas, so the
engine never sees the first click - but a browser starts sound only inside the
handler of a user action.

**The shape.** The title pane's `onclick` (on the whole pane, so any click
counts) calls `host.start_now()` once. That runs inside the DOM event handler,
so the host's audio engine may start; the game hears `on_started`. A signal
keeps it to one call.

**Code.**

```rust
// From CodeBrix.WebPlatform.GameEngine/samples/GoddessTempleDiscovery/frontend/src/panes.rs
/// Starts the engine (and the sound) at the first click: the start action, from a handler of the title.
fn start_once(page: &Page, ui: Ui) {
    if !*ui.started.peek() {
        let mut s = ui.started;
        s.set(true);
        page.host.start_now();
    }
}
```

```rust
// From CodeBrix.WebPlatform.GameEngine/samples/GoddessTempleDiscovery/frontend/src/panes.rs
#[component]
pub fn TitlePane() -> Element {
    let ui = use_context::<Ui>();
    let page = use_context::<Page>();
    let (epigraph, attribution) = screens::epigraph();
    let in_progress = *ui.game_in_progress.read();
    let p0 = page.clone();
    let open_setup = move |_| {
        let s = ui.settings.peek().clone();
        let mut setup = ui.setup;
        setup.set(goddesstemplediscovery_game::setup::Setup::open(&s.last_seats(), s.difficulty));
        ui.show(Pane::Setup);
    };
    rsx! {
        div { id: "pane-title", class: COVER, onclick: move |_| start_once(&p0, ui),
```

The self-test checks both halves: the engine is running and the audio context
is `Running`:

```rust
// From CodeBrix.WebPlatform.GameEngine/samples/GoddessTempleDiscovery/frontend/src/selftest.rs
    // 3. The start action: the title's first click starts the engine and the sound.
    let _ = d.click("btn-new-game").await;
    let started = wait_for(5.0, || d.game(|g, e| g.started.is_some() && e.is_running()).unwrap_or(false)).await;
    let audio = wait_for(3.0, || d.page.host.audio().is_some_and(|b| b.engine().audio_context().state() == web_sys::AudioContextState::Running)).await;
    let audio = if audio { "Running".to_string() } else { format!("{:?}", d.page.host.audio().map(|b| b.engine().audio_context().state())) };
    r.record("start: the title's first click starts the engine and the sound", verdict(started && audio.contains("Running"), format!("started {started}, audio context {audio}")));
```

**Watch for.**
- Call `start_now()` from the click handler itself, not from a later task or
  a timer: the browser's permission to start audio lasts only for the event.
- Without such a call the engine keeps waiting for a click, tap or key on the
  canvas (AGENT-README, THE START ACTION).

**See also.** "Configure a fixed, letterboxed playfield that waits for the
start action" and "Draw a start splash whose Continue button is the engine's
start gate" in BLUEPRINTS-GameHostingAndLoop.md.

### Start music from the start action

**Also seen in.** CodeBrix.WebPlatform.GameEngine/samples/BrixInvaders (title music)

**When you want this.** Title music that begins the moment the player clicks Continue.

**The shape.** `Game::on_started` runs in the frame after the start action, with the audio engine
already started by that click; the game asks the music director to play a streamed track by
its registered stream name.

**Code.**

```rust
// From CodeBrix.WebPlatform.GameEngine/samples/GameEngineDemo/frontend/src/games/first_run.rs
impl Game for FirstRun {
    fn on_started(&mut self, engine: &mut Engine, action: StartAction) {
        self.started = Some(action);
        // The music starts with the game: the sound engine was started by this very click.
        self.music_asked = engine.managers.music.play(MusicTrack::stream("title", MUSIC_STREAM).with_looping(true), 1.0, MusicTransitionQuantize::Immediate).is_ok();
    }
```

**Watch for.** Music asked for before the start does not fail: it WAITS and plays at the start
(`MusicManager::is_waiting_for_audio_start`, AGENT-README).

**See also.** "Start a game behind a Continue button the game draws itself" in
BLUEPRINTS-GameHostingAndLoop.md (the rest of this game).

## Sound effects

### Load sound effects into the audio engine once and register them with the game's facade

**Also seen in.** CodeBrix.WebPlatform.GameEngine/samples/BrixInvaders/frontend/crates/brixinvaders-game/src/audio

**When you want this.** Short sounds a game plays by key. The audio engine decodes them once per
page; each game host's sound facade needs only to know the key.

**The shape.** `Demo::add_sound` fetches the bytes, `load_sound(name, &bytes, Default::default())`
decodes them into the shared audio engine (once, remembered in a set), then
`managers.audio.register_sound(key, name)` tells this host's facade. For per-effect settings,
`register_sound_with(key, SoundEffect::new(name).on_bus(..).with_max_copies(..))`.

**Code.**

```rust
// From CodeBrix.WebPlatform.GameEngine/samples/GameEngineDemo/frontend/src/demo.rs
    /// Loads a sound file into the audio engine under `key` (once) and registers it with the host's sound facade.
    pub async fn add_sound(&self, host: &GameHost, key: &str, file: &str) -> Result<(), String> {
        let Some(audio) = self.audio.clone() else { return Err("no audio".to_string()) };
        if !self.loaded_sounds.borrow().contains(key) {
            let bytes = self.file(file).await?;
            audio.load_sound(key, &bytes, Default::default()).await.map_err(|e| format!("{file}: {e}"))?;
            self.loaded_sounds.borrow_mut().insert(key.to_string());
        }
        host.with_engine(|e| e.managers.audio.register_sound(key, key)).ok_or("the game host is busy")?;
        Ok(())
    }
```

```rust
// From CodeBrix.WebPlatform.GameEngine/samples/GameEngineDemo/frontend/src/games/audio_mix.rs
/// Registers the effects with the facade (the audio engine has loaded them under the same names).
pub fn register_effects(engine: &mut Engine) {
    let a = &mut engine.managers.audio;
    a.register_sound(ZAP, ZAP);
    let _ = a.register_sound_with(UP, SoundEffect::new(UP).on_bus(Bus::custom(UI_BUS)));
    let _ = a.register_sound_with(DOWN, SoundEffect::new(DOWN).with_max_copies(1));
}
```

```rust
// From CodeBrix.WebPlatform.GameEngine/samples/GameEngineDemo/frontend/src/pages/audio_mix.rs
/// Loads the sounds and registers both music streams with a host.
pub async fn load_audio(demo: &Demo, host: &GameHost) -> Result<(), String> {
    demo.add_sound(host, audio_mix::ZAP, names::ZAP_OGG).await?;
    demo.add_sound(host, audio_mix::UP, names::SHIELD_UP_OGG).await?;
    demo.add_sound(host, audio_mix::DOWN, names::SHIELD_DOWN_OGG).await?;
    host.with_engine(audio_mix::register_effects).ok_or("busy")?;
    demo.add_music(host, audio_mix::STREAM_A, names::MUSIC_A_OGG).await?;
    demo.add_music(host, audio_mix::STREAM_B, names::MUSIC_B_OGG).await?;
    Ok(())
}
```

**Watch for.** Loading a sound does not need the audio engine to be started: the pages load while
the game waits for its start action, and the sound plays from the first click on.

**See also.** "Register every manifest sound with the engine's sound facade under the same key";
"Play sound effects with volume, pan and priority, within a voice pool and copy limits".

### Register every manifest sound with the engine's sound facade under the same key

**When you want this.** The game plays sound effects through the engine's
sound facade (voices, buses, priorities), and the page loads the same sounds
into the audio engine. One key should name a sound in both places.

**The shape.** When the game is made, it registers every manifest sound with
`AudioManager::register_sound(key, name)` where the key and the audio-engine
name are the same string; the frontend's loader then loads the bytes into the
audio engine under that key.

**Code.**

```rust
// From CodeBrix.WebPlatform.GameEngine/samples/BrixInvaders/frontend/crates/brixinvaders-game/src/assets/loading.rs
/// Registers every sound of the manifest with the sound facade: the key is both the sound-effect
/// key and the name the audio engine loaded the sound under.
pub fn register_sounds(audio: &mut AudioManager) {
    for sound in manifest::SOUNDS {
        audio.register_sound(sound.key, sound.key);
    }
}
```

```rust
// From CodeBrix.WebPlatform.GameEngine/samples/BrixInvaders/frontend/crates/brixinvaders-game/src/assets/loading.rs
    #[test]
    fn every_manifest_sound_is_registered() {
        let mut audio = AudioManager::default();
        register_sounds(&mut audio);
        assert_eq!(audio.sound_keys().len(), manifest::SOUNDS.len());
        assert_eq!(audio.sound(keys::sfx::BOMB).map(|s| s.name.as_str()), Some(keys::sfx::BOMB));
    }
```

**Watch for.** The facade's registration happens in the game's constructor,
before the bytes arrive; the facade is arithmetic over a sound interface
(AGENT-README, OVERVIEW), so registering a name before its sound is loaded is
fine.

**See also.** "Load sound effects into the audio engine once and register them
with the game's facade" (the same two steps without a manifest); "Load every
game file by the asset manifest through the engine's asset loader" in
BLUEPRINTS-SavesSettingsAndAssets.md (where the bytes are loaded under the
key).

### Play sound effects with volume, pan and priority, within a voice pool and copy limits

**Also seen in.** CodeBrix.WebPlatform.GameEngine/samples/BrixInvaders/frontend/crates/brixinvaders-game/src/audio

**When you want this.** Every game with sound effects: place them left or right, keep a flood of
explosions from drowning everything, and keep one effect from overlapping itself.

**The shape.** `managers.audio.try_play_sfx(key, volume, pan, priority) -> bool`, or `play_sfx(key,
&SfxPlayOptions { volume, pan, priority, looping, .. }) -> Option<SoundInstanceId>`. The voice
pool holds at most `set_max_voices(n)` effects; `cull_policy` decides who gives way
(`CullOldest`, the default; `CullLowestPriority`; `RejectNew`). A per-effect limit comes from
`SoundEffect::with_max_copies`. `stop_all_sfx()` stops them.

**Code.**

```rust
// From CodeBrix.WebPlatform.GameEngine/samples/GameEngineDemo/frontend/src/pages/audio_mix.rs
        Row {
            Act { label: "Zap left", quiet: false, act: on(|e| { e.managers.audio.try_play_sfx(audio_mix::ZAP, 1.0, -0.9, 0); }) }
            Act { label: "Zap centre", quiet: false, act: on(|e| { e.managers.audio.try_play_sfx(audio_mix::ZAP, 1.0, 0.0, 0); }) }
            Act { label: "Zap right", quiet: false, act: on(|e| { e.managers.audio.try_play_sfx(audio_mix::ZAP, 1.0, 0.9, 0); }) }
            Act { label: "Zap quiet", quiet: true, act: on(|e| { e.managers.audio.try_play_sfx(audio_mix::ZAP, 0.25, 0.0, 0); }) }
            Act { label: "Six at once (pool of 4, lowest priority gives way)", quiet: true, act: on(|e| { e.managers.audio.set_max_voices(4); e.managers.audio.cull_policy = codebrix_gameengine::audio::CullPolicy::CullLowestPriority; for i in 0..6 { e.managers.audio.play_sfx(audio_mix::UP, &SfxPlayOptions { priority: i % 2, looping: true, ..SfxPlayOptions::default() }); } }) }
            Act { label: "Stop effects", quiet: true, act: on(|e| { e.managers.audio.stop_all_sfx(); }) }
            Act { label: "Shield down (one copy)", quiet: true, act: on(|e| { e.managers.audio.try_play_sfx(audio_mix::DOWN, 1.0, 0.0, 0); }) }
        }
```

**Watch for.**
- Priority is the engine's own: the audio engine has none; the pool decides before the audio
  engine is asked (the audio self-test checks all three policies).
- An engine pause does not silence sound effects; duck or pause the music, or pause the audio
  engine.

### Keep every sound cue in one table from game events to effects

**When you want this.** The rules crate reports dozens of event kinds. You
want one place that decides what the game sounds like - which effect, how
loud, how important when voices run out - and a test that no event kind was
forgotten.

**The shape.** An enum of effects, each with its key; a `SoundCue` (effect,
volume, priority); `cue_for(event)` mapping each event kind (sometimes by its
value) to a cue or `None`; and a `SILENT_KINDS` list for the kinds that are
deliberately quiet. The session turns each event's cue into a
`SessionRequest::Sound`; the game plays it with `try_play_sfx`.

**Code.**

```rust
// From CodeBrix.WebPlatform.GameEngine/samples/BrixInvaders/frontend/crates/brixinvaders-game/src/audio/sound_table.rs
/// One sound to play: which effect, how loud (0..1; the effects and master buses apply on top)
/// and how important it is when the voice pool is full (higher wins).
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct SoundCue {
    /// The effect.
    pub effect: SoundEffect,
    /// The play volume.
    pub volume: f32,
    /// The pool priority.
    pub priority: i32,
}

impl SoundCue {
    /// A cue.
    pub const fn new(effect: SoundEffect, volume: f32, priority: i32) -> SoundCue {
        SoundCue { effect, volume, priority }
    }

    /// The effect's sound key.
    pub fn key(&self) -> &'static str {
        self.effect.key()
    }
}

/// A menu cursor move.
pub const MENU_MOVE: SoundCue = SoundCue::new(SoundEffect::MenuMove, 0.6, 5);
```

```rust
// Adapted from CodeBrix.WebPlatform.GameEngine/samples/BrixInvaders/frontend/crates/brixinvaders-game/src/audio/sound_table.rs
/// The sound an event makes, if any.
pub fn cue_for(event: &GameEvent) -> Option<SoundCue> {
    use GameEventKind as K;
    use SoundEffect as S;
    let cue = |effect, volume, priority| Some(SoundCue::new(effect, volume, priority));
    match event.kind {
        K::WaveStarted => cue(S::WaveStart, 0.7, 6),
        K::SectorCleared => cue(S::SectorClear, 0.9, 9),
        K::PlayerFired => cue(S::PlayerLaser, 0.45, 2),
        K::EnemyFired if event.value > 1 => cue(S::BossLaser, 0.55, 3),
        K::EnemyFired => cue(S::EnemyLaser, 0.35, 1),
        // ...
        K::PowerUpCollected => match event.power_up {
            PowerUpKind::ShieldBubble => cue(S::ShieldUp, 0.8, 6),
            PowerUpKind::ExtraLife => cue(S::ExtraLife, 0.9, 7),
            _ => cue(S::PowerUpPickup, 0.8, 6),
        },
        // ...
        // Only a long chain's end is worth a sound.
        K::ChainBroken if event.value >= Scoring::CHAIN_STEP => cue(S::ChainBroken, 0.5, 4),
        K::ChainBroken => None,
        // ...
        K::BossDefeated => cue(S::BossExplosion, 1.0, 10),
        _ => None,
    }
}
```

```rust
// From CodeBrix.WebPlatform.GameEngine/samples/BrixInvaders/frontend/crates/brixinvaders-game/src/audio/sound_table.rs
    #[test]
    fn every_event_kind_is_either_mapped_or_deliberately_silent() {
        for kind in GameEventKind::ALL {
            let sounds = cue_for(&sounding(kind)).is_some();
            let silent = SILENT_KINDS.contains(&kind);
            assert!(sounds || silent, "{kind:?} needs a sound or a place in SILENT_KINDS");
            assert!(!(sounds && silent), "{kind:?} is both silent and mapped");
        }
    }

    #[test]
    fn every_cue_key_is_a_manifest_sound() {
        for kind in GameEventKind::ALL {
            if let Some(cue) = cue_for(&sounding(kind)) {
                assert!(manifest::path_of(cue.key()).is_some(), "{:?}", cue.effect);
                assert!((0.0..=1.0).contains(&cue.volume));
            }
        }
        for cue in [MENU_MOVE, MENU_CONFIRM, MENU_BACK, HIGH_SCORE] {
            assert!(cue.key().starts_with("kenney:"));
            assert!(manifest::path_of(cue.key()).is_some());
        }
    }
```

Menu sounds come from the session too, from the press itself rather than
from a game event:

```rust
// From CodeBrix.WebPlatform.GameEngine/samples/BrixInvaders/frontend/crates/brixinvaders-game/src/session/game_session.rs
    fn play_menu_sounds(&mut self, screen: GameScreen, menu: MenuInput) {
        if matches!(screen, GameScreen::Playing | GameScreen::Attract | GameScreen::Splash) {
            return;
        }
        let cue = if menu.confirm || menu.start {
            sound_table::MENU_CONFIRM
        } else if menu.back {
            sound_table::MENU_BACK
        } else if menu.up || menu.down || menu.left || menu.right {
            sound_table::MENU_MOVE
        } else {
            return;
        };
        self.requests.push(SessionRequest::Sound(cue));
    }
```

**Watch for.**
- Some events are silent here because the music director plays them as
  stingers (the boss warning, the game over); list those in `SILENT_KINDS`
  so the completeness test knows it was deliberate.
- The attract demo's events make particles but no sound: the session keeps
  them (`keep_events`) without looking up cues.
- Priorities matter only because the facade's cull policy is
  `CullLowestPriority` (set when the game is made).

**See also.** "Play sound effects with volume, pan and priority, within a
voice pool and copy limits"; "Report what happened in a step as a list of
events the game turns into sound and pictures" in
BLUEPRINTS-GameRulesCratesAndState.md (where the events come from).

### Play a sound effect for a game moment, honouring the sound setting

**When you want this.** A game moment (the newspaper opening) should play one
of the loaded sounds, and the player's "sounds off" setting must silence both
the table's own sounds and yours.

**The shape.** The CardsAndDice table's sounds are registered under their
catalog keys in `on_started`; the game plays one of them by that key with
`engine.managers.audio.try_play_sfx(key, volume, pan, priority)` when the
driver reports a `Rustle`, and only when `table.sound_enabled` is set. The
settings set `sound_enabled` on the table, so the table's deal, flip and roll
sounds follow the same switch.

**Code.**

```rust
// From CodeBrix.WebPlatform.GameEngine/samples/GoddessTempleDiscovery/frontend/src/game.rs
/// The newspaper's rustle: the CardsAndDice package's own card-slide sound.
pub const RUSTLE: &str = "sounds/card-slide-1.ogg";
```

```rust
// From CodeBrix.WebPlatform.GameEngine/samples/GoddessTempleDiscovery/frontend/src/game.rs
        self.driver.update(&mut self.cards.table, dt, false);
        for e in self.driver.take_ui_events() {
            if e == UiEvent::Rustle {
                if self.cards.table.sound_enabled && engine.managers.audio.try_play_sfx(RUSTLE, 0.5, 0.0, 0) {
                    self.rustles += 1;
                }
                continue;
            }
```

```rust
// From CodeBrix.WebPlatform.GameEngine/samples/GoddessTempleDiscovery/frontend/src/game.rs
    /// The settings changed.
    pub fn apply_settings(&mut self, settings: &Settings) {
        self.driver.apply_settings(settings, &mut self.cards.table);
    }
```

```rust
// From CodeBrix.WebPlatform.GameEngine/samples/GoddessTempleDiscovery/frontend/crates/goddesstemplediscovery-game/src/driver.rs
    /// The settings that change the table and the newspaper (sound, motion, speed, the headlines' times).
    pub fn apply_settings(&mut self, settings: &Settings, table: &mut CardsAndDiceTable) {
        self.settings = settings.clone();
        table.sound_enabled = settings.sound_enabled;
        table.reduced_motion = settings.reduced_motion;
        let _ = table.set_animation_speed(settings.animation_speed as f32);
    }
```

**Watch for.** `try_play_sfx` answers false when it did not play (no output,
sound not started, unknown key, refused by the voice pool, or the output does
not have the sound); the sample counts only the plays that started.

### Set bus volumes, mutes and fades for the player's mixer

**Also seen in.** CodeBrix.WebPlatform.GameEngine/samples/BrixInvaders (volume settings)

**When you want this.** Volume sliders (master, music, effects) and mute buttons, a fade of
everything, or a bus of the game's own (interface sounds).

**The shape.** `Bus::Master | Music | Effects | Custom(name)` are the audio engine's groups.
`set_bus_volume(&bus, v)`, `set_bus_muted`, `is_bus_muted`, `fade_bus(&bus, v, seconds)`;
`mixer()` reads them all back. An effect joins a custom bus with `SoundEffect::on_bus`.

**Code.**

```rust
// From CodeBrix.WebPlatform.GameEngine/samples/GameEngineDemo/frontend/src/pages/audio_mix.rs
        Row {
            Act { label: "Effects bus 0.3", quiet: true, act: on(|e| e.managers.audio.set_bus_volume(&Bus::Effects, 0.3)) }
            Act { label: "Effects bus 1", quiet: true, act: on(|e| e.managers.audio.set_bus_volume(&Bus::Effects, 1.0)) }
            Act { label: "Mute music", quiet: true, act: on(|e| { let m = e.managers.audio.is_bus_muted(&Bus::Music); e.managers.audio.set_bus_muted(&Bus::Music, !m); }) }
            Act { label: "Fade master to 0.5", quiet: true, act: on(|e| e.managers.audio.fade_bus(&Bus::Master, 0.5, 1.0)) }
            Act { label: "Master 1", quiet: true, act: on(|e| e.managers.audio.set_bus_volume(&Bus::Master, 1.0)) }
        }
```

```rust
// From CodeBrix.WebPlatform.GameEngine/samples/GameEngineDemo/frontend/src/games/audio_mix.rs
    fn on_render(&mut self, engine: &mut Engine, _frame: &FrameTime) {
        let m = &engine.managers;
        let l = &mut self.hud;
        l.clear();
        let now = m.music.now_playing().map(|t| t.key.clone()).unwrap_or_else(|| "-".to_string());
        let mixer = m.audio.mixer();
        if engine.is_waiting_for_start() {
            hud::line(l, "Click or press a key: that starts the sound", 60.0, 90.0, 11.0, Color::WHITE);
        }
        hud::lines(l, &[
            format!("music: {now}  playing {}  position {:.1} s", m.music.is_playing(), m.music.position().unwrap_or(0.0)),
            format!("duck x{:.2}  ducks {}  pending transition {}", m.music.duck_multiplier(), m.music.ducks().len(), m.music.has_pending_transition()),
            format!("stems: second at {:.2}", m.music.stem_volume("second").unwrap_or(0.0)),
            format!("voices {} of {}", m.audio.active_voices().len(), m.audio.max_voices()),
            format!("master {:.2}{}  music {:.2}{}  effects {:.2}{}", mixer.master_volume, if mixer.master_muted { " M" } else { "" }, mixer.music_volume, if mixer.music_muted { " M" } else { "" }, mixer.sfx_volume, if mixer.sfx_muted { " M" } else { "" }),
            format!("events {}", self.music_events.len()),
        ]);
        let snapshot = l.publish();
        engine.submit(10, snapshot);
    }
```

**Watch for.** What a listener hears is the product: an effect at 0.6 on the effects bus at 0.5
is heard at 0.30 (the audio self-test reads `heard_gain` from the audio engine's list of what
plays).

## Music

### Stream music from the backend in parts as it plays

**Also seen in.** CodeBrix.WebPlatform.GameEngine/samples/BrixInvaders/frontend/src/files.rs (the same stream source without the counting)

**When you want this.** Music tracks of many megabytes. Fetching them whole delays the music and
wastes bandwidth; the engine's stream helper reads a seekable file in bounded parts as it
plays, through two closures the application writes with its generated client (the engine
never fetches).

**The shape.** A `StreamSource::new(StreamFile::Seekable { size }, ranged_read, download_from)`:
the first closure turns the engine's INCLUSIVE `StreamByteRange` into the client's
`ByteRange` and returns a `RangeReply`; the second opens a download from an offset (the
generated `stream` / `stream_from`) and wraps the client's `ByteStream` as a `StreamDownload`
(its ETag and a `next_chunk` closure). The source is registered with the host's sound bridge
under a stream name; the music director plays tracks by that name.

**Code.**

```rust
// From CodeBrix.WebPlatform.GameEngine/samples/GameEngineDemo/frontend/src/files.rs
/// The engine's inclusive byte range as the client's.
fn client_range(range: StreamByteRange) -> ByteRange {
    match range {
        StreamByteRange::From { start } => ByteRange::From { start },
        StreamByteRange::FromTo { start, end } => ByteRange::Span { start, length: end.saturating_sub(start) + 1 },
        StreamByteRange::Last { length } => ByteRange::Last { length },
    }
}

/// A download as the engine's stream helper reads it: its ETag and the next piece each time it is asked.
fn download(name: &'static str, stream: ByteStream) -> StreamDownload {
    let etag = stream.etag().map(str::to_string);
    let body = Rc::new(RefCell::new(Some(stream)));
    StreamDownload {
        etag,
        next_chunk: Box::new(move || {
            let body = body.clone();
            Box::pin(async move {
                let taken = body.borrow_mut().take();
                let mut stream = taken?;
                let piece = stream.next().await;
                *body.borrow_mut() = Some(stream);
                if let Some(Ok(bytes)) = &piece {
                    note(name, |t| t.received += bytes.len() as u64);
                }
                piece.map(|p| p.map_err(|e| e.message()))
            })
        }),
    }
}

/// The STREAM SOURCE of a music file of the file source: seekable (every file of a source answers ranges), of the
/// size the source's list gives, read with the generated `range` and `stream_from` functions.
pub fn music_source(name: &'static str, size: u64) -> StreamSource {
    StreamSource::new(
        StreamFile::Seekable { size },
        move |range| async move {
            let asked = match range {
                StreamByteRange::From { start } => size.saturating_sub(start),
                StreamByteRange::FromTo { start, end } => end.saturating_sub(start) + 1,
                StreamByteRange::Last { length } => length.min(size),
            };
            note(name, |t| {
                t.ranges += 1;
                t.requested += asked;
            });
            let part = game_engine_demo::range(name, client_range(range)).await.map_err(|e| e.message())?;
            note(name, |t| t.received += part.bytes.len() as u64);
            Ok(RangeReply { start: part.start, bytes: part.bytes, total_size: Some(part.total_size), etag: part.etag })
        },
        move |offset| async move {
            note(name, |t| {
                t.downloads += 1;
                t.requested += size.saturating_sub(offset);
            });
            let stream = if offset == 0 { game_engine_demo::stream(name).await } else { game_engine_demo::stream_from(name, offset).await };
            stream.map(|s| download(name, s)).map_err(|e| e.message())
        },
    )
}
```

```rust
// From CodeBrix.WebPlatform.GameEngine/samples/GameEngineDemo/frontend/src/demo.rs
    /// Registers a music file of the file source as a stream of the host's sound bridge (the music director plays
    /// it by `stream`).
    pub async fn add_music(&self, host: &GameHost, stream: &str, file: &'static str) -> Result<(), String> {
        let size = self.size(file).await?;
        let bridge = host.audio().ok_or("no audio")?;
        bridge.register_stream(stream, files::music_source(file, size));
        Ok(())
    }
```

A game with an asset manifest registers every track the same way while it loads, taking the
sizes from the list it already fetched; nothing of the music is downloaded up front:

```rust
// From CodeBrix.WebPlatform.GameEngine/samples/BrixInvaders/frontend/src/loading.rs
    // 4. The music: streams, never downloaded up front.
    if let Some(bridge) = host.audio() {
        for track in manifest::MUSIC {
            tell(format!("music stream {}", track.path), &mut step);
            let size = sizes.get(track.path).copied().ok_or_else(|| format!("{} is not served by the backend's file source", track.path))?;
            bridge.register_stream(track.key, files::music_source(track.path, size));
            summary.streams += 1;
        }
    }
```

**Watch for.**
- `FromTo { start, end }` is inclusive: a client that takes a length needs `end - start + 1`
  (AGENT-README, COMMON PITFALLS).
- Every file of a file source answers ranges, so `StreamFile::Seekable` with the size from the
  source's list is right for all of them.
- The `ByteStream` is kept in an `Rc<RefCell<Option<..>>>` and taken out for each await, so the
  `next_chunk` closure can be called again while nothing is borrowed across the await.
- A stream whose server keeps failing is not opened again at once (backing off up to 30 s), and
  a music pause holds the stream where it is with nothing fetched (AGENT-README, STREAMS).
- The `note(..)` calls only count what the stream asks for, for the self-test; a game's own
  stream source can leave them out, as BrixInvaders does.
- Registering a stream fetches nothing: the BrixInvaders self-test checks that no music is
  fetched before the start action and that the title track streams by parts (MAINTAINER-README,
  HOW THE ASSETS LOAD).

**See also.** "Play, cross-fade and quantise music with the music director"; "Count what a
stream asks for, to prove it reads in parts" in BLUEPRINTS-TestingGames-InPageSelfTests.md. The AGENT-README's
part on STREAMS AND THE STREAM HELPER names `GameEngineDemo/frontend/src/files.rs` as a complete
stream source; "Serve every game file from one file source on disk" in
BLUEPRINTS-ApplicationAndBuild-BackendAssetsAndBuild.md (the backend side that answers the ranges).

### Map game moments to music tracks in one table

**When you want this.** A handful of pre-rendered tracks, and a game with a
title, several sector designs and a boss. Which track plays when should be one
table a designer can change, with a test that every name is a real track.

**The shape.** Constants name the title track, the sector-design tracks and
the boss track by their manifest keys; small functions pick a sector's track
by its design (sectors past the fifth repeat the designs). A test checks
every name against the manifest's music list and that neighbouring sectors
differ.

**Code.**

```rust
// From CodeBrix.WebPlatform.GameEngine/samples/BrixInvaders/frontend/crates/brixinvaders-game/src/audio/music_table.rs
/// The title (and the menus around it): "calm and spacious".
pub const TITLE_TRACK: &str = "music:safe-beyond-the-searchlights";

/// The tracks of sector designs 1..5, in order: Outer Picket ("steady and bright"), Raider Lanes
/// ("restless and swooping"), Aegis Belt ("wide and eerie"), Missile Reach ("tense and minor"),
/// Mothership Gate ("grand and driving").
pub const SECTOR_TRACKS: [&str; 5] = [
    "music:running-toward-the-light",
    "music:the-rope-reaches-the-window",
    "music:out-of-the-flood",
    "music:across-the-collapsing-bridge",
    "music:a-way-through-the-smoke",
];

/// Every boss fight.
pub const BOSS_TRACK: &str = "music:a-signal-from-the-helicopter";

/// The length of every track in seconds (they are all written to ten minutes), used for the
/// position before the stream reports one.
pub const TRACK_SECONDS: f64 = 600.0;

/// The track of a sector (by its design).
pub fn sector_track(sector: i32) -> &'static str {
    SECTOR_TRACKS[(sector_rules::design_of(sector.max(1)) - 1) as usize]
}
```

```rust
// From CodeBrix.WebPlatform.GameEngine/samples/BrixInvaders/frontend/crates/brixinvaders-game/src/audio/music_table.rs
    #[test]
    fn every_mapped_track_is_a_manifest_track() {
        for name in SECTOR_TRACKS.iter().chain([&TITLE_TRACK, &BOSS_TRACK]) {
            assert!(manifest::MUSIC.iter().any(|m| m.key == *name), "{name} is not in the manifest");
        }
    }
```

**Watch for.** The track names are the stream names the loader registered
(the manifest keys), so changing a mapping needs no other change.

### Play, cross-fade and quantise music with the music director

**Also seen in.** CodeBrix.WebPlatform.GameEngine/samples/BrixInvaders (title and level music)

**When you want this.** Background music that changes with the game: a new piece cross-faded in
at once, or on the next bar so the change lands on the beat.

**The shape.** A `MusicTrack::stream(key, stream_name)` plays a registered stream;
`with_looping`, and `with_timeline(MusicTimeline::new(bpm, beats_per_bar)?.with_marker(..))`
give it a beat grid. `music.play(track, fade_in, quantize)`, `crossfade_to(track, seconds,
MusicTransitionQuantize::Immediate | Beat | Bar)`, `stop(fade, quantize)`. A quantised
transition is pending until its boundary (`has_pending_transition()`).

**Code.**

```rust
// From CodeBrix.WebPlatform.GameEngine/samples/GameEngineDemo/frontend/src/games/audio_mix.rs
/// Track A, with a beat grid (120 bpm, 4 beats a bar) and a marker, looping.
pub fn track_a() -> MusicTrack {
    let grid = MusicTimeline::new(120.0, 4.0).map(|t| t.with_marker("chorus", 20.0)).ok();
    let mut t = MusicTrack::stream("track-a", STREAM_A).with_looping(true);
    if let Some(grid) = grid {
        t = t.with_timeline(grid);
    }
    t
}

/// Track B, looping.
pub fn track_b() -> MusicTrack {
    MusicTrack::stream("track-b", STREAM_B).with_looping(true)
}
```

```rust
// From CodeBrix.WebPlatform.GameEngine/samples/GameEngineDemo/frontend/src/games/audio_mix.rs
/// The page's and the self-test's actions on the engine.
pub mod act {
    use super::*;

    /// Plays track A (fading in over 0.5 s).
    pub fn play_a(e: &mut Engine) -> bool {
        e.managers.music.play(track_a(), 0.5, MusicTransitionQuantize::Immediate).is_ok()
    }

    /// Cross-fades to track B over `seconds`, at once or on the next bar of A's grid.
    pub fn crossfade_b(e: &mut Engine, seconds: f64, quantize: MusicTransitionQuantize) -> bool {
        e.managers.music.crossfade_to(track_b(), seconds, quantize).is_ok()
    }
```

```rust
// From CodeBrix.WebPlatform.GameEngine/samples/GameEngineDemo/frontend/src/games/audio_mix.rs
    /// Stops the music (0.5 s fade).
    pub fn stop(e: &mut Engine) -> bool {
        e.managers.music.stop(0.5, MusicTransitionQuantize::Immediate)
    }
```

**Watch for.**
- The grid belongs to the track that is playing: a Bar transition from track A waits for A's
  next bar line (at 120 bpm and 4 beats, every 2 s).
- A music pause holds the stream where it is (nothing fetched) and `resume()` goes on from the
  same sample.
- Do not call the music director's update yourself while paused: the engine keeps it running
  (COMMON PITFALLS).

### Turn musical moments into cross-fades, stingers and ducks over the engine's music director

**When you want this.** The session only knows what moment it is - title,
sector, boss, game over, paused, resumed. The music should cross-fade between
looping streamed tracks, play a warning stinger with the music ducked under
it, hold the music down under the game-over stinger until the title, duck
under the pause menu while playing on, and pause where it is while the page
is hidden.

**The shape.** A game-side `MusicDirector` holds the current track and the
duck handles it owns, and turns each `MusicCall` into calls on the engine's
`MusicManager`: `play` / `crossfade_to` a `MusicTrack::stream(..)` set to
loop, `play_stinger_on_bus` plus a timed `duck`, `play_stinger_with_held_duck`,
`push_duck` / `release_duck`, `pause` / `resume`. A call that changes nothing
is ignored; a failure is logged and the game plays on.

**Code.**

```rust
// From CodeBrix.WebPlatform.GameEngine/samples/BrixInvaders/frontend/crates/brixinvaders-game/src/audio/music_director.rs
    /// The music starts (at the start action): the title track fades in.
    pub fn start(&mut self, music: &mut MusicManager) {
        self.go_to(music, TITLE_TRACK, "start-up");
    }

    /// Carries out one moment.
    pub fn apply(&mut self, music: &mut MusicManager, call: MusicCall) {
        match call {
            MusicCall::Title => {
                self.release_ducks(music);
                self.go_to(music, TITLE_TRACK, "title");
            }
            MusicCall::Sector(sector) => {
                self.release_ducks(music);
                self.go_to(music, music_table::sector_track(sector), &format!("sector {sector}"));
            }
            MusicCall::Boss(sector) => {
                if !music.play_stinger_on_bus(sfx::BOSS_WARNING, Bus::Effects, 1.0, false, 0.0) {
                    self.log.push("music: the boss-warning stinger did not play".to_string());
                }
                music.duck(BOSS_DUCK_DEPTH, BOSS_ATTACK, BOSS_HOLD, BOSS_RELEASE);
                self.log.push(format!("music: boss of sector {sector} - ducked to {BOSS_DUCK_DEPTH} under the boss-warning stinger"));
                self.go_to(music, music_table::boss_track(sector), &format!("boss of sector {sector}"));
            }
            MusicCall::GameOver => {
                self.release_pause_duck(music);
                if self.game_over_duck.is_none() {
                    self.game_over_duck = Some(music.play_stinger_with_held_duck(
                        sfx::GAME_OVER,
                        GAME_OVER_DUCK_DEPTH,
                        GAME_OVER_FADE,
                        GAME_OVER_RELEASE,
                        Bus::Effects,
                        1.0,
                    ));
                }
                self.log.push(format!("music: game over - held down to {GAME_OVER_DUCK_DEPTH} under the game-over stinger"));
            }
            MusicCall::Pause => {
                if self.pause_duck.is_none() {
                    self.pause_duck = Some(music.push_duck(PAUSE_DUCK_DEPTH, PAUSE_ATTACK, PAUSE_RELEASE));
                }
                self.log.push(format!("music: paused - ducked to {PAUSE_DUCK_DEPTH} (the music plays on under the pause menu)"));
            }
            MusicCall::Resume => {
                self.release_pause_duck(music);
                self.log.push("music: resumed - back to full level".to_string());
            }
        }
    }

    /// The page was hidden: the music pauses where it is.
    pub fn page_hidden(&mut self, music: &mut MusicManager) {
        if !self.hidden {
            self.hidden = true;
            music.pause();
            self.log.push("music: page hidden - paused".to_string());
        }
    }

    /// The page is visible again: the music carries on.
    pub fn page_shown(&mut self, music: &mut MusicManager) {
        if self.hidden {
            self.hidden = false;
            music.resume();
            self.log.push("music: page shown - playing again".to_string());
        }
    }

    fn go_to(&mut self, music: &mut MusicManager, track: &'static str, moment: &str) {
        if self.current == Some(track) && music.is_playing() {
            return;
        }
        let next = MusicTrack::stream(track, track).with_looping(true).with_duration(TRACK_SECONDS);
        let result = if music.is_playing() {
            music.crossfade_to(next, if track == music_table::BOSS_TRACK { BOSS_CROSSFADE_SECONDS } else { CROSSFADE_SECONDS }, MusicTransitionQuantize::Immediate)
        } else {
            music.play(next, FIRST_FADE_IN, MusicTransitionQuantize::Immediate)
        };
        match result {
            Ok(()) => {
                self.current = Some(track);
                self.log.push(format!("music: {moment} - {track}"));
            }
            Err(error) => self.log.push(format!("music: {moment} - {track} could not play: {error}; the game plays on")),
        }
    }
```

The timings are named constants, one tied to the rules crate's own boss
warning so the duck lasts as long as the warning:

```rust
// From CodeBrix.WebPlatform.GameEngine/samples/BrixInvaders/frontend/crates/brixinvaders-game/src/audio/music_director.rs
/// The music level while the pause menu is up.
pub const PAUSE_DUCK_DEPTH: f32 = 0.35;
/// How fast the music ducks when the pause menu opens.
pub const PAUSE_ATTACK: f64 = 0.25;
/// How fast it comes back after the pause menu.
pub const PAUSE_RELEASE: f64 = 0.5;
/// The music level under the boss warning.
pub const BOSS_DUCK_DEPTH: f32 = 0.3;
/// How fast the music ducks under the boss warning.
pub const BOSS_ATTACK: f64 = 0.15;
/// How long it stays ducked (the warning lasts three seconds).
pub const BOSS_HOLD: f64 = brixinvaders_rules::GameSimulation::<brixinvaders_rules::GameRandom>::BOSS_WARNING_DURATION - 0.5;
```

**Watch for.**
- `MusicTrack::stream(name, stream)` plays a stream registered by the page
  under that name; the director never knows the file path.
- Keep the duck handles: `push_duck` and the held game-over duck stay down
  until released, and going to the title releases both.
- `with_duration(TRACK_SECONDS)` gives the director a length to work with
  before the stream reports one.
- Before the start action there is no running sound output; the director's
  failure path logs "could not play" and the game carries on (a test covers
  it).

**See also.** "Map game moments to music tracks in one table"; "Play,
cross-fade and quantise music with the music director" and "Duck the music
and play a stinger over it" (the engine calls on their own); "Pause the game's
own way when the page is hidden" in BLUEPRINTS-GameHostingAndLoop.md. The
AGENT-README's music director section (streams, ducks, stingers).

### Duck the music and play a stinger over it

**Also seen in.** CodeBrix.WebPlatform.GameEngine/samples/BrixInvaders (a duck under the pause menu)

**When you want this.** Lower the music for a moment (a voice line, a pause menu) and bring it
back; play a short fanfare over the music that ducks it.

**The shape.** `music.duck(depth, attack, hold, release)` is a timed duck;
`push_duck(depth, attack, release)` returns a handle you release yourself with
`release_duck`. `play_stinger(sound_name, volume, duck)` plays a LOADED sound over the music.
`duck_multiplier()` and `ducks()` read the state.

**Code.**

```rust
// From CodeBrix.WebPlatform.GameEngine/samples/GameEngineDemo/frontend/src/games/audio_mix.rs
    /// A timed duck: down to 0.25 over 0.1 s, held 1 s, back over 0.3 s.
    pub fn duck(e: &mut Engine) {
        e.managers.music.duck(0.25, 0.1, 1.0, 0.3);
    }

    /// A stinger over the music, ducking it.
    pub fn stinger(e: &mut Engine) -> bool {
        e.managers.music.play_stinger(UP, 1.0, true)
    }
```

**Watch for.** Ducks are counted and the deepest wins; a forgotten `push_duck` handle keeps the
music down until `clear_ducks()`.

### Play stems in lock and a playlist

**When you want this.** Layered music (a second instrument group faded in as the action rises) or
a sequence of tracks.

**The shape.** `MusicStemSet::new(key, &[(stem, stream), ..])` starts every stem on one timeline
time; `fade_stem_to(stem, volume, seconds)` brings one in or out; `stem_volume(stem)` reads it.
`MusicPlaylist::with_tracks([..])` played with `play_playlist(list, crossfade)`; `next(fade)`
and `previous` move through it.

**Code.**

```rust
// From CodeBrix.WebPlatform.GameEngine/samples/GameEngineDemo/frontend/src/games/audio_mix.rs
/// Both tracks as stems of one piece (the first audible, the second at 0 until it is faded in).
pub fn stems() -> MusicStemSet {
    MusicStemSet::new("stems", &[("first", STREAM_A), ("second", STREAM_B)])
}

/// A playlist of both tracks.
pub fn playlist() -> MusicPlaylist {
    MusicPlaylist::with_tracks([MusicTrack::stream("list-a", STREAM_A).with_looping(false), MusicTrack::stream("list-b", STREAM_B).with_looping(false)])
}
```

```rust
// From CodeBrix.WebPlatform.GameEngine/samples/GameEngineDemo/frontend/src/games/audio_mix.rs
    /// The stems, then the second faded in over 1 s.
    pub fn stems_play(e: &mut Engine) -> bool {
        e.managers.music.play(stems(), 0.0, MusicTransitionQuantize::Immediate).is_ok()
    }

    /// Fades the second stem to `volume`.
    pub fn stem_fade(e: &mut Engine, volume: f32) -> bool {
        e.managers.music.fade_stem_to("second", volume, 1.0)
    }

    /// The playlist (cross-fading 0.5 s between entries).
    pub fn playlist_play(e: &mut Engine) -> bool {
        e.managers.music.play_playlist(playlist(), 0.5).is_ok()
    }
```

**Watch for.** Stems after the first start silent until faded in (the self-test reads the second
at below 0.05, then above 0.9 after its fade).

### Drain the music director's events while running and while paused

**When you want this.** Reacting to music events (a transition queued, a track finished) or
showing them.

**The shape.** `music.take_events()` drains the queue; drain it in `on_frame` AND in
`on_paused_frame`, because the director keeps running in a pause.

**Code.**

```rust
// From CodeBrix.WebPlatform.GameEngine/samples/GameEngineDemo/frontend/src/games/audio_mix.rs
impl Game for AudioMix {
    fn on_started(&mut self, _engine: &mut Engine, action: StartAction) {
        self.started = Some(action);
    }

    fn on_frame(&mut self, engine: &mut Engine, _frame: &FrameTime) {
        self.music_events.extend(engine.managers.music.take_events());
    }

    fn on_paused_frame(&mut self, engine: &mut Engine, _frame: &FrameTime) {
        self.music_events.extend(engine.managers.music.take_events());
    }
```

**Watch for.** Engine queues are bounded and drop the oldest: an undrained queue loses events
silently (COMMON PITFALLS: `take_contacts`, `take_ticks`, `take_events`).
