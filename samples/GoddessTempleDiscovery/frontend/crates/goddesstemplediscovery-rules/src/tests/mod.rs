//! The desktop game's rules tests, carried over case for case with the same expected values (the
//! desktop `GoddessTempleDiscovery.Rules.Tests`), plus the content checks of its catalog tests and
//! a few of this crate's own.

mod support;

mod catalog_tests;
mod computer_brain_tests;
mod depth_tiers_tests;
mod editions_tests;
mod final_scoring_tests;
mod game_engine_determinism_tests;
mod game_engine_dig_tests;
mod game_engine_favor_tests;
mod game_engine_hand_limit_tests;
mod game_engine_phase_tests;
mod game_engine_publish_tests;
mod game_engine_recruit_study_survey_tests;
mod game_engine_season_tests;
mod game_engine_setup_tests;
mod game_rules_tests;
mod journal_writer_tests;
mod random_tests;
mod report_scoring_tests;
mod site_deck_builder_tests;
