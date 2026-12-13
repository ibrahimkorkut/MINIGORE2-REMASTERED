//! Stylized dark-action egui HUD, menus, shop, tactical radar minimap, and F3 debug profiler.

use crate::progression::UpgradeKind;
use crate::simulation::GameSimulation;
use crate::types::{CharacterId, GameScreen, LootKind, WeaponId};
use egui::{
    Align2, Color32, FontId, Frame, Margin, Pos2, Rect, RichText, Rounding, Sense, Stroke, Ui,
    Vec2 as EguiVec2,
};
use engine_core::EngineConfig;
use engine_scene::{biome_config, BiomeId};

pub const COLOR_BG_OBSIDIAN: Color32 = Color32::from_rgb(14, 15, 20);
pub const COLOR_PANEL_CHARCOAL: Color32 = Color32::from_rgb(22, 24, 32);
pub const COLOR_WIDGET_BASE: Color32 = Color32::from_rgb(32, 35, 46);
pub const COLOR_WIDGET_HOVER: Color32 = Color32::from_rgb(46, 50, 65);
pub const COLOR_CRIMSON: Color32 = Color32::from_rgb(220, 40, 50); // #DC2832
pub const COLOR_CRIMSON_DARK: Color32 = Color32::from_rgb(120, 22, 28);
pub const COLOR_GOLD: Color32 = Color32::from_rgb(245, 184, 46); // #F5B82E
pub const COLOR_ARMOR_BLUE: Color32 = Color32::from_rgb(66, 152, 224);
pub const COLOR_CLOVER_GREEN: Color32 = Color32::from_rgb(72, 214, 112);
pub const COLOR_TEXT_PRIMARY: Color32 = Color32::from_rgb(238, 240, 246);
pub const COLOR_TEXT_MUTED: Color32 = Color32::from_rgb(156, 162, 180);
pub const COLOR_BORDER: Color32 = Color32::from_rgb(58, 63, 80);

/// Per-frame telemetry displayed in the `F3` Debug Profiler window.
#[derive(Debug, Clone, Default)]
pub struct DebugHudStats {
    pub fps: f32,
    pub frame_time_ms: f32,
    pub entity_count: usize,
    pub enemy_count: usize,
    pub draw_calls: u32,
    pub triangle_count: u32,
    pub memory_mb: f64,
    pub gpu_name: String,
    pub gpu_backend: String,
}

/// High-level screen/run command requested by UI interaction.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum UiCommand {
    #[default]
    None,
    StartNewRun,
    ContinueRun,
    Resume,
    RestartRun,
    AbandonToMenu,
    Exit,
}

/// Frame UI output returned by `draw_ui`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct UiAction {
    pub command: UiCommand,
    pub play_click: bool,
    pub save_profile: bool,
    pub apply_settings: bool,
}

/// Applies the dark-action crimson/amber/obsidian visual theme to `egui::Context`.
pub fn apply_theme(ctx: &egui::Context) {
    let mut style = (*ctx.style()).clone();
    style.spacing.item_spacing = EguiVec2::new(10.0, 8.0);
    style.spacing.button_padding = EguiVec2::new(16.0, 10.0);
    style.spacing.window_margin = Margin::same(16.0);

    let rounding = Rounding::same(6.0);
    let mut visuals = egui::Visuals::dark();
    visuals.window_fill = COLOR_PANEL_CHARCOAL;
    visuals.panel_fill = COLOR_BG_OBSIDIAN;
    visuals.faint_bg_color = Color32::from_rgb(26, 28, 38);
    visuals.extreme_bg_color = Color32::from_rgb(10, 11, 15);
    visuals.window_rounding = Rounding::same(8.0);
    visuals.window_stroke = Stroke::new(1.5_f32, COLOR_CRIMSON_DARK);
    visuals.selection.bg_fill = COLOR_CRIMSON;
    visuals.selection.stroke = Stroke::new(1.0_f32, COLOR_GOLD);
    visuals.override_text_color = Some(COLOR_TEXT_PRIMARY);

    visuals.widgets.noninteractive.bg_fill = COLOR_PANEL_CHARCOAL;
    visuals.widgets.noninteractive.bg_stroke = Stroke::new(1.0_f32, COLOR_BORDER);
    visuals.widgets.noninteractive.rounding = rounding;

    visuals.widgets.inactive.bg_fill = COLOR_WIDGET_BASE;
    visuals.widgets.inactive.weak_bg_fill = COLOR_WIDGET_BASE;
    visuals.widgets.inactive.bg_stroke = Stroke::new(1.0_f32, COLOR_BORDER);
    visuals.widgets.inactive.rounding = rounding;

    visuals.widgets.hovered.bg_fill = COLOR_WIDGET_HOVER;
    visuals.widgets.hovered.weak_bg_fill = COLOR_WIDGET_HOVER;
    visuals.widgets.hovered.bg_stroke = Stroke::new(1.5_f32, COLOR_GOLD);
    visuals.widgets.hovered.rounding = rounding;

    visuals.widgets.active.bg_fill = COLOR_CRIMSON;
    visuals.widgets.active.weak_bg_fill = COLOR_CRIMSON;
    visuals.widgets.active.bg_stroke = Stroke::new(1.5_f32, COLOR_GOLD);
    visuals.widgets.active.rounding = rounding;

    style.visuals = visuals;
    ctx.set_style(style);
}

fn panel_frame() -> Frame {
    Frame::none()
        .fill(Color32::from_rgba_unmultiplied(16, 17, 24, 248))
        .stroke(Stroke::new(1.5_f32, COLOR_BORDER))
        .rounding(Rounding::same(8.0))
        .inner_margin(Margin::same(16.0))
}

fn accent_panel_frame() -> Frame {
    Frame::none()
        .fill(Color32::from_rgba_unmultiplied(16, 17, 24, 250))
        .stroke(Stroke::new(1.5_f32, COLOR_CRIMSON))
        .rounding(Rounding::same(8.0))
        .inner_margin(Margin::same(18.0))
}

