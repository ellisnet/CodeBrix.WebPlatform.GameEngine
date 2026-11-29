//! Plugins: the [`EnginePlugin`] trait and [`EnginePluginRegistry`] (the .NET `IEnginePlugin`
//! and `EnginePluginRegistry`) - code that hooks the engine's frame without the game wiring each
//! call.
//!
//! The four hooks run at the same points as .NET's: [`PluginHook::PreCycle`] at the start of each
//! fixed step, [`PluginHook::PostCycle`] at the end of each frame's upkeep, and
//! [`PluginHook::PreFrameRender`] / [`PluginHook::PostFrameRender`] around the drawing of the
//! world (these two also while paused, as rendering runs then). Each hook gets `&mut Managers`
//! and the [`CycleContext`] (its `delta_seconds` is the .NET hook's `deltaSeconds`).
//!
//! A plugin's `on_initialize` runs once, at the first hook after it was registered (the registry
//! has no `Managers` of its own when it is registered); `on_shutdown` runs when it is taken out
//! with [`unregister`] or [`shutdown_all`].
//!
//! The .NET `OnPostRenderCanvas` hook (a drawing canvas) has no counterpart: the browser module
//! draws, and a plugin adds drawing by building a draw list and submitting it as a game does.
//!
//! WHILE A HOOK RUNS the registry is taken out of `Managers` (`std::mem::take`), so a plugin gets
//! `&mut Managers`. A plugin may register or unregister plugins from inside a hook: the change is
//! applied when the hook round ends.

use std::any::Any;
use std::fmt;

use crate::engine::{CycleContext, Managers};
use crate::error::EngineError;

/// The four points of a frame where plugins are called (the .NET plugin hooks).
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum PluginHook {
    /// Before the frame's steps.
    PreCycle,
    /// Before the world is drawn.
    PreFrameRender,
    /// After the world is drawn.
    PostFrameRender,
    /// At the end of the frame's upkeep.
    PostCycle,
}

/// A plugin (the .NET `IEnginePlugin`). Every method but [`name`](Self::name) has an empty
/// default. Plugins are `'static` so that the registry can hand back the concrete type
/// ([`EnginePluginRegistry::get_as`]).
pub trait EnginePlugin: Any {
    /// The plugin's name: unique in a registry.
    fn name(&self) -> &str;

    /// The plugin's version text ("" by default).
    fn version(&self) -> &str {
        ""
    }

    /// Runs once, at the first hook after registration.
    fn on_initialize(&mut self, managers: &mut Managers) {
        let _ = managers;
    }

    /// At the start of each fixed step.
    fn on_pre_cycle(&mut self, managers: &mut Managers, ctx: &CycleContext) {
        let _ = (managers, ctx);
    }

    /// Before the world is drawn.
    fn on_pre_frame_render(&mut self, managers: &mut Managers, ctx: &CycleContext) {
        let _ = (managers, ctx);
    }

    /// After the world is drawn.
    fn on_post_frame_render(&mut self, managers: &mut Managers, ctx: &CycleContext) {
        let _ = (managers, ctx);
    }

    /// At the end of each frame's upkeep.
    fn on_post_cycle(&mut self, managers: &mut Managers, ctx: &CycleContext) {
        let _ = (managers, ctx);
    }

    /// When the plugin is unregistered through [`unregister`] or [`shutdown_all`].
    fn on_shutdown(&mut self, managers: &mut Managers) {
        let _ = managers;
    }
}

struct Registered {
    plugin: Box<dyn EnginePlugin>,
    initialized: bool,
}

/// The registered plugins (`Managers::plugins`), called in the order registered.
#[derive(Default)]
pub struct EnginePluginRegistry {
    plugins: Vec<Registered>,
    /// Names unregistered while the registry was taken out for a hook round.
    pending_removals: Vec<String>,
    /// True for the empty stand-in that sits in `Managers` while a hook round runs.
    stand_in: bool,
}

impl fmt::Debug for EnginePluginRegistry {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("EnginePluginRegistry").field("plugins", &self.names()).finish()
    }
}

