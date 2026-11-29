//! Tiled map import: TMX maps and TSX tile sets read from a
//! [`crate::xml::XmlElement`] tree into a plain model ([`TiledMap`]), then imported into a scene
//! ([`TiledMap::import_into`]): one scene layer per tile layer, one tilesheet per tile set,
//! object layers handed back as DATA (nothing is spawned from them - a map says where the player
//! starts; only the game knows what a player is).
//!
//! FROM BYTES: [`TiledMap::from_bytes`] goes through the XML parser seam ([`crate::xml::parse_xml`],
//! the platform's XML reader);
//! [`TiledMap::from_bytes_with_parser`] takes a parser of the caller's, and [`TiledMap::from_xml`]
//! / [`TiledMap::from_xml_with`] a tree. An external tile set is asked for through a closure with
//! its `source` as written (bytes, or a tree): the engine never fetches.
//!
//! WHAT IS READ: every orientation (orthogonal, isometric, staggered, hexagonal) with its stagger
//! axis, index and hexagon side; finite and infinite (chunked) maps; tile sets embedded or
//! external, with spacing, margin, tile offset, per-tile types, properties, animations and
//! collision shapes; tile layers in CSV, base64 (uncompressed, or compressed with zlib, gzip or zstd) or XML
//! data, with flip flags;
//! object layers (rectangles, ellipses, points, polygons, polylines, text, tile objects); image
//! layers; groups (FLATTENED: a group's offset, opacity, visibility and parallax are folded into
//! its layers, and each layer keeps its group path); custom properties of every type.
//!
//! WHAT IS IMPORTED, onto the engine's seven coordinate systems:
//!
//! | Tiled | Engine layer | Cells |
//! | --- | --- | --- |
//! | orthogonal (also infinite) | `Orthogonal` | as in Tiled (an infinite map's layer starts at its top-left chunk) |
//! | isometric | `IsometricRhombic` | as in Tiled |
//! | staggered, axis y (odd or even) | `IsometricAxial` | remapped onto the axial basis (column `c - floor(r/2)`, or `c - ceil(r/2)` for even), the layer widened to hold them ([`engine_cell`]) |
//! | hexagonal, axis x | `HexAxialFlatTop` | as in Tiled (even stagger: one column to the right) |
//! | hexagonal, axis y | `HexAxialPointedTop` | as in Tiled (even stagger: one row down) |
//!
//! Layer opacity and tint go onto every tile's alpha and tint; flips that are rotations (90, 180,
//! 270) onto the tile's rotation; the `collision` property rule (or a selector) onto each cell's
//! collision type, recorded on the frame too; a tile's single rectangle collision shape onto its
//! collision box insets.
//!
//! WHAT IS REFUSED, with [`crate::EngineError::Unsupported`] naming the feature:
//!
//! - layer data compressed with anything but zlib, gzip or zstd (Tiled writes no other);
//! - staggered isometric maps staggered along x (the engine's axial isometric layers stagger rows);
//! - infinite maps other than orthogonal ones;
//! - hexagonal maps whose hexagon side is not half the tile (the engine's hexagon);
//! - a tile layer using an image-collection tile set (one image per tile).
//!
//! COMPRESSED LAYER DATA IS BOUNDED BY THE LAYER ([`decompress_layer_data`]): a layer of `n`
//! cells must decompress to exactly `4 * n` bytes (the cell count itself capped first, by
//! [`crate::scene::MAX_LAYER_CELLS`] and [`MAX_MAP_CELLS`]); the output is streamed with a hard
//! cap at that size, so a small stream that would expand to far more is refused as soon as it
//! passes it. A Zstandard frame whose declared content size differs, or whose window is larger
//! than both the layer and [`MAX_ZSTD_WINDOW_ALLOWANCE`], is refused from its header. Corrupt
//! or cut-short streams, failed checksums and bytes after the stream are
//! [`crate::EngineError::Format`] errors.
//!
//! WARNINGS, not failures ([`TiledMapImport::warnings`]): mirrored tiles (one flip alone, or all
//! three: imported unmirrored and listed), 120-degree hex rotations, differing horizontal and
//! vertical parallax, tiles of another size than the grid (they keep their size and stand on the
//! cell's bottom-centre - Tiled anchors orthogonal ones at the bottom-left), tile offsets, image
//! layers (data only), collision shapes other than one rectangle, stray tile ids, object
//! templates (not read). Animated tiles are imported showing their first frame and listed
//! ([`TiledMapImport::animated_tiles`]) for the game to attach animators.

mod compressed;
mod data;
mod import;
mod model;
mod parse;

pub use compressed::{decompress_layer_data, LayerCompression, MAX_ZSTD_WINDOW_ALLOWANCE};
pub use data::{
    base64_decode, decode_base64, decode_csv, TiledCell, FLAG_BITS, FLIPPED_DIAGONALLY, FLIPPED_HORIZONTALLY, FLIPPED_VERTICALLY,
    ROTATED_HEXAGONAL_120,
};
pub use import::{collision_from_properties, engine_cell, CollisionSelector, LayerFilter, TilesetTextureFn, TiledAnimatedTile, TiledMapImport, TiledMapImportOptions, TiledMirroredCell, TILES_REGION};
pub use model::*;
pub use parse::{parse_color, parse_properties, MAX_MAP_CELLS};

#[cfg(test)]
mod tests;