fn action_button(ui: &mut Ui, label: &str, primary: bool, width: f32) -> bool {
    let fill = if primary {
        COLOR_CRIMSON
    } else {
        COLOR_WIDGET_BASE
    };
    let text_color = Color32::WHITE;
    let btn = egui::Button::new(RichText::new(label).size(16.0).strong().color(text_color))
        .fill(fill)
        .stroke(Stroke::new(1.2_f32, if primary { COLOR_GOLD } else { COLOR_BORDER }))
        .min_size(EguiVec2::new(width, 38.0));
    ui.add(btn).clicked()
}

/// Renders the active UI screen, HUD, radar minimap, and optional F3 debug profiler.
pub fn draw_ui(
    ctx: &egui::Context,
    sim: &mut GameSimulation,
    config: &mut EngineConfig,
    debug_stats: &DebugHudStats,
    show_debug: &mut bool,
) -> UiAction {
    let mut action = UiAction::default();
    let return_screen_id = egui::Id::new("settings_return_screen");

    match sim.screen {
        GameScreen::MainMenu => {
            draw_main_menu(ctx, sim, &mut action);
        }
        GameScreen::CharacterSelect => {
            draw_character_select(ctx, sim, &mut action);
        }
        GameScreen::WeaponSelect => {
            draw_weapon_select(ctx, sim, &mut action);
        }
        GameScreen::BiomeSelect => {
            draw_biome_select(ctx, sim, &mut action);
        }
        GameScreen::Shop => {
            draw_shop(ctx, sim, &mut action);
        }
        GameScreen::Settings => {
            let return_to = ctx
                .data(|d| d.get_temp::<GameScreen>(return_screen_id))
                .unwrap_or(GameScreen::MainMenu);
            draw_settings(ctx, sim, config, return_to, &mut action);
        }
        GameScreen::Credits => {
            draw_credits(ctx, sim, &mut action);
        }
        GameScreen::Playing => {
            draw_playing_hud(ctx, sim, &mut action);
        }
        GameScreen::Paused => {
            draw_playing_hud(ctx, sim, &mut action);
            draw_paused_modal(ctx, sim, return_screen_id, &mut action);
        }
        GameScreen::MissionVictory => {
            draw_playing_hud(ctx, sim, &mut action);
            draw_end_screen(ctx, sim, true, &mut action);
        }
        GameScreen::GameOver => {
            draw_playing_hud(ctx, sim, &mut action);
            draw_end_screen(ctx, sim, false, &mut action);
        }
    }

    if *show_debug {
        draw_debug_profiler(ctx, debug_stats, show_debug);
    }

    action
}

fn draw_main_menu(ctx: &egui::Context, sim: &mut GameSimulation, action: &mut UiAction) {
    let settings_return_id = egui::Id::new("settings_return_screen");
    ctx.data_mut(|d| d.insert_temp(settings_return_id, GameScreen::MainMenu));

    egui::Area::new(egui::Id::new("main_menu_area"))
        .anchor(Align2::LEFT_CENTER, EguiVec2::new(34.0, 0.0))
        .show(ctx, |ui| {
            accent_panel_frame().show(ui, |ui| {
                ui.set_max_width(360.0);
                ui.set_min_width(340.0);
                ui.vertical_centered(|ui| {
                    ui.label(
                        RichText::new("MINIGORE 2")
                            .font(FontId::proportional(42.0))
                            .strong()
                            .color(COLOR_CRIMSON),
                    );
                    ui.label(
                        RichText::new("ZOMBIES REMASTERED")
                            .font(FontId::proportional(18.0))
                            .strong()
                            .color(COLOR_GOLD),
                    );
                });

                ui.add_space(10.0);
                panel_frame().show(ui, |ui| {
                    ui.horizontal(|ui| {
                        ui.label(RichText::new("Hero:").color(COLOR_TEXT_MUTED));
                        ui.label(RichText::new(sim.selected_character.display_name()).strong());
                    });
                    ui.horizontal(|ui| {
                        ui.label(RichText::new("Weapon:").color(COLOR_TEXT_MUTED));
                        ui.label(RichText::new(sim.selected_weapon.display_name()).strong());
                    });
                    ui.horizontal(|ui| {
                        ui.label(RichText::new("Biome:").color(COLOR_TEXT_MUTED));
                        ui.label(RichText::new(sim.selected_biome.display_name()).strong().color(COLOR_GOLD));
                    });
                    ui.horizontal(|ui| {
                        ui.label(
                            RichText::new(format!("Gold: {}", sim.progression().gold))
                                .strong()
                                .color(COLOR_GOLD),
                        );
                        ui.separator();
                        ui.label(
                            RichText::new(format!(
                                "Kills: {} | Best Wave: {}",
                                sim.progression().total_kills,
                                sim.progression().highest_wave
                            ))
                            .color(COLOR_TEXT_MUTED),
                        );
                    });
                });

                ui.add_space(12.0);
                ui.vertical_centered(|ui| {
                    if action_button(ui, "NEW GAME", true, 320.0) {
                        action.command = UiCommand::StartNewRun;
                        action.play_click = true;
                    }
                    if action_button(ui, "CONTINUE CAMPAIGN", false, 320.0) {
                        action.command = UiCommand::ContinueRun;
                        action.play_click = true;
                    }
                    ui.add_space(4.0);
                    ui.horizontal(|ui| {
                        if action_button(ui, "HEROES", false, 155.0) {
                            sim.screen = GameScreen::CharacterSelect;
                            action.play_click = true;
                        }
                        if action_button(ui, "WEAPONS", false, 155.0) {
                            sim.screen = GameScreen::WeaponSelect;
                            action.play_click = true;
                        }
                    });
                    ui.horizontal(|ui| {
                        if action_button(ui, "BIOMES", false, 155.0) {
                            sim.screen = GameScreen::BiomeSelect;
                            action.play_click = true;
                        }
                        if action_button(ui, "UPGRADES SHOP", false, 155.0) {
                            sim.screen = GameScreen::Shop;
                            action.play_click = true;
                        }
                    });
                    ui.horizontal(|ui| {
                        if action_button(ui, "SETTINGS", false, 155.0) {
                            sim.screen = GameScreen::Settings;
                            action.play_click = true;
                        }
                        if action_button(ui, "CREDITS", false, 155.0) {
                            sim.screen = GameScreen::Credits;
                            action.play_click = true;
                        }
                    });
                    ui.add_space(4.0);
                    if action_button(ui, "EXIT", false, 320.0) {
                        action.command = UiCommand::Exit;
                        action.play_click = true;
                    }
                });
            });
        });
}