impl EnginePluginRegistry {
    /// No plugins.
    pub fn new() -> EnginePluginRegistry {
        EnginePluginRegistry::default()
    }

    /// Registers a plugin (the .NET `Register`). Fails, and drops nothing, when a plugin of the
    /// same name is registered; the plugin is handed back in the error's place by
    /// [`try_register`](Self::try_register).
    pub fn register(&mut self, plugin: Box<dyn EnginePlugin>) -> Result<(), EngineError> {
        self.try_register(plugin).map_err(|p| EngineError::invalid(format!("A plugin named \"{}\" is already registered.", p.name())))
    }

    /// Registers a plugin, or hands it back when its name is taken.
    pub fn try_register(&mut self, plugin: Box<dyn EnginePlugin>) -> Result<(), Box<dyn EnginePlugin>> {
        if self.contains(plugin.name()) {
            return Err(plugin);
        }
        self.pending_removals.retain(|n| n != plugin.name());
        self.plugins.push(Registered { plugin, initialized: false });
        Ok(())
    }

    /// Takes a plugin out WITHOUT calling its `on_shutdown` (the free function [`unregister`]
    /// calls it). While a hook round runs, the removal is applied when the round ends and this
    /// returns `None`.
    pub fn unregister(&mut self, name: &str) -> Option<Box<dyn EnginePlugin>> {
        match self.plugins.iter().position(|r| r.plugin.name() == name) {
            Some(i) => Some(self.plugins.remove(i).plugin),
            None => {
                if self.stand_in && !self.pending_removals.iter().any(|n| n == name) {
                    self.pending_removals.push(name.to_string());
                }
                None
            }
        }
    }

    /// Whether a plugin of that name is registered.
    pub fn contains(&self, name: &str) -> bool {
        self.plugins.iter().any(|r| r.plugin.name() == name)
    }

    /// The names, in the order registered (the .NET `All`).
    pub fn names(&self) -> Vec<String> {
        self.plugins.iter().map(|r| r.plugin.name().to_string()).collect()
    }

    /// The number of plugins.
    pub fn len(&self) -> usize {
        self.plugins.len()
    }

    /// Whether there are none.
    pub fn is_empty(&self) -> bool {
        self.plugins.is_empty()
    }

    /// A plugin by name.
    pub fn get(&self, name: &str) -> Option<&dyn EnginePlugin> {
        self.plugins.iter().find(|r| r.plugin.name() == name).map(|r| &*r.plugin)
    }

    /// A plugin by name, for changing.
    pub fn get_mut(&mut self, name: &str) -> Option<&mut (dyn EnginePlugin + 'static)> {
        self.plugins.iter_mut().find(|r| r.plugin.name() == name).map(|r| &mut *r.plugin)
    }

    /// A plugin by name as its concrete type (to read or set its own state). Not in .NET.
    pub fn get_as<T: EnginePlugin>(&self, name: &str) -> Option<&T> {
        let plugin: &dyn Any = self.get(name)?;
        plugin.downcast_ref::<T>()
    }

    /// A plugin by name as its concrete type, for changing. Not in .NET.
    pub fn get_as_mut<T: EnginePlugin>(&mut self, name: &str) -> Option<&mut T> {
        let plugin: &mut dyn Any = self.get_mut(name)?;
        plugin.downcast_mut::<T>()
    }

    /// Whether a plugin's `on_initialize` has run.
    pub fn is_initialized(&self, name: &str) -> bool {
        self.plugins.iter().any(|r| r.plugin.name() == name && r.initialized)
    }
}

