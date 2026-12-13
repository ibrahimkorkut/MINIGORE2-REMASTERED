//! Keyboard, mouse, and gamepad (`gilrs`) input state tracking.

use gilrs::{Axis, Button as GamepadButton, EventType, Gilrs};
use glam::Vec2;
use std::collections::HashSet;
use std::sync::Mutex;
use winit::event::{ElementState, MouseButton, MouseScrollDelta, WindowEvent};
use winit::keyboard::{KeyCode, PhysicalKey};

const STICK_DEADZONE: f32 = 0.15;

/// Snapshot of the primary connected gamepad state.
#[derive(Debug, Clone, Default)]
pub struct GamepadState {
    pub connected: bool,
    pub left_stick: Vec2,
    pub right_stick: Vec2,
    pub left_trigger: f32,
    pub right_trigger: f32,
    pub pressed_buttons: HashSet<GamepadButton>,
    pub just_pressed_buttons: HashSet<GamepadButton>,
    pub just_released_buttons: HashSet<GamepadButton>,
}

impl GamepadState {
    /// Applies radial deadzone and clamps stick magnitude to 1.0.
    fn apply_deadzone(raw: Vec2) -> Vec2 {
        let len = raw.length();
        if len < STICK_DEADZONE {
            Vec2::ZERO
        } else {
            let scaled = ((len - STICK_DEADZONE) / (1.0 - STICK_DEADZONE)).min(1.0);
            (raw / len) * scaled
        }
    }

    pub fn is_button_pressed(&self, button: GamepadButton) -> bool {
        self.pressed_buttons.contains(&button)
    }

    pub fn is_button_just_pressed(&self, button: GamepadButton) -> bool {
        self.just_pressed_buttons.contains(&button)
    }

    pub fn is_button_just_released(&self, button: GamepadButton) -> bool {
        self.just_released_buttons.contains(&button)
    }
}

/// Unified per-frame input state for keyboard, mouse, and gamepad.
pub struct InputState {
    pressed_keys: HashSet<KeyCode>,
    just_pressed_keys: HashSet<KeyCode>,
    just_released_keys: HashSet<KeyCode>,
    pressed_mouse: HashSet<MouseButton>,
    just_pressed_mouse: HashSet<MouseButton>,
    just_released_mouse: HashSet<MouseButton>,
    cursor_pos: Vec2,
    cursor_delta: Vec2,
    cursor_ndc: Vec2,
    scroll_delta: Vec2,
    window_size: (u32, u32),
    gilrs: Mutex<Option<Gilrs>>,
    active_gamepad: Option<gilrs::GamepadId>,
    pub gamepad: GamepadState,
}

impl std::fmt::Debug for InputState {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("InputState")
            .field("pressed_keys", &self.pressed_keys)
            .field("pressed_mouse", &self.pressed_mouse)
            .field("cursor_pos", &self.cursor_pos)
            .field("cursor_ndc", &self.cursor_ndc)
            .field("scroll_delta", &self.scroll_delta)
            .field("window_size", &self.window_size)
            .field("gamepad", &self.gamepad)
            .finish()
    }
}

impl Default for InputState {
    fn default() -> Self {
        Self::new(1280, 720)
    }
}

impl InputState {
    /// Creates an `InputState` and initializes `gilrs` with graceful fallback.
    pub fn new(window_width: u32, window_height: u32) -> Self {
        let gilrs = match Gilrs::new() {
            Ok(g) => Some(g),
            Err(err) => {
                tracing::warn!("Gamepad subsystem unavailable, falling back to KBM only: {err}");
                None
            }
        };

        let mut state = Self {
            pressed_keys: HashSet::new(),
            just_pressed_keys: HashSet::new(),
            just_released_keys: HashSet::new(),
            pressed_mouse: HashSet::new(),
            just_pressed_mouse: HashSet::new(),
            just_released_mouse: HashSet::new(),
            cursor_pos: Vec2::ZERO,
            cursor_delta: Vec2::ZERO,
            cursor_ndc: Vec2::ZERO,
            scroll_delta: Vec2::ZERO,
            window_size: (window_width.max(1), window_height.max(1)),
            gilrs: Mutex::new(gilrs),
            active_gamepad: None,
            gamepad: GamepadState::default(),
        };
        state.poll_gamepad();
        state
    }