fn draw_character_select(ctx: &egui::Context, sim: &mut GameSimulation, action: &mut UiAction) {
    egui::Area::new(egui::Id::new("char_select_area"))
        .anchor(Align2::CENTER_CENTER, EguiVec2::ZERO)
        .show(ctx, |ui| {
            accent_panel_frame().show(ui, |ui| {
                ui.set_min_width(680.0);
                ui.horizontal(|ui| {
                    ui.label(
                        RichText::new("SELECT HERO")
                            .font(FontId::proportional(26.0))
                            .strong()
                            .color(COLOR_CRIMSON),
                    );
                    ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                        ui.label(
                            RichText::new(format!("GOLD: {}", sim.progression().gold))
                                .strong()
                                .color(COLOR_GOLD),
                        );
                    });
                });
                ui.separator();

                ui.columns(3, |cols| {
                    for (idx, ch) in CharacterId::all().into_iter().enumerate() {
                        let ui = &mut cols[idx];
                        let unlocked = sim.progression().is_character_unlocked(ch);
                        let selected = sim.selected_character == ch;
                        let frame = if selected {
                            accent_panel_frame()
                        } else {
                            panel_frame()
                        };
                        frame.show(ui, |ui| {
                            ui.set_min_height(210.0);
                            ui.label(RichText::new(ch.display_name()).size(18.0).strong().color(COLOR_GOLD));
                            ui.label(RichText::new(ch.description()).small().color(COLOR_TEXT_MUTED));
                            ui.add_space(6.0);
                            ui.label(format!("HP: {:.0}", ch.base_hp()));
                            ui.label(format!("Speed: {:.1}", ch.base_speed()));
                            ui.label(format!("Damage: {:.0}%", ch.damage_mult() * 100.0));
                            ui.label(format!("Crit: +{:.0}%", ch.crit_bonus() * 100.0));
                            ui.add_space(10.0);

                            if unlocked {
                                let label = if selected { "SELECTED" } else { "SELECT" };
                                if action_button(ui, label, selected, 160.0) {
                                    sim.selected_character = ch;
                                    action.play_click = true;
                                }
                            } else {
                                let cost = ch.unlock_cost();
                                let can_afford = sim.progression().gold >= cost;
                                ui.add_enabled_ui(can_afford, |ui| {
                                    if action_button(ui, &format!("UNLOCK ({cost}g)"), true, 160.0)
                                        && sim.progression_mut().unlock_character(ch)
                                    {
                                        sim.selected_character = ch;
                                        action.play_click = true;
                                        action.save_profile = true;
                                    }
                                });
                            }
                        });
                    }
                });

                ui.add_space(10.0);
                if action_button(ui, "BACK TO MENU", false, 180.0) {
                    sim.screen = GameScreen::MainMenu;
                    action.play_click = true;
                }
            });
        });
}

fn draw_weapon_select(ctx: &egui::Context, sim: &mut GameSimulation, action: &mut UiAction) {
    egui::Area::new(egui::Id::new("weapon_select_area"))
        .anchor(Align2::CENTER_CENTER, EguiVec2::ZERO)
        .show(ctx, |ui| {
            accent_panel_frame().show(ui, |ui| {
                ui.set_min_width(700.0);
                ui.horizontal(|ui| {
                    ui.label(
                        RichText::new("STARTING WEAPON")
                            .font(FontId::proportional(26.0))
                            .strong()
                            .color(COLOR_CRIMSON),
                    );
                    ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                        ui.label(
                            RichText::new(format!("GOLD: {}", sim.progression().gold))
                                .strong()
                                .color(COLOR_GOLD),
                        );
                    });
                });
                ui.separator();

                egui::Grid::new("weapon_grid")
                    .num_columns(3)
                    .spacing([12.0, 12.0])
                    .show(ui, |ui| {
                        for (idx, w) in WeaponId::all().into_iter().enumerate() {
                            let unlocked = sim.progression().is_weapon_unlocked(w);
                            let selected = sim.selected_weapon == w;
                            let lvl = sim.progression().weapon_level(w);
                            let base = w.base_stats();
                            let frame = if selected {
                                accent_panel_frame()
                            } else {
                                panel_frame()
                            };

                            frame.show(ui, |ui| {
                                ui.set_min_size(EguiVec2::new(210.0, 150.0));
                                ui.label(
                                    RichText::new(format!("{} (Lv.{lvl})", w.display_name()))
                                        .size(16.0)
                                        .strong()
                                        .color(COLOR_GOLD),
                                );
                                ui.label(
                                    RichText::new(format!(
                                        "DMG {:.0}x{}  |  MAG {}",
                                        base.damage, base.pellets, base.mag_size
                                    ))
                                    .small()
                                    .color(COLOR_TEXT_MUTED),
                                );
                                ui.label(
                                    RichText::new(format!(
                                        "Rate {:.2}s  |  Range {:.0}m",
                                        base.fire_interval, base.range
                                    ))
                                    .small()
                                    .color(COLOR_TEXT_MUTED),
                                );
                                ui.add_space(8.0);
                                if unlocked {
                                    let label = if selected { "SELECTED" } else { "SELECT" };
                                    if action_button(ui, label, selected, 180.0) {
                                        sim.selected_weapon = w;
                                        action.play_click = true;
                                    }
                                } else {
                                    let cost = w.unlock_cost();
                                    let can_afford = sim.progression().gold >= cost;
                                    ui.add_enabled_ui(can_afford, |ui| {
                                        if action_button(ui, &format!("UNLOCK ({cost}g)"), true, 180.0)
                                            && sim.progression_mut().unlock_weapon(w)
                                        {
                                            sim.selected_weapon = w;
                                            action.play_click = true;
                                            action.save_profile = true;
                                        }
                                    });
                                }
                            });

                            if (idx + 1) % 3 == 0 {
                                ui.end_row();
                            }
                        }
                    });

                ui.add_space(10.0);
                if action_button(ui, "BACK TO MENU", false, 180.0) {
                    sim.screen = GameScreen::MainMenu;
                    action.play_click = true;
                }
            });
        });
}