/// Calls every plugin's hook (the engine calls it). The registry is taken out of `m` while the
/// plugins run, so that each gets `&mut Managers`; a plugin not yet initialised gets its
/// `on_initialize` first.
pub fn run_hook(m: &mut Managers, hook: PluginHook, ctx: &CycleContext) {
    if m.plugins.is_empty() {
        return;
    }
    let stand_in = EnginePluginRegistry { stand_in: true, ..EnginePluginRegistry::default() };
    let mut registry = std::mem::replace(&mut m.plugins, stand_in);
    for entry in registry.plugins.iter_mut() {
        if !entry.initialized {
            entry.initialized = true;
            entry.plugin.on_initialize(m);
        }
        match hook {
            PluginHook::PreCycle => entry.plugin.on_pre_cycle(m, ctx),
            PluginHook::PreFrameRender => entry.plugin.on_pre_frame_render(m, ctx),
            PluginHook::PostFrameRender => entry.plugin.on_post_frame_render(m, ctx),
            PluginHook::PostCycle => entry.plugin.on_post_cycle(m, ctx),
        }
    }
    let during = std::mem::replace(&mut m.plugins, registry);
    let mut removed = Vec::new();
    for name in &during.pending_removals {
        if let Some(plugin) = m.plugins.unregister(name) {
            removed.push(plugin);
        }
    }
    for entry in during.plugins {
        if let Err(plugin) = m.plugins.try_register(entry.plugin) {
            crate::logging::warn(&format!("A plugin named \"{}\" was registered twice; the second was dropped.", plugin.name()));
        }
    }
    for mut plugin in removed {
        plugin.on_shutdown(m);
    }
}

/// Takes a plugin out of `m.plugins` and calls its `on_shutdown` (the .NET `Unregister`); returns
/// it. `None` when there is no such plugin.
pub fn unregister(m: &mut Managers, name: &str) -> Option<Box<dyn EnginePlugin>> {
    let mut plugin = m.plugins.unregister(name)?;
    plugin.on_shutdown(m);
    Some(plugin)
}

