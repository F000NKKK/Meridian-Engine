#![doc = include_str!("../spatial-recipes.md")]
//! Single application-facing entry point for Meridian-Engine.
//! Layer: interface; bounded context: runtime (`craftbook.toml`, docs/context-map.md).
//! **Applications depend on this crate alone.** Everything an app needs
//! (spatial math, physics, graphics, the windowed-app loop, audio, asset
//! decoding, `runtime-app`'s own [`Runtime`]) is re-exported from here;
//! nothing in `examples/` reaches into the composed crates, and this crate
//! may depend on drivers `runtime-app` may not. Notes: docs/notes/meridian-sdk.md.
#![forbid(unsafe_code)]
mod any_image_decoder;
mod asset_loader;
pub mod assets;
pub mod content;
pub mod dsl;
mod editor_renderer;
mod fly_controls;
mod headless;
mod model_files;
mod model_loading;
mod overlay_builder;
pub mod persistence;
pub mod render;
mod runtime;
pub mod scene;
mod surface;

pub use any_image_decoder::AnyImageDecoder;
pub use asset_loader::{asset_loader, default_asset_loader, load_image};
pub use assets::{
    AssetCache, AudioTrack, load_audio_track, load_audio_track_with, load_image_asset,
};
pub use dsl::dsl_core;
pub use editor_renderer::*;
pub use fly_controls::fly_controls;
pub use render::{RenderStage, compose_frame, compose_frame_with_viewports, render_frame};
pub use runtime::parallel_runtime;
pub use scene::GraphicsSession;
pub use surface::*;