fn draw_biome_select(ctx: &egui::Context, sim: &mut GameSimulation, action: &mut UiAction) {
    egui::Area::new(egui::Id::new("biome_select_area"))
        .anchor(Align2::CENTER_CENTER, EguiVec2::ZERO)
        .show(ctx, |ui| {
            accent_panel_frame().show(ui, |ui| {
                ui.set_min_width(660.0);
                ui.label(
                    RichText::new("SELECT CAMPAIGN BIOME")
                        .font(FontId::proportional(26.0))
                        .strong()
                        .color(COLOR_CRIMSON),
                );
                ui.separator();

                egui::ScrollArea::vertical().max_height(420.0).show(ui, |ui| {
                    for b in BiomeId::all() {
                        let cfg = biome_config(b);
                        let completed = sim.progression().completed_biomes.contains(&b);
                        let selected = sim.selected_biome == b;
                        let frame = if selected {
                            accent_panel_frame()
                        } else {
                            panel_frame()
                        };
                        frame.show(ui, |ui| {
                            ui.horizontal(|ui| {
                                ui.vertical(|ui| {
                                    ui.horizontal(|ui| {
                                        ui.label(
                                            RichText::new(b.display_name())
                                                .size(17.0)
                                                .strong()
                                                .color(COLOR_GOLD),
                                        );
                                        if completed {
                                            ui.label(
                                                RichText::new("[CLEARED]")
                                                    .strong()
                                                    .color(COLOR_CLOVER_GREEN),
                                            );
                                        }
                                    });
                                    ui.label(
                                        RichText::new(format!(
                                            "Waves: {}  |  Target Kills: {}  |  Arena: {:.0}m",
                                            cfg.mission_waves,
                                            cfg.mission_target_kills,
                                            cfg.arena_radius * 2.0
                                        ))
                                        .small()
                                        .color(COLOR_TEXT_MUTED),
                                    );
                                });
                                ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                                    if action_button(ui, "DEPLOY", true, 105.0) {
                                        sim.selected_biome = b;
                                        action.command = UiCommand::StartNewRun;
                                        action.play_click = true;
                                    }
                                    let sel_label = if selected { "SELECTED" } else { "SELECT" };
                                    if action_button(ui, sel_label, selected, 105.0) {
                                        sim.selected_biome = b;
                                        action.play_click = true;
                                    }
                                });
                            });
                        });
                    }
                });

                ui.add_space(10.0);
                if action_button(ui, "BACK TO MENU", false, 180.0) {
                    sim.screen = GameScreen::MainMenu;
                    action.play_click = true;
                }
            });
        });
}

fn draw_shop(ctx: &egui::Context, sim: &mut GameSimulation, action: &mut UiAction) {
    egui::Area::new(egui::Id::new("shop_area"))
        .anchor(Align2::CENTER_CENTER, EguiVec2::ZERO)
        .show(ctx, |ui| {
            accent_panel_frame().show(ui, |ui| {
                ui.set_min_width(740.0);
                ui.horizontal(|ui| {
                    ui.label(
                        RichText::new("ARMORY & UPGRADES SHOP")
                            .font(FontId::proportional(26.0))
                            .strong()
                            .color(COLOR_CRIMSON),
                    );
                    ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                        ui.label(
                            RichText::new(format!("GOLD: {}", sim.progression().gold))
                                .size(20.0)
                                .strong()
                                .color(COLOR_GOLD),
                        );
                    });
                });
                ui.separator();

                egui::ScrollArea::vertical().max_height(460.0).show(ui, |ui| {
                    ui.label(RichText::new("HERO PASSIVES (Lv. 0-5)").strong().color(COLOR_GOLD));
                    ui.columns(2, |cols| {
                        for (i, kind) in UpgradeKind::all().into_iter().enumerate() {
                            let ui = &mut cols[i % 2];
                            let lvl = sim.progression().player_upgrade_level(kind);
                            let cost = sim.progression().player_upgrade_cost(kind);
                            panel_frame().show(ui, |ui| {
                                ui.horizontal(|ui| {
                                    ui.vertical(|ui| {
                                        ui.label(RichText::new(kind.display_name()).strong());
                                        ui.label(
                                            RichText::new(format!("Level {lvl} / 5"))
                                                .small()
                                                .color(COLOR_TEXT_MUTED),
                                        );
                                    });
                                    ui.with_layout(
                                        egui::Layout::right_to_left(egui::Align::Center),
                                        |ui| {
                                            if let Some(c) = cost {
                                                let ok = sim.progression().gold >= c;
                                                ui.add_enabled_ui(ok, |ui| {
                                                    if action_button(ui, &format!("UPGRADE {c}g"), ok, 130.0)
                                                        && sim.progression_mut().upgrade_player_stat(kind)
                                                    {
                                                        action.play_click = true;
                                                        action.save_profile = true;
                                                    }
                                                });
                                            } else {
                                                ui.label(RichText::new("MAXED").strong().color(COLOR_CLOVER_GREEN));
                                            }
                                        },
                                    );
                                });
                            });
                        }
                    });

                    ui.add_space(10.0);
                    ui.label(RichText::new("WEAPON UPGRADES (Lv. 1-5)").strong().color(COLOR_GOLD));
                    ui.columns(2, |cols| {
                        for (i, w) in WeaponId::all().into_iter().enumerate() {
                            let ui = &mut cols[i % 2];
                            let unlocked = sim.progression().is_weapon_unlocked(w);
                            let lvl = sim.progression().weapon_level(w);
                            panel_frame().show(ui, |ui| {
                                ui.horizontal(|ui| {
                                    ui.vertical(|ui| {
                                        ui.label(RichText::new(w.display_name()).strong());
                                        let sub = if unlocked {
                                            format!("Level {lvl} / 5")
                                        } else {
                                            "Locked".to_string()
                                        };
                                        ui.label(RichText::new(sub).small().color(COLOR_TEXT_MUTED));
                                    });
                                    ui.with_layout(
                                        egui::Layout::right_to_left(egui::Align::Center),
                                        |ui| {
                                            if !unlocked {
                                                let cost = w.unlock_cost();
                                                let ok = sim.progression().gold >= cost;
                                                ui.add_enabled_ui(ok, |ui| {
                                                    if action_button(ui, &format!("UNLOCK {cost}g"), ok, 130.0)
                                                        && sim.progression_mut().unlock_weapon(w)
                                                    {
                                                        action.play_click = true;
                                                        action.save_profile = true;
                                                    }
                                                });
                                            } else if let Some(cost) = sim.progression().weapon_upgrade_cost(w) {
                                                let ok = sim.progression().gold >= cost;
                                                ui.add_enabled_ui(ok, |ui| {
                                                    if action_button(ui, &format!("UPGRADE {cost}g"), ok, 130.0)
                                                        && sim.progression_mut().upgrade_weapon(w)
                                                    {
                                                        action.play_click = true;
                                                        action.save_profile = true;
                                                    }
                                                });
                                            } else {
                                                ui.label(RichText::new("MAXED").strong().color(COLOR_CLOVER_GREEN));
                                            }
                                        },
                                    );
                                });
                            });
                        }
                    });

                    ui.add_space(10.0);
                    ui.label(RichText::new("HERO ROSTER").strong().color(COLOR_GOLD));
                    for ch in CharacterId::all() {
                        let unlocked = sim.progression().is_character_unlocked(ch);
                        panel_frame().show(ui, |ui| {
                            ui.horizontal(|ui| {
                                ui.label(RichText::new(ch.display_name()).strong());
                                ui.label(RichText::new(ch.description()).small().color(COLOR_TEXT_MUTED));
                                ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                                    if unlocked {
                                        ui.label(RichText::new("OWNED").strong().color(COLOR_CLOVER_GREEN));
                                    } else {
                                        let cost = ch.unlock_cost();
                                        let ok = sim.progression().gold >= cost;
                                        ui.add_enabled_ui(ok, |ui| {
                                            if action_button(ui, &format!("UNLOCK {cost}g"), ok, 130.0)
                                                && sim.progression_mut().unlock_character(ch)
                                            {
                                                action.play_click = true;
                                                action.save_profile = true;
                                            }
                                        });
                                    }
                                });
                            });
                        });
                    }
                });

                ui.add_space(10.0);
                if action_button(ui, "BACK TO MENU", false, 180.0) {
                    sim.screen = GameScreen::MainMenu;
                    action.play_click = true;
                }
            });
        });
}