/// Takes every plugin out, in reverse order of registration, calling each one's `on_shutdown`.
pub fn shutdown_all(m: &mut Managers) {
    while let Some(entry) = m.plugins.plugins.pop() {
        let mut plugin = entry.plugin;
        plugin.on_shutdown(m);
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::value_bag::ValueKey;

    const CALLS: ValueKey<Vec<String>> = ValueKey::from_static("calls");

    fn note(m: &mut Managers, text: String) {
        let mut calls = m.values.get_or_default(&CALLS);
        calls.push(text);
        m.values.set(&CALLS, calls);
    }

    struct Recorder {
        name: String,
        pub counter: u32,
    }

    impl Recorder {
        fn boxed(name: &str) -> Box<dyn EnginePlugin> {
            Box::new(Recorder { name: name.to_string(), counter: 0 })
        }
    }

    impl EnginePlugin for Recorder {
        fn name(&self) -> &str {
            &self.name
        }
        fn version(&self) -> &str {
            "1.0"
        }
        fn on_initialize(&mut self, m: &mut Managers) {
            note(m, format!("{}:init", self.name));
        }
        fn on_pre_cycle(&mut self, m: &mut Managers, ctx: &CycleContext) {
            self.counter += 1;
            note(m, format!("{}:pre:{}", self.name, ctx.delta_seconds));
        }
        fn on_pre_frame_render(&mut self, m: &mut Managers, _ctx: &CycleContext) {
            note(m, format!("{}:pre-render", self.name));
        }
        fn on_post_frame_render(&mut self, m: &mut Managers, _ctx: &CycleContext) {
            note(m, format!("{}:post-render", self.name));
        }
        fn on_post_cycle(&mut self, m: &mut Managers, _ctx: &CycleContext) {
            note(m, format!("{}:post", self.name));
        }
        fn on_shutdown(&mut self, m: &mut Managers) {
            note(m, format!("{}:shutdown", self.name));
        }
    }

    /// Registers a second plugin and unregisters itself from inside a hook.
    struct Spawner;

    impl EnginePlugin for Spawner {
        fn name(&self) -> &str {
            "spawner"
        }
        fn on_post_cycle(&mut self, m: &mut Managers, _ctx: &CycleContext) {
            m.plugins.register(Recorder::boxed("child")).unwrap();
            assert!(m.plugins.unregister("spawner").is_none());
        }
        fn on_shutdown(&mut self, m: &mut Managers) {
            note(m, "spawner:shutdown".to_string());
        }
    }

    fn ctx() -> CycleContext {
        CycleContext { delta_seconds: 0.5, time: 1.0, frame_number: 1, step: None }
    }

    #[test]
    fn hooks_run_in_order_with_initialize_first() {
        let mut m = Managers::default();
        m.plugins.register(Recorder::boxed("a")).unwrap();
        m.plugins.register(Recorder::boxed("b")).unwrap();
        assert!(!m.plugins.is_initialized("a"));
        run_hook(&mut m, PluginHook::PreCycle, &ctx());
        run_hook(&mut m, PluginHook::PreFrameRender, &ctx());
        run_hook(&mut m, PluginHook::PostFrameRender, &ctx());
        run_hook(&mut m, PluginHook::PostCycle, &ctx());
        assert_eq!(
            m.values.get_or_default(&CALLS),
            [
                "a:init", "a:pre:0.5", "b:init", "b:pre:0.5", "a:pre-render", "b:pre-render", "a:post-render", "b:post-render",
                "a:post", "b:post"
            ]
        );
        assert!(m.plugins.is_initialized("b"));
        assert_eq!(m.plugins.get_as::<Recorder>("a").unwrap().counter, 1);
        assert_eq!(m.plugins.get("a").unwrap().version(), "1.0");
    }

    #[test]
    fn duplicate_names_are_refused() {
        let mut reg = EnginePluginRegistry::new();
        reg.register(Recorder::boxed("a")).unwrap();
        assert!(reg.register(Recorder::boxed("a")).is_err());
        assert!(reg.try_register(Recorder::boxed("a")).is_err());
        assert_eq!(reg.len(), 1);
        assert_eq!(format!("{reg:?}"), "EnginePluginRegistry { plugins: [\"a\"] }");
    }

    #[test]
    fn changes_made_inside_a_hook_apply_after_the_round() {
        let mut m = Managers::default();
        m.plugins.register(Box::new(Spawner)).unwrap();
        run_hook(&mut m, PluginHook::PostCycle, &ctx());
        assert_eq!(m.plugins.names(), ["child"]);
        assert_eq!(m.values.get_or_default(&CALLS), ["spawner:shutdown"]);
        run_hook(&mut m, PluginHook::PreCycle, &ctx());
        assert!(m.plugins.is_initialized("child"));
    }

    #[test]
    fn unregister_and_shutdown_all_call_on_shutdown() {
        let mut m = Managers::default();
        m.plugins.register(Recorder::boxed("a")).unwrap();
        m.plugins.register(Recorder::boxed("b")).unwrap();
        m.plugins.register(Recorder::boxed("c")).unwrap();
        assert!(unregister(&mut m, "b").is_some());
        assert!(unregister(&mut m, "b").is_none());
        shutdown_all(&mut m);
        assert!(m.plugins.is_empty());
        assert_eq!(m.values.get_or_default(&CALLS), ["b:shutdown", "c:shutdown", "a:shutdown"]);
        // Plain unregister outside a round records nothing.
        assert!(m.plugins.unregister("zzz").is_none());
        assert!(m.plugins.pending_removals.is_empty());
    }

    #[test]
    fn an_empty_registry_does_nothing() {
        let mut m = Managers::default();
        run_hook(&mut m, PluginHook::PreCycle, &ctx());
        assert!(m.values.is_empty());
    }

    #[test]
    fn public_api_round_trip_moves_plugin_state() {
        let mut m = Managers::default();
        m.plugins.register(Recorder::boxed("a")).unwrap();
        run_hook(&mut m, PluginHook::PreCycle, &ctx());
        run_hook(&mut m, PluginHook::PreCycle, &ctx());
        // Read the plugin's state and set it on a plugin in a fresh registry.
        let counter = m.plugins.get_as::<Recorder>("a").unwrap().counter;
        let mut fresh = Managers::default();
        fresh.plugins.register(Recorder::boxed("a")).unwrap();
        fresh.plugins.get_as_mut::<Recorder>("a").unwrap().counter = counter;
        assert_eq!(fresh.plugins.names(), m.plugins.names());
        assert_eq!(fresh.plugins.get_as::<Recorder>("a").unwrap().counter, 2);
        assert!(fresh.plugins.get_as::<Spawner>("a").is_none());
    }
}