    /// Creates an `InputState` without initializing OS gamepad handles (for unit tests).
    pub fn new_without_gamepad(window_width: u32, window_height: u32) -> Self {
        Self {
            pressed_keys: HashSet::new(),
            just_pressed_keys: HashSet::new(),
            just_released_keys: HashSet::new(),
            pressed_mouse: HashSet::new(),
            just_pressed_mouse: HashSet::new(),
            just_released_mouse: HashSet::new(),
            cursor_pos: Vec2::ZERO,
            cursor_delta: Vec2::ZERO,
            cursor_ndc: Vec2::ZERO,
            scroll_delta: Vec2::ZERO,
            window_size: (window_width.max(1), window_height.max(1)),
            gilrs: Mutex::new(None),
            active_gamepad: None,
            gamepad: GamepadState::default(),
        }
    }

    /// Clears single-frame transient state (`just_pressed`, `just_released`, deltas).
    /// Call at the end of each frame after all systems have read input.
    pub fn begin_frame(&mut self) {
        self.just_pressed_keys.clear();
        self.just_released_keys.clear();
        self.just_pressed_mouse.clear();
        self.just_released_mouse.clear();
        self.gamepad.just_pressed_buttons.clear();
        self.gamepad.just_released_buttons.clear();
        self.cursor_delta = Vec2::ZERO;
        self.scroll_delta = Vec2::ZERO;
    }

    /// Updates cached window dimensions used for NDC cursor mapping.
    pub fn set_window_size(&mut self, width: u32, height: u32) {
        self.window_size = (width.max(1), height.max(1));
        self.recompute_ndc();
    }

    /// Processes a `winit` `WindowEvent`.
    pub fn handle_window_event(&mut self, event: &WindowEvent) {
        match event {
            WindowEvent::KeyboardInput { event, .. } => {
                if let PhysicalKey::Code(code) = event.physical_key {
                    self.inject_key_event(code, event.state);
                }
            }
            WindowEvent::MouseInput { state, button, .. } => {
                self.inject_mouse_button(*button, *state);
            }
            WindowEvent::CursorMoved { position, .. } => {
                self.inject_cursor_position(Vec2::new(position.x as f32, position.y as f32));
            }
            WindowEvent::MouseWheel { delta, .. } => {
                let d = match delta {
                    MouseScrollDelta::LineDelta(x, y) => Vec2::new(*x, *y),
                    MouseScrollDelta::PixelDelta(pos) => {
                        Vec2::new(pos.x as f32 / 32.0, pos.y as f32 / 32.0)
                    }
                };
                self.scroll_delta += d;
            }
            WindowEvent::Resized(size) => {
                self.set_window_size(size.width, size.height);
            }
            WindowEvent::Focused(false) => {
                self.pressed_keys.clear();
                self.pressed_mouse.clear();
            }
            _ => {}
        }
    }

    /// Injects a key state transition directly (useful for testing or synthetic input).
    pub fn inject_key_event(&mut self, key: KeyCode, state: ElementState) {
        match state {
            ElementState::Pressed => {
                if self.pressed_keys.insert(key) {
                    self.just_pressed_keys.insert(key);
                }
            }
            ElementState::Released => {
                if self.pressed_keys.remove(&key) {
                    self.just_released_keys.insert(key);
                }
            }
        }
    }

    /// Injects a mouse button transition directly.
    pub fn inject_mouse_button(&mut self, button: MouseButton, state: ElementState) {
        match state {
            ElementState::Pressed => {
                if self.pressed_mouse.insert(button) {
                    self.just_pressed_mouse.insert(button);
                }
            }
            ElementState::Released => {
                if self.pressed_mouse.remove(&button) {
                    self.just_released_mouse.insert(button);
                }
            }
        }
    }