fn draw_settings(
    ctx: &egui::Context,
    sim: &mut GameSimulation,
    config: &mut EngineConfig,
    return_to: GameScreen,
    action: &mut UiAction,
) {
    egui::Area::new(egui::Id::new("settings_area"))
        .anchor(Align2::CENTER_CENTER, EguiVec2::ZERO)
        .show(ctx, |ui| {
            accent_panel_frame().show(ui, |ui| {
                ui.set_min_width(460.0);
                ui.label(
                    RichText::new("SETTINGS")
                        .font(FontId::proportional(26.0))
                        .strong()
                        .color(COLOR_CRIMSON),
                );
                ui.separator();

                let mut changed = false;
                ui.horizontal(|ui| {
                    ui.label("Master Volume");
                    changed |= ui.add(egui::Slider::new(&mut config.master_volume, 0.0..=1.0)).changed();
                });
                ui.horizontal(|ui| {
                    ui.label("SFX Volume   ");
                    changed |= ui.add(egui::Slider::new(&mut config.sfx_volume, 0.0..=1.0)).changed();
                });
                ui.horizontal(|ui| {
                    ui.label("Music Volume ");
                    changed |= ui.add(egui::Slider::new(&mut config.music_volume, 0.0..=1.0)).changed();
                });
                ui.add_space(6.0);
                changed |= ui.checkbox(&mut config.bloom_enabled, "HDR Bloom Post-Processing").changed();
                changed |= ui
                    .checkbox(&mut config.vsync, "Vertical Sync (VSync - applies on restart)")
                    .changed();
                ui.horizontal(|ui| {
                    ui.label("Difficulty Scale");
                    changed |= ui
                        .add(egui::Slider::new(&mut config.difficulty_scale, 0.5..=2.5).step_by(0.1))
                        .changed();
                });

                if changed {
                    action.apply_settings = true;
                }

                ui.add_space(14.0);
                if action_button(ui, "BACK", true, 160.0) {
                    sim.screen = return_to;
                    action.play_click = true;
                    action.apply_settings = true;
                }
            });
        });
}

fn draw_credits(ctx: &egui::Context, sim: &mut GameSimulation, action: &mut UiAction) {
    egui::Area::new(egui::Id::new("credits_area"))
        .anchor(Align2::CENTER_CENTER, EguiVec2::ZERO)
        .show(ctx, |ui| {
            accent_panel_frame().show(ui, |ui| {
                ui.set_min_width(500.0);
                ui.label(
                    RichText::new("CREDITS & CONTROLS")
                        .font(FontId::proportional(26.0))
                        .strong()
                        .color(COLOR_CRIMSON),
                );
                ui.separator();
                ui.label(RichText::new("Minigore 2: Zombies Remastered").strong().color(COLOR_GOLD));
                ui.label("Custom Rust Engine: wgpu 22 PBR, 2-Cascade PCF Shadows, Bloom/ACES, Kira 0.9, Rapier3D, egui 0.29");
                ui.add_space(8.0);
                ui.label(RichText::new("CONTROLS").strong().color(COLOR_GOLD));
                ui.label("WASD / Arrows: Move   |   Mouse / Right Stick: Aim");
                ui.label("Left Click / RT: Fire   |   R: Reload   |   Shift: Dash");
                ui.label("Q / Space: Clover Beast Rage (at 3 Clovers)");
                ui.label("1-6 / Mouse Wheel: Switch Weapon   |   Ctrl+Wheel: Zoom");
                ui.label("Esc: Pause   |   F3: Debug Profiler");
                ui.add_space(12.0);
                if action_button(ui, "BACK TO MENU", false, 180.0) {
                    sim.screen = GameScreen::MainMenu;
                    action.play_click = true;
                }
            });
        });
}

