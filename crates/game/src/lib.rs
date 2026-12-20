//! Minigore 2: Zombies Remastered game crate.

pub mod app;
pub mod bosses;
pub mod challenges;
pub mod combat;
pub mod enemies;
pub mod i18n;
pub mod loot;
pub mod missions;
pub mod player;
pub mod progression;
pub mod roguelike;
pub mod save;
pub mod simulation;
pub mod story;
pub mod types;
pub mod ui;
pub mod vfx;
pub mod weapons;

pub use app::MinigoreApp;
pub use simulation::GameSimulation;
pub use story::CutsceneTriggerZone;
pub use types::*;