    /// Injects a screen-space cursor position in pixels and updates NDC coordinates.
    pub fn inject_cursor_position(&mut self, pos: Vec2) {
        self.cursor_delta += pos - self.cursor_pos;
        self.cursor_pos = pos;
        self.recompute_ndc();
    }

    /// Polls `gilrs` events and refreshes stick/trigger values.
    pub fn poll_gamepad(&mut self) {
        let Ok(mut guard) = self.gilrs.lock() else {
            return;
        };
        let Some(gilrs) = guard.as_mut() else {
            return;
        };

        while let Some(event) = gilrs.next_event() {
            match event.event {
                EventType::Connected => {
                    if self.active_gamepad.is_none() {
                        self.active_gamepad = Some(event.id);
                    }
                }
                EventType::Disconnected => {
                    if self.active_gamepad == Some(event.id) {
                        self.active_gamepad = None;
                        self.gamepad = GamepadState::default();
                    }
                }
                EventType::ButtonPressed(button, _) => {
                    self.active_gamepad.get_or_insert(event.id);
                    if self.active_gamepad == Some(event.id) {
                        if self.gamepad.pressed_buttons.insert(button) {
                            self.gamepad.just_pressed_buttons.insert(button);
                        }
                    }
                }
                EventType::ButtonReleased(button, _) => {
                    if self.active_gamepad == Some(event.id) {
                        if self.gamepad.pressed_buttons.remove(&button) {
                            self.gamepad.just_released_buttons.insert(button);
                        }
                    }
                }
                _ => {}
            }
        }

        if self.active_gamepad.is_none() {
            self.active_gamepad = gilrs
                .gamepads()
                .find(|(_, gp)| gp.is_connected())
                .map(|(id, _)| id);
        }

        if let Some(id) = self.active_gamepad {
            let gp = gilrs.gamepad(id);
            self.gamepad.connected = gp.is_connected();
            if gp.is_connected() {
                let raw_left = Vec2::new(
                    gp.value(Axis::LeftStickX),
                    gp.value(Axis::LeftStickY),
                );
                let raw_right = Vec2::new(
                    gp.value(Axis::RightStickX),
                    gp.value(Axis::RightStickY),
                );
                self.gamepad.left_stick = GamepadState::apply_deadzone(raw_left);
                self.gamepad.right_stick = GamepadState::apply_deadzone(raw_right);
                self.gamepad.left_trigger = gp
                    .button_data(GamepadButton::LeftTrigger2)
                    .map(|d| d.value())
                    .unwrap_or(0.0)
                    .clamp(0.0, 1.0);
                self.gamepad.right_trigger = gp
                    .button_data(GamepadButton::RightTrigger2)
                    .map(|d| d.value())
                    .unwrap_or(0.0)
                    .clamp(0.0, 1.0);
            }
        } else {
            self.gamepad.connected = false;
        }
    }

    fn recompute_ndc(&mut self) {
        let w = self.window_size.0 as f32;
        let h = self.window_size.1 as f32;
        let x = ((self.cursor_pos.x / w) * 2.0 - 1.0).clamp(-1.0, 1.0);
        let y = (1.0 - (self.cursor_pos.y / h) * 2.0).clamp(-1.0, 1.0);
        self.cursor_ndc = Vec2::new(x, y);
    }

    pub fn is_key_pressed(&self, key: KeyCode) -> bool {
        self.pressed_keys.contains(&key)
    }

    pub fn is_key_just_pressed(&self, key: KeyCode) -> bool {
        self.just_pressed_keys.contains(&key)
    }

    pub fn is_key_just_released(&self, key: KeyCode) -> bool {
        self.just_released_keys.contains(&key)
    }

    pub fn is_mouse_pressed(&self, button: MouseButton) -> bool {
        self.pressed_mouse.contains(&button)
    }

    pub fn is_mouse_just_pressed(&self, button: MouseButton) -> bool {
        self.just_pressed_mouse.contains(&button)
    }