fn draw_playing_hud(ctx: &egui::Context, sim: &mut GameSimulation, action: &mut UiAction) {
    let player = sim.player();
    let mission = sim.mission();
    let combo = sim.combo();

    // 1. Top-Left: Hero portrait tag, HP, Armor, Clover Rage, Gold, Combo
    egui::Area::new(egui::Id::new("hud_top_left"))
        .anchor(Align2::LEFT_TOP, EguiVec2::new(14.0, 14.0))
        .show(ctx, |ui| {
            panel_frame().inner_margin(Margin::same(10.0)).show(ui, |ui| {
                ui.set_width(250.0);
                ui.horizontal(|ui| {
                    ui.label(
                        RichText::new(player.character.display_name().to_uppercase())
                            .strong()
                            .size(15.0)
                            .color(if player.is_raging() { COLOR_GOLD } else { COLOR_TEXT_PRIMARY }),
                    );
                    if player.is_raging() {
                        ui.label(RichText::new("BEAST RAGE!").strong().color(COLOR_CRIMSON));
                    }
                });

                // HP bar
                let hp_frac = if player.max_hp > 0.0 {
                    (player.hp / player.max_hp).clamp(0.0, 1.0)
                } else {
                    0.0
                };
                draw_hud_bar(
                    ui,
                    hp_frac,
                    COLOR_CRIMSON,
                    &format!("HP {:.0} / {:.0}", player.hp, player.max_hp),
                );

                // Armor bar
                if player.max_armor > 0.0 {
                    let armor_frac = (player.armor / player.max_armor).clamp(0.0, 1.0);
                    draw_hud_bar(
                        ui,
                        armor_frac,
                        COLOR_ARMOR_BLUE,
                        &format!("ARMOR {:.0} / {:.0}", player.armor, player.max_armor),
                    );
                }

                // Clover Rage meter
                if player.is_raging() {
                    let rage_frac = (player.rage_active_timer / 10.0).clamp(0.0, 1.0);
                    draw_hud_bar(
                        ui,
                        rage_frac,
                        COLOR_GOLD,
                        &format!("RAGE {:.1}s", player.rage_active_timer),
                    );
                } else {
                    let clover_frac = (player.clovers as f32 / 3.0).clamp(0.0, 1.0);
                    let label = if player.clovers >= 3 {
                        "CLOVER RAGE READY [Q]".to_string()
                    } else {
                        format!("CLOVERS {}/3", player.clovers)
                    };
                    draw_hud_bar(ui, clover_frac, COLOR_CLOVER_GREEN, &label);
                }

                ui.horizontal(|ui| {
                    ui.label(
                        RichText::new(format!("GOLD: {}", sim.progression().gold))
                            .strong()
                            .color(COLOR_GOLD),
                    );
                    if combo.count > 0 {
                        ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                            ui.label(
                                RichText::new(format!("x{:.2} ({})", combo.multiplier(), combo.count))
                                    .strong()
                                    .color(COLOR_CRIMSON),
                            );
                        });
                    }
                });
            });
        });

    // 2. Top-Center: Mission Objective, Wave number, and Boss HP bar
    egui::Area::new(egui::Id::new("hud_top_center"))
        .anchor(Align2::CENTER_TOP, EguiVec2::new(0.0, 14.0))
        .show(ctx, |ui| {
            ui.vertical_centered(|ui| {
                panel_frame().inner_margin(Margin::symmetric(16.0, 8.0)).show(ui, |ui| {
                    ui.set_min_width(340.0);
                    ui.vertical_centered(|ui| {
                        ui.label(
                            RichText::new(format!(
                                "{}  |  WAVE {}/{}",
                                mission.biome.display_name().to_uppercase(),
                                mission.current_wave.min(mission.target_waves),
                                mission.target_waves
                            ))
                            .small()
                            .strong()
                            .color(COLOR_GOLD),
                        );
                        ui.label(
                            RichText::new(mission.objective_text())
                                .size(16.0)
                                .strong()
                                .color(COLOR_TEXT_PRIMARY),
                        );
                        draw_hud_bar(
                            ui,
                            mission.progress_fraction(),
                            Color32::from_rgb(200, 130, 35),
                            &format!("SCORE {}", mission.score),
                        );
                    });
                });

                for boss in sim.bosses() {
                    if !boss.is_alive() {
                        continue;
                    }
                    ui.add_space(6.0);
                    accent_panel_frame().inner_margin(Margin::symmetric(14.0, 8.0)).show(ui, |ui| {
                        ui.set_min_width(420.0);
                        ui.horizontal(|ui| {
                            ui.label(
                                RichText::new(boss.kind.display_name().to_uppercase())
                                    .strong()
                                    .color(COLOR_GOLD),
                            );
                            if boss.enraged {
                                ui.label(RichText::new("ENRAGED!").strong().color(COLOR_CRIMSON));
                            }
                        });
                        draw_hud_bar(
                            ui,
                            boss.hp_fraction(),
                            COLOR_CRIMSON,
                            &format!("{:.0} / {:.0}", boss.hp, boss.max_hp),
                        );
                    });
                }
            });
        });

    // 3. Top-Right: Tactical Radar Minimap
    egui::Area::new(egui::Id::new("hud_top_right"))
        .anchor(Align2::RIGHT_TOP, EguiVec2::new(-14.0, 14.0))
        .show(ctx, |ui| {
            panel_frame().inner_margin(Margin::same(8.0)).show(ui, |ui| {
                draw_tactical_radar(ui, sim);
            });
        });

    // 4. Bottom-Center: Active Weapon, Ammo, Reload bar, and 1-6 Hotbar
    egui::Area::new(egui::Id::new("hud_bottom_center"))
        .anchor(Align2::CENTER_BOTTOM, EguiVec2::new(0.0, -14.0))
        .show(ctx, |ui| {
            panel_frame().inner_margin(Margin::symmetric(14.0, 8.0)).show(ui, |ui| {
                let active = sim.weapons().active_slot().clone();
                let stats = active.effective_stats();

                ui.horizontal(|ui| {
                    ui.label(
                        RichText::new(format!("{}  Lv.{}", active.id.display_name(), active.level))
                            .size(16.0)
                            .strong()
                            .color(COLOR_GOLD),
                    );
                    ui.separator();
                    let ammo_text = if stats.is_melee {
                        "MELEE".to_string()
                    } else if stats.infinite_reserve {
                        format!("{} / ∞", active.mag_ammo)
                    } else {
                        format!("{} / {}", active.mag_ammo, active.reserve_ammo)
                    };
                    ui.label(
                        RichText::new(ammo_text)
                            .size(16.0)
                            .strong()
                            .color(if active.mag_ammo == 0 && !stats.is_melee {
                                COLOR_CRIMSON
                            } else {
                                COLOR_TEXT_PRIMARY
                            }),
                    );
                });

                if active.is_reloading() {
                    let frac = (1.0 - (active.reload_timer / stats.reload_time.max(0.05))).clamp(0.0, 1.0);
                    draw_hud_bar(ui, frac, COLOR_GOLD, "RELOADING...");
                }

                ui.horizontal(|ui| {
                    for (idx, w) in WeaponId::all().into_iter().enumerate() {
                        let slot = &sim.weapons().slots[idx];
                        let is_active = sim.weapons().active_index == idx;
                        let short_name = match w {
                            WeaponId::Pistol => "1 Pistol",
                            WeaponId::Shotgun => "2 Shot",
                            WeaponId::AssaultRifle => "3 Rifle",
                            WeaponId::Minigun => "4 Mini",
                            WeaponId::GrenadeLauncher => "5 Gren",
                            WeaponId::Chainsaw => "6 Saw",
                        };
                        let bg = if !slot.unlocked {
                            Color32::from_rgb(28, 31, 42)
                        } else if is_active {
                            COLOR_CRIMSON
                        } else {
                            COLOR_WIDGET_BASE
                        };
                        let stroke = Stroke::new(
                            1.2_f32,
                            if is_active { COLOR_GOLD } else { COLOR_BORDER },
                        );
                        let text_col = if slot.unlocked {
                            Color32::WHITE
                        } else {
                            Color32::from_rgb(185, 192, 210)
                        };
                        let btn = egui::Button::new(RichText::new(short_name).small().strong().color(text_col))
                            .fill(bg)
                            .stroke(stroke)
                            .min_size(EguiVec2::new(66.0, 26.0));
                        if ui.add_enabled(slot.unlocked, btn).clicked() && sim.weapons_mut().switch_to(idx) {
                            action.play_click = true;
                        }
                    }
                });
            });
        });
}

