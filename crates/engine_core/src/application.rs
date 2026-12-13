//! `winit 0.30` `ApplicationHandler` runner with optional smoke-test frame limit.

use crate::configuration::EngineConfig;
use crate::game_loop::{EngineContext, GameApp};
use std::sync::Arc;
use std::time::Instant;
use winit::application::ApplicationHandler;
use winit::dpi::LogicalSize;
use winit::event::WindowEvent;
use winit::event_loop::{ActiveEventLoop, ControlFlow, EventLoop};
use winit::window::{Fullscreen, Window, WindowId};

/// Options configuring the OS window and runner lifecycle.
#[derive(Debug, Clone)]
pub struct AppRunnerConfig {
    pub title: String,
    /// When `Some(n)`, exits cleanly after executing `n` rendered frames.
    pub smoke_test_frames: Option<u32>,
}

impl Default for AppRunnerConfig {
    fn default() -> Self {
        Self {
            title: "Minigore 2: Zombies Remastered".to_string(),
            smoke_test_frames: None,
        }
    }
}

struct WinitRunner<A: GameApp> {
    app: A,
    ctx: EngineContext,
    runner_cfg: AppRunnerConfig,
    last_frame_instant: Option<Instant>,
    initialized: bool,
    shut_down: bool,
    init_error: Option<anyhow::Error>,
}

impl<A: GameApp> WinitRunner<A> {
    fn new(app: A, config: EngineConfig, runner_cfg: AppRunnerConfig) -> Self {
        Self {
            app,
            ctx: EngineContext::new(config),
            runner_cfg,
            last_frame_instant: None,
            initialized: false,
            shut_down: false,
            init_error: None,
        }
    }

    fn shutdown_once(&mut self) {
        if !self.shut_down {
            self.shut_down = true;
            self.app.on_shutdown(&mut self.ctx);
        }
    }
}

impl<A: GameApp> ApplicationHandler for WinitRunner<A> {
    fn resumed(&mut self, event_loop: &ActiveEventLoop) {
        if self.initialized {
            return;
        }

        let mut attrs = Window::default_attributes()
            .with_title(self.runner_cfg.title.clone())
            .with_inner_size(LogicalSize::new(
                self.ctx.config.window_width,
                self.ctx.config.window_height,
            ));

        if self.ctx.config.fullscreen {
            attrs = attrs.with_fullscreen(Some(Fullscreen::Borderless(None)));
        }

        match event_loop.create_window(attrs) {
            Ok(window) => {
                let window = Arc::new(window);
                let size = window.inner_size();
                self.ctx
                    .input
                    .set_window_size(size.width.max(1), size.height.max(1));
                self.ctx.window = Some(window.clone());

                if let Err(err) = self.app.on_init(&mut self.ctx) {
                    self.init_error = Some(err);
                    event_loop.exit();
                    return;
                }
                self.initialized = true;
                self.last_frame_instant = Some(Instant::now());
                window.request_redraw();
            }
            Err(err) => {
                self.init_error = Some(anyhow::anyhow!("Failed to create window: {err}"));
                event_loop.exit();
            }
        }
    }

    fn window_event(
        &mut self,
        event_loop: &ActiveEventLoop,
        _window_id: WindowId,
        event: WindowEvent,
    ) {
        if let Some(window) = self.ctx.window.clone() {
            let consumed = self.app.on_window_event(&mut self.ctx, &window, &event);
            if !consumed {
                self.ctx.input.handle_window_event(&event);
            }
        } else {
            self.ctx.input.handle_window_event(&event);
        }

        match event {
            WindowEvent::CloseRequested => {
                self.shutdown_once();
                event_loop.exit();
            }
            WindowEvent::Resized(new_size) => {
                let w = new_size.width.max(1);
                let h = new_size.height.max(1);
                self.ctx.window_resized = Some((w, h));
                self.ctx.input.set_window_size(w, h);
                self.app.on_resize(&mut self.ctx, w, h);
            }
            WindowEvent::RedrawRequested => {
                if !self.initialized || self.shut_down {
                    return;
                }

                let now = Instant::now();
                let raw_dt = self
                    .last_frame_instant
                    .map(|prev| (now - prev).as_secs_f32())
                    .unwrap_or(1.0 / 60.0);
                self.last_frame_instant = Some(now);

                self.ctx.time.advance(raw_dt);
                self.ctx.input.poll_gamepad();

                while self.ctx.time.consume_fixed_step() {
                    self.app.on_fixed_update(&mut self.ctx);
                }

                self.app.on_update(&mut self.ctx);
                self.app.on_render_ui(&mut self.ctx);
                self.ctx.input.begin_frame();
                self.ctx.window_resized = None;

                let reached_smoke_limit = self
                    .runner_cfg
                    .smoke_test_frames
                    .is_some_and(|limit| self.ctx.time.frame_count >= u64::from(limit));

                if self.ctx.should_exit || reached_smoke_limit {
                    self.shutdown_once();
                    event_loop.exit();
                } else if let Some(window) = &self.ctx.window {
                    window.request_redraw();
                }
            }
            _ => {}
        }
    }

    fn about_to_wait(&mut self, _event_loop: &ActiveEventLoop) {
        if self.initialized && !self.shut_down {
            if let Some(window) = &self.ctx.window {
                window.request_redraw();
            }
        }
    }
}

/// Runs a `GameApp` on a `winit 0.30` event loop until closed or `smoke_test_frames` completes.
pub fn run_app<A: GameApp>(
    app: A,
    config: EngineConfig,
    runner_cfg: AppRunnerConfig,
) -> anyhow::Result<()> {
    let event_loop = EventLoop::new()?;
    event_loop.set_control_flow(ControlFlow::Poll);
    let mut handler = WinitRunner::new(app, config, runner_cfg);
    event_loop.run_app(&mut handler)?;
    if let Some(err) = handler.init_error.take() {
        return Err(err);
    }
    Ok(())
}
