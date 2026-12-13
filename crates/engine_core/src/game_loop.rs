//! Core game loop abstractions (`EngineContext`, `GameApp`) and headless runner.

use crate::configuration::EngineConfig;
use crate::input::InputState;
use crate::time::GameTime;
use std::sync::Arc;
use winit::event::WindowEvent;
use winit::window::Window;

/// Shared mutable engine state passed to `GameApp` callbacks.
pub struct EngineContext {
    pub time: GameTime,
    pub input: InputState,
    pub config: EngineConfig,
    pub window: Option<Arc<Window>>,
    pub should_exit: bool,
    pub window_resized: Option<(u32, u32)>,
}

impl EngineContext {
    /// Creates a context from configuration; `window` is attached by the runner.
    pub fn new(config: EngineConfig) -> Self {
        let input = InputState::new(config.window_width, config.window_height);
        Self {
            time: GameTime::new(),
            input,
            config,
            window: None,
            should_exit: false,
            window_resized: None,
        }
    }

    /// Creates a headless context without OS gamepad polling (deterministic for tests).
    pub fn new_headless(config: EngineConfig) -> Self {
        let input = InputState::new_without_gamepad(config.window_width, config.window_height);
        Self {
            time: GameTime::new(),
            input,
            config,
            window: None,
            should_exit: false,
            window_resized: None,
        }
    }

    /// Signals the application loop to exit cleanly after the current frame.
    pub fn request_exit(&mut self) {
        self.should_exit = true;
    }

    /// Returns the attached `winit` window if running with a display surface.
    pub fn window(&self) -> Option<&Arc<Window>> {
        self.window.as_ref()
    }

    /// Returns the current surface size `(width, height)`.
    pub fn surface_size(&self) -> (u32, u32) {
        self.input.window_size()
    }
}

/// Lifecycle trait implemented by games built on `engine_core`.
pub trait GameApp {
    /// Called once after the window (if any) and engine context are initialized.
    fn on_init(&mut self, ctx: &mut EngineContext) -> anyhow::Result<()>;

    /// Called zero or more times per frame at the fixed 60 Hz simulation rate.
    fn on_fixed_update(&mut self, ctx: &mut EngineContext);

    /// Called once per frame after fixed updates.
    fn on_update(&mut self, ctx: &mut EngineContext);

    /// Called once per frame to render HUD/debug UI overlays.
    fn on_render_ui(&mut self, _ctx: &mut EngineContext) {}

    /// Optional hook for raw `winit` window events (e.g., `egui-winit`).
    /// Return `true` if the event was consumed and should not alter game input.
    fn on_window_event(
        &mut self,
        _ctx: &mut EngineContext,
        _window: &Window,
        _event: &WindowEvent,
    ) -> bool {
        false
    }

    /// Called when the window framebuffer is resized.
    fn on_resize(&mut self, _ctx: &mut EngineContext, _width: u32, _height: u32) {}

    /// Called once right before the engine exits.
    fn on_shutdown(&mut self, _ctx: &mut EngineContext) {}
}

/// Executes `frames` frames headlessly without creating an OS window.
/// Useful for automated smoke tests and deterministic simulation tests.
pub fn run_headless_frames<A: GameApp>(
    app: &mut A,
    config: EngineConfig,
    frames: u32,
    frame_dt: f32,
) -> anyhow::Result<u64> {
    let mut ctx = EngineContext::new_headless(config);
    app.on_init(&mut ctx)?;

    for _ in 0..frames {
        if ctx.should_exit {
            break;
        }
        ctx.time.advance(frame_dt);
        while ctx.time.consume_fixed_step() {
            app.on_fixed_update(&mut ctx);
        }
        app.on_update(&mut ctx);
        app.on_render_ui(&mut ctx);
        ctx.input.begin_frame();
    }

    app.on_shutdown(&mut ctx);
    Ok(ctx.time.frame_count)
}

#[cfg(test)]
mod tests {
    use super::*;

    struct TestApp {
        inited: bool,
        fixed_ticks: u32,
        updates: u32,
        ui_renders: u32,
        shutdown: bool,
    }

    impl GameApp for TestApp {
        fn on_init(&mut self, _ctx: &mut EngineContext) -> anyhow::Result<()> {
            self.inited = true;
            Ok(())
        }
        fn on_fixed_update(&mut self, _ctx: &mut EngineContext) {
            self.fixed_ticks += 1;
        }
        fn on_update(&mut self, _ctx: &mut EngineContext) {
            self.updates += 1;
        }
        fn on_render_ui(&mut self, _ctx: &mut EngineContext) {
            self.ui_renders += 1;
        }
        fn on_shutdown(&mut self, _ctx: &mut EngineContext) {
            self.shutdown = true;
        }
    }

    #[test]
    fn headless_runner_executes_lifecycle() {
        let mut app = TestApp {
            inited: false,
            fixed_ticks: 0,
            updates: 0,
            ui_renders: 0,
            shutdown: false,
        };
        let frames = run_headless_frames(&mut app, EngineConfig::default(), 10, 1.0 / 30.0)
            .expect("headless run");
        assert_eq!(frames, 10);
        assert!(app.inited);
        assert_eq!(app.updates, 10);
        assert_eq!(app.ui_renders, 10);
        assert_eq!(app.fixed_ticks, 20);
        assert!(app.shutdown);
    }
}