fn draw_hud_bar(ui: &mut Ui, fraction: f32, fill: Color32, text: &str) {
    let desired = EguiVec2::new(ui.available_width().max(180.0), 18.0);
    let (rect, _) = ui.allocate_exact_size(desired, Sense::hover());
    let painter = ui.painter();

    painter.rect_filled(rect, Rounding::same(4.0), Color32::from_rgb(12, 13, 18));
    let fill_rect = Rect::from_min_size(
        rect.min,
        EguiVec2::new(rect.width() * fraction.clamp(0.0, 1.0), rect.height()),
    );
    painter.rect_filled(fill_rect, Rounding::same(4.0), fill);
    painter.rect_stroke(rect, Rounding::same(4.0), Stroke::new(1.0_f32, COLOR_BORDER));
    painter.text(
        rect.center(),
        Align2::CENTER_CENTER,
        text,
        FontId::proportional(12.0),
        Color32::WHITE,
    );
}

fn draw_tactical_radar(ui: &mut Ui, sim: &GameSimulation) {
    let size = 148.0;
    let (rect, _) = ui.allocate_exact_size(EguiVec2::splat(size), Sense::hover());
    let painter = ui.painter();
    let center = rect.center();
    let radius = size * 0.46;

    // Radar background + tactical rings
    painter.rect_filled(rect, Rounding::same(8.0), Color32::from_rgb(10, 12, 16));
    painter.circle_filled(center, radius, Color32::from_rgb(16, 20, 26));
    painter.circle_stroke(center, radius, Stroke::new(1.5_f32, COLOR_CRIMSON_DARK));
    painter.circle_stroke(
        center,
        radius * 0.5,
        Stroke::new(1.0_f32, Color32::from_rgba_unmultiplied(90, 100, 120, 90)),
    );
    painter.line_segment(
        [Pos2::new(center.x - radius, center.y), Pos2::new(center.x + radius, center.y)],
        Stroke::new(0.8_f32, Color32::from_rgba_unmultiplied(90, 100, 120, 70)),
    );
    painter.line_segment(
        [Pos2::new(center.x, center.y - radius), Pos2::new(center.x, center.y + radius)],
        Stroke::new(0.8_f32, Color32::from_rgba_unmultiplied(90, 100, 120, 70)),
    );

    let ext = sim.active_scene().biome.arena_half_extents;
    let max_ext = ext.x.max(ext.y).max(10.0);
    let to_radar = |world_pos: glam::Vec3| -> Pos2 {
        let nx = (world_pos.x / max_ext).clamp(-1.0, 1.0);
        let nz = (world_pos.z / max_ext).clamp(-1.0, 1.0);
        Pos2::new(center.x + nx * radius * 0.92, center.y + nz * radius * 0.92)
    };

    // Arena bounds outline
    let bx = (ext.x / max_ext) * radius * 0.92;
    let bz = (ext.y / max_ext) * radius * 0.92;
    let arena_rect = Rect::from_center_size(center, EguiVec2::new(bx * 2.0, bz * 2.0));
    painter.rect_stroke(
        arena_rect,
        Rounding::same(2.0),
        Stroke::new(1.0_f32, Color32::from_rgba_unmultiplied(220, 40, 50, 90)),
    );

    // Loot dots
    for loot in sim.loots() {
        let col = match loot.kind {
            LootKind::Coin | LootKind::VictoryChest => COLOR_GOLD,
            LootKind::Medkit | LootKind::Clover => COLOR_CLOVER_GREEN,
            LootKind::AmmoCrate => COLOR_ARMOR_BLUE,
        };
        let r = if loot.kind == LootKind::VictoryChest { 4.0 } else { 2.0 };
        painter.circle_filled(to_radar(loot.pos), r, col);
    }

    // Zombie dots (red)
    for z in sim.zombies() {
        if z.is_alive() {
            painter.circle_filled(to_radar(z.pos), 2.3, COLOR_CRIMSON);
        }
    }

    // Boss dots (magenta)
    for b in sim.bosses() {
        if b.is_alive() {
            let p = to_radar(b.pos);
            let magenta = Color32::from_rgb(255, 56, 212);
            painter.circle_filled(p, 4.5, magenta);
            painter.circle_stroke(p, 6.5, Stroke::new(1.2_f32, Color32::WHITE));
        }
    }

    // Player directional arrow
    let player = sim.player();
    let pp = to_radar(player.position);
    let fwd = player.aim_direction();
    let dir2 = EguiVec2::new(fwd.x, fwd.z).normalized();
    let perp = EguiVec2::new(-dir2.y, dir2.x);
    let tip = pp + dir2 * 6.5;
    let left = pp - dir2 * 4.0 + perp * 4.0;
    let right = pp - dir2 * 4.0 - perp * 4.0;
    painter.add(egui::Shape::convex_polygon(
        vec![tip, left, right],
        Color32::WHITE,
        Stroke::new(1.0_f32, COLOR_GOLD),
    ));
}

