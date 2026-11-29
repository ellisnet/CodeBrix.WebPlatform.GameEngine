//! The crate tests: every test of the desktop rules project, carried over case for case with the
//! same expected values (one file per desktop test class, same test names in snake case), plus
//! tests for what is new or thin there (marked "Added" in each file).

mod support;

mod attract_pilot_tests;
mod boss_tests;
mod collision_resolver_tests;
mod difficulty_table_tests;
mod enemy_behaviours_tests;
mod enemy_tests;
mod formation_controller_tests;
mod game_events_tests;
mod game_input_tests;
mod game_random_tests;
mod game_settings_tests;
mod game_setup_tests;
mod game_simulation_tests;
mod golden_seed_runs;
mod high_score_json_tests;
mod high_score_table_tests;
mod hit_box_tests;
mod menu_input_tests;
mod meteor_field_tests;
mod name_entry_tests;
mod player_ship_tests;
mod power_up_system_tests;
mod projectiles_tests;
mod scoring_tests;
mod screen_state_machine_tests;
mod sector_rules_tests;
mod settings_menu_tests;
mod state_hash_tests;
mod ufo_tests;
mod wave_script_tests;
