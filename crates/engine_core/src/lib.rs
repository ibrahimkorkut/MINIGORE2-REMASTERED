//! Core engine runtime: timing, TOML configuration, tracing logging,
//! keyboard/mouse/gamepad input, and the winit 0.30 application loop.

pub mod application;
pub mod configuration;
pub mod game_loop;
pub mod input;
pub mod logging;
pub mod time;

pub use application::{run_app, AppRunnerConfig};
pub use configuration::{EngineConfig, GraphicsPreset, Language};
pub use game_loop::{run_headless_frames, EngineContext, GameApp};
pub use input::{GamepadState, InputState};
pub use logging::{init_logging, init_logging_with_filter};
pub use time::GameTime;