fn draw_paused_modal(
    ctx: &egui::Context,
    sim: &mut GameSimulation,
    settings_return_id: egui::Id,
    action: &mut UiAction,
) {
    egui::Area::new(egui::Id::new("paused_backdrop"))
        .fixed_pos(Pos2::ZERO)
        .show(ctx, |ui| {
            let screen_rect = ctx.screen_rect();
            ui.painter().rect_filled(
                screen_rect,
                Rounding::ZERO,
                Color32::from_rgba_unmultiplied(5, 6, 10, 165),
            );
        });

    egui::Area::new(egui::Id::new("paused_modal"))
        .anchor(Align2::CENTER_CENTER, EguiVec2::ZERO)
        .show(ctx, |ui| {
            accent_panel_frame().show(ui, |ui| {
                ui.set_min_width(320.0);
                ui.vertical_centered(|ui| {
                    ui.label(
                        RichText::new("PAUSED")
                            .font(FontId::proportional(30.0))
                            .strong()
                            .color(COLOR_GOLD),
                    );
                    ui.add_space(10.0);
                    if action_button(ui, "RESUME", true, 240.0) {
                        action.command = UiCommand::Resume;
                        action.play_click = true;
                    }
                    if action_button(ui, "RESTART RUN", false, 240.0) {
                        action.command = UiCommand::RestartRun;
                        action.play_click = true;
                    }
                    if action_button(ui, "SETTINGS", false, 240.0) {
                        ctx.data_mut(|d| d.insert_temp(settings_return_id, GameScreen::Paused));
                        sim.screen = GameScreen::Settings;
                        action.play_click = true;
                    }
                    if action_button(ui, "ABANDON TO MENU", false, 240.0) {
                        action.command = UiCommand::AbandonToMenu;
                        action.play_click = true;
                    }
                });
            });
        });
}

fn draw_end_screen(
    ctx: &egui::Context,
    sim: &mut GameSimulation,
    victory: bool,
    action: &mut UiAction,
) {
    let m = sim.mission();
    let biome = m.biome;
    let kills = m.current_kills;
    let current_wave = m.current_wave;
    let target_waves = m.target_waves;
    let score = m.score;
    let gold_earned = m.gold_earned;
    let mins = (m.elapsed_seconds as u32) / 60;
    let secs = (m.elapsed_seconds as u32) % 60;
    let best_combo = sim.combo().best_combo;

    egui::Area::new(egui::Id::new("end_screen_area"))
        .anchor(Align2::CENTER_CENTER, EguiVec2::ZERO)
        .show(ctx, |ui| {
            accent_panel_frame().show(ui, |ui| {
                ui.set_min_width(420.0);
                ui.vertical_centered(|ui| {
                    let title = if victory { "MISSION VICTORY!" } else { "GAME OVER" };
                    let color = if victory { COLOR_GOLD } else { COLOR_CRIMSON };
                    ui.label(RichText::new(title).font(FontId::proportional(34.0)).strong().color(color));
                    ui.label(RichText::new(biome.display_name()).color(COLOR_TEXT_MUTED));
                    ui.add_space(10.0);

                    panel_frame().show(ui, |ui| {
                        ui.label(format!("Kills: {kills}"));
                        ui.label(format!("Wave Reached: {current_wave}/{target_waves}"));
                        ui.label(format!("Score: {score}"));
                        ui.label(format!("Gold Earned: +{gold_earned}"));
                        ui.label(format!("Time Survived: {mins:02}:{secs:02}"));
                        ui.label(format!("Best Combo: {best_combo}x"));
                    });

                    ui.add_space(12.0);
                    if victory {
                        let all = BiomeId::all();
                        let next_biome = all
                            .iter()
                            .position(|b| *b == biome)
                            .and_then(|i| all.get(i + 1).copied());
                        if let Some(next) = next_biome {
                            if action_button(ui, &format!("NEXT: {}", next.display_name()), true, 280.0) {
                                sim.selected_biome = next;
                                action.command = UiCommand::StartNewRun;
                                action.play_click = true;
                            }
                        }
                    }
                    if action_button(ui, "RETRY BIOME", !victory, 280.0) {
                        action.command = UiCommand::RestartRun;
                        action.play_click = true;
                    }
                    if action_button(ui, "UPGRADES SHOP", false, 280.0) {
                        sim.screen = GameScreen::Shop;
                        action.play_click = true;
                    }
                    if action_button(ui, "MAIN MENU", false, 280.0) {
                        action.command = UiCommand::AbandonToMenu;
                        action.play_click = true;
                    }
                });
            });
        });
}

fn draw_debug_profiler(ctx: &egui::Context, stats: &DebugHudStats, show_debug: &mut bool) {
    egui::Window::new("F3 Debug Profiler")
        .open(show_debug)
        .anchor(Align2::LEFT_BOTTOM, EguiVec2::new(14.0, -14.0))
        .resizable(false)
        .show(ctx, |ui| {
            ui.label(format!(
                "FPS: {:.1}  ({:.2} ms)",
                stats.fps, stats.frame_time_ms
            ));
            ui.label(format!(
                "Entities: {}  |  Enemies: {}",
                stats.entity_count, stats.enemy_count
            ));
            ui.label(format!(
                "Draw Calls: {}  |  Triangles: {}",
                stats.draw_calls, stats.triangle_count
            ));
            ui.label(format!("Process Memory: {:.1} MB", stats.memory_mb));
            ui.label(format!("GPU: {} ({})", stats.gpu_name, stats.gpu_backend));
        });
}
