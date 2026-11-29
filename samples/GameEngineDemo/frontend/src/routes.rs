//! The pages, inside the one layout (`SiteLayout`), in the order of the navigation.

use dioxus::prelude::*;

use crate::layout::SiteLayout;
use crate::pages::audio_mix::AudioPage;
use crate::pages::drawing::DrawingPage;
use crate::pages::effects::{EffectsPage, ParticlePage};
use crate::pages::gamepad::GamepadPage;
use crate::pages::input::InputPage;
use crate::pages::loop_time::LoopTime;
use crate::pages::page_services::PageServicesPage;
use crate::pages::pixel_frames::PixelFramesPage;
use crate::pages::platformer::PlatformerPage;
use crate::pages::save_restore::SaveRestorePage;
use crate::pages::scenes::{CoordinatesPage, ScenesPage};
use crate::pages::slider::SliderPage;
use crate::pages::start::Start;
use crate::selftest::SelfTest;

/// The pages.
#[derive(Clone, Debug, PartialEq, Routable)]
#[rustfmt::skip]
pub enum Route {
    #[layout(SiteLayout)]
        #[route("/")]
        Start {},
        #[route("/loop")]
        LoopTime {},
        #[route("/drawing")]
        DrawingPage {},
        #[route("/input")]
        InputPage {},
        #[route("/gamepad")]
        GamepadPage {},
        #[route("/sound")]
        AudioPage {},
        #[route("/scenes")]
        ScenesPage {},
        #[route("/effects")]
        EffectsPage {},
        #[route("/particles")]
        ParticlePage {},
        #[route("/pixels")]
        PixelFramesPage {},
        #[route("/save")]
        SaveRestorePage {},
        #[route("/page")]
        PageServicesPage {},
        #[route("/platformer")]
        PlatformerPage {},
        #[route("/slider")]
        SliderPage {},
        #[route("/coordinates")]
        CoordinatesPage {},
        #[route("/self-test")]
        SelfTest {},
}
