//! Every typed id of the engine, in one place so that every module can name another module's
//! objects without depending on its code.
//!
//! Most ids are [`Handle`]s with a marker type (a sprite id cannot be passed where a layer id is
//! wanted). A few are plain newtypes because the renderer or the sound engine hands them out.

use crate::handle::Handle;

macro_rules! handle_id {
    ($(#[$doc:meta])* $alias:ident, $marker:ident) => {
        #[doc = concat!("The marker type of [`", stringify!($alias), "`] (never made; it only tells handles apart).")]
        #[derive(Debug)]
        pub enum $marker {}
        $(#[$doc])*
        pub type $alias = Handle<$marker>;
    };
}

handle_id!(
    /// A scene in the scene manager.
    SceneId, SceneMarker
);
handle_id!(
    /// A layer of a scene.
    LayerId, LayerMarker
);
handle_id!(
    /// A sprite in the sprite manager.
    SpriteId, SpriteMarker
);
handle_id!(
    /// A tilesheet in the tilesheet registry.
    TilesheetId, TilesheetMarker
);
handle_id!(
    /// A view of the view manager.
    ViewId, ViewMarker
);
handle_id!(
    /// A timer.
    TimerId, TimerMarker
);
handle_id!(
    /// A particle emitter.
    EmitterId, EmitterMarker
);
handle_id!(
    /// A light or a darkness overlay.
    LightId, LightMarker
);
handle_id!(
    /// A running display effect.
    EffectId, EffectMarker
);
handle_id!(
    /// A collider in a collider registry.
    ColliderId, ColliderMarker
);
handle_id!(
    /// An animator.
    AnimatorId, AnimatorMarker
);
handle_id!(
    /// A splash overlay or health bar.
    ComponentId, ComponentMarker
);

/// One tile of a layer: the layer and the cell (column, row).
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub struct TileRef {
    /// The layer.
    pub layer: LayerId,
    /// The column.
    pub column: i32,
    /// The row.
    pub row: i32,
}

/// One frame (tile picture) of a tilesheet: the sheet, the region's index in the sheet, and the
/// frame's column and row inside the region. Tiles and sprites store this, not the picture.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub struct FrameRef {
    /// The tilesheet.
    pub tilesheet: TilesheetId,
    /// The region's index in the tilesheet (0 = the default region).
    pub region: u32,
    /// The frame's column in the region.
    pub x: u32,
    /// The frame's row in the region.
    pub y: u32,
}

/// A texture slot of the renderer (see [`crate::draw::TextureRegistry`]): the engine knows its
/// size, the browser module holds the GPU texture.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub struct TextureId(pub u32);

/// A render target (a texture drawn INTO, for lighting and compositing), made by
/// [`crate::draw::TextureRegistry::create_render_target`].
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub struct RenderTargetId(pub u32);

/// A font, by the name the game registered its bytes under with the canvas crate's text
/// facility (the .NET engine's FontManager key).
#[derive(Clone, Debug, PartialEq, Eq, Hash, PartialOrd, Ord, Default)]
pub struct FontKey(pub String);

impl FontKey {
    /// A font key from a name.
    pub fn new(name: impl Into<String>) -> FontKey {
        FontKey(name.into())
    }

    /// The name.
    pub fn as_str(&self) -> &str {
        &self.0
    }
}

impl From<&str> for FontKey {
    fn from(name: &str) -> FontKey {
        FontKey::new(name)
    }
}

/// One playing sound or stream, as the sound output (see [`crate::audio::output::SoundOutput`])
/// numbers them.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub struct SoundInstanceId(pub u64);

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn ids_of_different_kinds_are_different_types() {
        let sprite: SpriteId = Handle::from_parts(1, 0);
        let layer: LayerId = Handle::from_parts(1, 0);
        assert_eq!(sprite.index(), layer.index());
        let frame = FrameRef { tilesheet: Handle::from_parts(0, 0), region: 0, x: 1, y: 2 };
        assert_eq!(frame.x, 1);
        let tile = TileRef { layer, column: 3, row: 4 };
        assert_eq!(tile.row, 4);
    }

    #[test]
    fn font_keys() {
        let k: FontKey = "ui".into();
        assert_eq!(k.as_str(), "ui");
        assert_eq!(FontKey::new(String::from("ui")), k);
    }
}