    pub fn is_mouse_just_released(&self, button: MouseButton) -> bool {
        self.just_released_mouse.contains(&button)
    }

    pub fn cursor_pos(&self) -> Vec2 {
        self.cursor_pos
    }

    pub fn cursor_delta(&self) -> Vec2 {
        self.cursor_delta
    }

    /// Cursor position in normalized device coordinates `[-1.0, 1.0]` (`+Y` up).
    pub fn cursor_ndc(&self) -> Vec2 {
        self.cursor_ndc
    }

    pub fn scroll_delta(&self) -> Vec2 {
        self.scroll_delta
    }

    pub fn window_size(&self) -> (u32, u32) {
        self.window_size
    }

    /// Returns normalized 2D movement vector combining WASD/Arrow keys and gamepad left stick.
    pub fn movement_axis(&self) -> Vec2 {
        let mut axis = Vec2::ZERO;
        if self.is_key_pressed(KeyCode::KeyD) || self.is_key_pressed(KeyCode::ArrowRight) {
            axis.x += 1.0;
        }
        if self.is_key_pressed(KeyCode::KeyA) || self.is_key_pressed(KeyCode::ArrowLeft) {
            axis.x -= 1.0;
        }
        if self.is_key_pressed(KeyCode::KeyW) || self.is_key_pressed(KeyCode::ArrowUp) {
            axis.y += 1.0;
        }
        if self.is_key_pressed(KeyCode::KeyS) || self.is_key_pressed(KeyCode::ArrowDown) {
            axis.y -= 1.0;
        }
        axis += self.gamepad.left_stick;
        if axis.length_squared() > 1.0 {
            axis = axis.normalize();
        }
        axis
    }

    /// Returns gamepad right stick aim vector if outside deadzone.
    pub fn gamepad_aim_axis(&self) -> Option<Vec2> {
        if self.gamepad.right_stick.length_squared() > 0.0 {
            Some(self.gamepad.right_stick)
        } else {
            None
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn key_and_mouse_transitions() {
        let mut input = InputState::new_without_gamepad(1000, 500);
        input.inject_key_event(KeyCode::KeyW, ElementState::Pressed);
        assert!(input.is_key_pressed(KeyCode::KeyW));
        assert!(input.is_key_just_pressed(KeyCode::KeyW));

        input.begin_frame();
        assert!(input.is_key_pressed(KeyCode::KeyW));
        assert!(!input.is_key_just_pressed(KeyCode::KeyW));

        input.inject_key_event(KeyCode::KeyW, ElementState::Released);
        assert!(!input.is_key_pressed(KeyCode::KeyW));
        assert!(input.is_key_just_released(KeyCode::KeyW));

        input.inject_mouse_button(MouseButton::Left, ElementState::Pressed);
        assert!(input.is_mouse_pressed(MouseButton::Left));
        assert!(input.is_mouse_just_pressed(MouseButton::Left));
    }

    #[test]
    fn cursor_ndc_and_movement_axis() {
        let mut input = InputState::new_without_gamepad(1000, 500);
        input.inject_cursor_position(Vec2::new(500.0, 250.0));
        assert!(input.cursor_ndc().length() < 1e-5);

        input.inject_cursor_position(Vec2::new(0.0, 0.0));
        assert!((input.cursor_ndc() - Vec2::new(-1.0, 1.0)).length() < 1e-5);

        input.inject_key_event(KeyCode::KeyW, ElementState::Pressed);
        input.inject_key_event(KeyCode::KeyD, ElementState::Pressed);
        let mv = input.movement_axis();
        assert!((mv.length() - 1.0).abs() < 1e-5);
    }

    #[test]
    fn gamepad_deadzone_filters_noise() {
        assert_eq!(GamepadState::apply_deadzone(Vec2::new(0.05, -0.05)), Vec2::ZERO);
        let full = GamepadState::apply_deadzone(Vec2::new(1.0, 0.0));
        assert!((full.x - 1.0).abs() < 1e-5);
    }
}
