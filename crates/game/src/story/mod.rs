//! 7-Stage 3D In-Engine Story Mode: chapters, letterbox cutscenes, camera scripts, and voiced dialogue.

pub mod cinematic_player;

use crate::tr_mark;
use crate::types::{BossKind, CharacterId};
use engine_scene::BiomeId;
use glam::Vec3;

/// Which dramatic beat within a story chapter is playing.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum StoryBeat {
    Intro,
    BossIntro,
    Victory,
}

impl StoryBeat {
    pub const fn badge_label(self) -> &'static str {
        match self {
            StoryBeat::Intro => tr_mark!("CHAPTER INTRO"),
            StoryBeat::BossIntro => tr_mark!("BOSS ENCOUNTER"),
            StoryBeat::Victory => tr_mark!("CHAPTER CLEARED"),
        }
    }

    pub const fn clip_slug(self) -> &'static str {
        match self {
            StoryBeat::Intro => "intro",
            StoryBeat::BossIntro => "boss",
            StoryBeat::Victory => "victory",
        }
    }
}

/// 3D actor or story prop staged on the diorama during a cutscene beat.
#[derive(Debug, Clone, Copy)]
pub struct StoryActorPose {
    pub mesh_id: &'static str,
    pub pos: Vec3,
    pub yaw: f32,
    pub scale: f32,
    pub is_skinned: bool,
    pub anim_clip: &'static str,
}

/// Single voiced subtitle line + camera framing inside a 3D cutscene.
#[derive(Debug, Clone, Copy)]
pub struct DialogueLine {
    pub speaker_name: &'static str,
    pub portrait_file: &'static str,
    pub text: &'static str,
    pub vox_id: Option<&'static str>,
    pub camera_target: Vec3,
    pub camera_pitch_deg: f32,
    pub camera_distance: f32,
}

/// Static definition of one Story Mode chapter across the 7 biomes.
#[derive(Debug, Clone, Copy)]
pub struct StoryChapter {
    pub index: usize,
    pub title: &'static str,
    pub subtitle: &'static str,
    pub biome: BiomeId,
    pub boss: BossKind,
    pub summary: &'static str,
}

/// Result of advancing a cutscene (`[Space]` or click).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum CutsceneStepResult {
    RevealedCurrent,
    AdvancedLine(Option<&'static str>),
    CompletedBeat(usize, StoryBeat),
}

/// World-space crimson exclamation trigger zone that launches a Story Mode cutscene when entered.
#[derive(Debug, Clone)]
pub struct CutsceneTriggerZone {
    pub chapter_idx: usize,
    pub beat: StoryBeat,
    pub pos: Vec3,
    pub radius: f32,
    pub pulse_time: f32,
    /// Deferred boss `(kind, preferred_spawn_pos)` spawned when entering a `BossIntro` zone.
    pub pending_boss: Option<(BossKind, Vec3)>,
}

impl CutsceneTriggerZone {
    pub const DEFAULT_RADIUS: f32 = 2.3;

    pub fn new(
        chapter_idx: usize,
        beat: StoryBeat,
        pos: Vec3,
        pending_boss: Option<(BossKind, Vec3)>,
    ) -> Self {
        Self {
            chapter_idx,
            beat,
            pos: Vec3::new(pos.x, 0.0, pos.z),
            radius: Self::DEFAULT_RADIUS,
            pulse_time: 0.0,
            pending_boss,
        }
    }

    pub fn prompt_label(&self) -> &'static str {
        match self.beat {
            StoryBeat::Intro => tr_mark!("STORY INTRO"),
            StoryBeat::BossIntro => tr_mark!("BOSS ENCOUNTER"),
            StoryBeat::Victory => tr_mark!("CHAPTER FINALE"),
        }
    }
}

pub const STORY_CHAPTERS: [StoryChapter; 7] = [
    StoryChapter {
        index: 0,
        title: tr_mark!("CH.1 · THE ABDUCTION"),
        subtitle: tr_mark!("Whispering Forest"),
        biome: BiomeId::Forest,
        boss: BossKind::LumberjackTitan,
        summary: tr_mark!("Metusalem snatches Jenny from the woods. Break through the undead logging camp!"),
    },
    StoryChapter {
        index: 1,
        title: tr_mark!("CH.2 · HOWL OF WORMWOLF"),
        subtitle: tr_mark!("Cursed Graveyard"),
        biome: BiomeId::Graveyard,
        boss: BossKind::Wormwolf,
        summary: tr_mark!("Follow Metusalem's portal trail into the burial grounds guarded by Wormwolf."),
    },
    StoryChapter {
        index: 2,
        title: tr_mark!("CH.3 · FROST CITADEL"),
        subtitle: tr_mark!("Snowy Wilderness"),
        biome: BiomeId::SnowyWilderness,
        boss: BossKind::WinterGeneral,
        summary: tr_mark!("Battle Santa joins your hunt across the frozen plains against the Winter General."),
    },
    StoryChapter {
        index: 3,
        title: tr_mark!("CH.4 · SCORCHED AMBUSH"),
        subtitle: tr_mark!("Scorched Desert"),
        biome: BiomeId::Desert,
        boss: BossKind::CossackGeneral,
        summary: tr_mark!("Uncle Jerry clears the desert dunes before the Cossack General traps the caravan."),
    },
    StoryChapter {
        index: 4,
        title: tr_mark!("CH.5 · THE PIT AWAKENS"),
        subtitle: tr_mark!("Abandoned Village"),
        biome: BiomeId::AbandonedVillage,
        boss: BossKind::FrankensteinMonstrosity,
        summary: tr_mark!("A cursed pit opens beneath the ruins—defeat Frankenstein to breach the inner woods."),
    },
    StoryChapter {
        index: 5,
        title: tr_mark!("CH.6 · GATE OF SHADOWS"),
        subtitle: tr_mark!("Dark Forest"),
        biome: BiomeId::DarkForest,
        boss: BossKind::NecromancerLord,
        summary: tr_mark!("Storm through the rain-lashed Dark Forest and shatter the Necromancer's ritual."),
    },
    StoryChapter {
        index: 6,
        title: tr_mark!("CH.7 · FINAL RESCUE"),
        subtitle: tr_mark!("Necro Boss Arena"),
        biome: BiomeId::BossArena,
        boss: BossKind::Metusalem,
        summary: tr_mark!("Confront Metusalem inside his summoning pentagram and evacuate Jenny by chopper!"),
    },
];

const CH1_INTRO: &[DialogueLine] = &[
    DialogueLine {
        speaker_name: tr_mark!("JOHN GORE"),
        portrait_file: "hero_john.png",
        text: tr_mark!("Hold everything! Metusalem just tore open a rift in the forest and grabbed Jenny!"),
        vox_id: Some("dlg_ch01_intro_01"),
        camera_target: Vec3::new(0.0, 1.05, -0.4),
        camera_pitch_deg: 17.0,
        camera_distance: 7.4,
    },
    DialogueLine {
        speaker_name: tr_mark!("METUSALEM"),
        portrait_file: "portrait_metusalem.png",
        text: tr_mark!("Come find us in Hardland, little mortal! My undead legions will bury you before sunset!"),
        vox_id: Some("dlg_ch01_intro_02"),
        camera_target: Vec3::new(1.5, 1.35, -1.6),
        camera_pitch_deg: 15.0,
        camera_distance: 6.2,
    },
    DialogueLine {
        speaker_name: tr_mark!("MERCHANT"),
        portrait_file: "portrait_merchant.png",
        text: tr_mark!("Take the shotgun, lad! Clear this woods and my wagon will follow your trail into Hardland."),
        vox_id: Some("dlg_ch01_intro_03"),
        camera_target: Vec3::new(-1.8, 1.15, -0.8),
        camera_pitch_deg: 19.0,
        camera_distance: 7.8,
    },
];

const CH1_BOSS: &[DialogueLine] = &[
    DialogueLine {
        speaker_name: tr_mark!("LUMBERJACK TITAN"),
        portrait_file: "portrait_lumberjack.png",
        text: tr_mark!("Nobody leaves my timberline alive! Fresh meat for the woodchipper!"),
        vox_id: Some("dlg_ch01_boss_01"),
        camera_target: Vec3::new(0.0, 1.45, -1.8),
        camera_pitch_deg: 16.0,
        camera_distance: 6.8,
    },
    DialogueLine {
        speaker_name: tr_mark!("JOHN GORE"),
        portrait_file: "hero_john.png",
        text: tr_mark!("Step aside, firewood—I have a rescue mission to finish!"),
        vox_id: Some("dlg_ch01_boss_02"),
        camera_target: Vec3::new(0.0, 1.05, 0.2),
        camera_pitch_deg: 18.0,
        camera_distance: 6.4,
    },
];

const CH1_VICTORY: &[DialogueLine] = &[
    DialogueLine {
        speaker_name: tr_mark!("MERCHANT"),
        portrait_file: "portrait_merchant.png",
        text: tr_mark!("Splendid shooting! Metusalem's portal glowed toward the Cursed Graveyard—let's move!"),
        vox_id: Some("dlg_ch01_victory_01"),
        camera_target: Vec3::new(0.0, 1.2, -0.8),
        camera_pitch_deg: 18.0,
        camera_distance: 7.6,
    },
];

const CH2_INTRO: &[DialogueLine] = &[
    DialogueLine {
        speaker_name: tr_mark!("JOHN GORE"),
        portrait_file: "hero_john.png",
        text: tr_mark!("Graveyard mist and fresh claw marks... Jenny's scarf was dropped right beside this crypt."),
        vox_id: Some("dlg_ch02_intro_01"),
        camera_target: Vec3::new(0.0, 1.05, -0.4),
        camera_pitch_deg: 17.0,
        camera_distance: 7.2,
    },
];

const CH2_BOSS: &[DialogueLine] = &[
    DialogueLine {
        speaker_name: tr_mark!("WORMWOLF"),
        portrait_file: "portrait_wormwolf.png",
        text: tr_mark!("The earth belongs to the pack! Your bones will rattle in the mud!"),
        vox_id: Some("dlg_ch02_boss_01"),
        camera_target: Vec3::new(0.0, 1.35, -1.6),
        camera_pitch_deg: 15.0,
        camera_distance: 7.2,
    },
];

const CH2_VICTORY: &[DialogueLine] = &[
    DialogueLine {
        speaker_name: tr_mark!("MERCHANT"),
        portrait_file: "portrait_merchant.png",
        text: tr_mark!("The alpha beast is down! Next tracks head north straight into the blizzard!"),
        vox_id: Some("dlg_ch02_victory_01"),
        camera_target: Vec3::new(0.0, 1.2, -0.6),
        camera_pitch_deg: 18.0,
        camera_distance: 7.4,
    },
];

const CH3_INTRO: &[DialogueLine] = &[
    DialogueLine {
        speaker_name: tr_mark!("BATTLE SANTA"),
        portrait_file: "hero_santa.png",
        text: tr_mark!("Ho-ho-hold your fire, Gore! Somebody put Metusalem on my extra-naughty list this winter!"),
        vox_id: Some("dlg_ch03_intro_01"),
        camera_target: Vec3::new(0.2, 1.15, -0.6),
        camera_pitch_deg: 17.0,
        camera_distance: 7.2,
    },
];

const CH3_BOSS: &[DialogueLine] = &[
    DialogueLine {
        speaker_name: tr_mark!("WINTER GENERAL"),
        portrait_file: "portrait_winter.png",
        text: tr_mark!("Freeze where you stand! None pass the frost bastion alive!"),
        vox_id: Some("dlg_ch03_boss_01"),
        camera_target: Vec3::new(0.0, 1.45, -1.6),
        camera_pitch_deg: 16.0,
        camera_distance: 7.0,
    },
];

const CH3_VICTORY: &[DialogueLine] = &[
    DialogueLine {
        speaker_name: tr_mark!("BATTLE SANTA"),
        portrait_file: "hero_santa.png",
        text: tr_mark!("Jolly good demolition! Now head south toward the desert caravan before dusk!"),
        vox_id: Some("dlg_ch03_victory_01"),
        camera_target: Vec3::new(0.0, 1.15, -0.4),
        camera_pitch_deg: 18.0,
        camera_distance: 7.0,
    },
];

const CH4_INTRO: &[DialogueLine] = &[
    DialogueLine {
        speaker_name: tr_mark!("UNCLE JERRY"),
        portrait_file: "hero_jerry.png",
        text: tr_mark!("Glad you made it out of that freezer, kiddo! Wait 'til my double-barrel warms up these sands!"),
        vox_id: Some("dlg_ch04_intro_01"),
        camera_target: Vec3::new(0.0, 1.10, -0.5),
        camera_pitch_deg: 17.0,
        camera_distance: 7.4,
    },
];

const CH4_BOSS: &[DialogueLine] = &[
    DialogueLine {
        speaker_name: tr_mark!("COSSACK GENERAL"),
        portrait_file: "portrait_cossack.png",
        text: tr_mark!("Sound the bugles! Trample the intruders into desert dust!"),
        vox_id: Some("dlg_ch04_boss_01"),
        camera_target: Vec3::new(0.0, 1.4, -1.5),
        camera_pitch_deg: 15.0,
        camera_distance: 7.0,
    },
];

const CH4_VICTORY: &[DialogueLine] = &[
    DialogueLine {
        speaker_name: tr_mark!("UNCLE JERRY"),
        portrait_file: "hero_jerry.png",
        text: tr_mark!("Clean sweep! The abandoned village lies right past that canyon—watch the pit!"),
        vox_id: Some("dlg_ch04_victory_01"),
        camera_target: Vec3::new(0.0, 1.15, -0.5),
        camera_pitch_deg: 18.0,
        camera_distance: 7.2,
    },
];

const CH5_INTRO: &[DialogueLine] = &[
    DialogueLine {
        speaker_name: tr_mark!("JOHN GORE"),
        portrait_file: "hero_john.png",
        text: tr_mark!("Look at the town square... something massive just burrowed up from beneath the flagstones!"),
        vox_id: Some("dlg_ch05_intro_01"),
        camera_target: Vec3::new(0.2, 1.25, -1.0),
        camera_pitch_deg: 16.0,
        camera_distance: 7.8,
    },
];

const CH5_BOSS: &[DialogueLine] = &[
    DialogueLine {
        speaker_name: tr_mark!("FRANKENSTEIN"),
        portrait_file: "portrait_frankenstein.png",
        text: tr_mark!("GRRAAAH! LIGHTNING... FLESH... CRUSH!"),
        vox_id: Some("dlg_ch05_boss_01"),
        camera_target: Vec3::new(0.0, 1.5, -1.6),
        camera_pitch_deg: 15.0,
        camera_distance: 7.0,
    },
];

const CH5_VICTORY: &[DialogueLine] = &[
    DialogueLine {
        speaker_name: tr_mark!("MERCHANT"),
        portrait_file: "portrait_merchant.png",
        text: tr_mark!("Only the Dark Forest stands between us and Metusalem's altar. Stock up and march!"),
        vox_id: Some("dlg_ch05_victory_01"),
        camera_target: Vec3::new(0.0, 1.2, -0.7),
        camera_pitch_deg: 18.0,
        camera_distance: 7.4,
    },
];

const CH6_INTRO: &[DialogueLine] = &[
    DialogueLine {
        speaker_name: tr_mark!("JOHN GORE"),
        portrait_file: "hero_john.png",
        text: tr_mark!("Lightning and rain... I can hear Metusalem's chanting just beyond the ancient treeline."),
        vox_id: Some("dlg_ch06_intro_01"),
        camera_target: Vec3::new(0.0, 1.1, -0.6),
        camera_pitch_deg: 17.0,
        camera_distance: 7.4,
    },
];

const CH6_BOSS: &[DialogueLine] = &[
    DialogueLine {
        speaker_name: tr_mark!("NECROMANCER LORD"),
        portrait_file: "portrait_metusalem.png",
        text: tr_mark!("Master Metusalem's ascension begins tonight! Drink the acid plague, fool!"),
        vox_id: Some("dlg_ch06_boss_01"),
        camera_target: Vec3::new(0.0, 1.4, -1.5),
        camera_pitch_deg: 16.0,
        camera_distance: 6.9,
    },
];

const CH6_VICTORY: &[DialogueLine] = &[
    DialogueLine {
        speaker_name: tr_mark!("JOHN GORE"),
        portrait_file: "hero_john.png",
        text: tr_mark!("The outer barrier collapsed! Hang on, Jenny—I'm coming straight into the pentagram!"),
        vox_id: Some("dlg_ch06_victory_01"),
        camera_target: Vec3::new(0.0, 1.15, -0.6),
        camera_pitch_deg: 18.0,
        camera_distance: 7.2,
    },
];

const CH7_INTRO: &[DialogueLine] = &[
    DialogueLine {
        speaker_name: tr_mark!("METUSALEM"),
        portrait_file: "portrait_metusalem.png",
        text: tr_mark!("At last, John Gore! Stand inside my summoning circle and witness the end of Hardland!"),
        vox_id: Some("dlg_ch07_intro_01"),
        camera_target: Vec3::new(0.6, 1.3, -1.2),
        camera_pitch_deg: 16.0,
        camera_distance: 7.8,
    },
];

const CH7_BOSS: &[DialogueLine] = &[
    DialogueLine {
        speaker_name: tr_mark!("JOHN GORE"),
        portrait_file: "hero_john.png",
        text: tr_mark!("Let Jenny go RIGHT NOW—or meet my double shotguns and sheep bombs, Metusalem!"),
        vox_id: Some("dlg_ch07_boss_01"),
        camera_target: Vec3::new(0.0, 1.25, -1.0),
        camera_pitch_deg: 16.0,
        camera_distance: 7.2,
    },
];

const CH7_VICTORY: &[DialogueLine] = &[
    DialogueLine {
        speaker_name: tr_mark!("JENNY HUNTER"),
        portrait_file: "hero_jenny.png",
        text: tr_mark!("You actually tore through seven hordes for me, John! Look—the rescue chopper is hovering right overhead!"),
        vox_id: Some("dlg_ch07_victory_01"),
        camera_target: Vec3::new(0.0, 1.45, -1.0),
        camera_pitch_deg: 17.0,
        camera_distance: 8.6,
    },
    DialogueLine {
        speaker_name: tr_mark!("JOHN GORE"),
        portrait_file: "hero_john.png",
        text: tr_mark!("Metusalem is finished and Hardland is ours. Grab the rope, Jenny—let's fly home!"),
        vox_id: Some("dlg_ch07_victory_02"),
        camera_target: Vec3::new(0.0, 1.35, -0.5),
        camera_pitch_deg: 16.0,
        camera_distance: 7.8,
    },
];

pub fn lines_for_chapter_beat(chapter_idx: usize, beat: StoryBeat) -> &'static [DialogueLine] {
    match (chapter_idx.min(6), beat) {
        (0, StoryBeat::Intro) => CH1_INTRO,
        (0, StoryBeat::BossIntro) => CH1_BOSS,
        (0, StoryBeat::Victory) => CH1_VICTORY,
        (1, StoryBeat::Intro) => CH2_INTRO,
        (1, StoryBeat::BossIntro) => CH2_BOSS,
        (1, StoryBeat::Victory) => CH2_VICTORY,
        (2, StoryBeat::Intro) => CH3_INTRO,
        (2, StoryBeat::BossIntro) => CH3_BOSS,
        (2, StoryBeat::Victory) => CH3_VICTORY,
        (3, StoryBeat::Intro) => CH4_INTRO,
        (3, StoryBeat::BossIntro) => CH4_BOSS,
        (3, StoryBeat::Victory) => CH4_VICTORY,
        (4, StoryBeat::Intro) => CH5_INTRO,
        (4, StoryBeat::BossIntro) => CH5_BOSS,
        (4, StoryBeat::Victory) => CH5_VICTORY,
        (5, StoryBeat::Intro) => CH6_INTRO,
        (5, StoryBeat::BossIntro) => CH6_BOSS,
        (5, StoryBeat::Victory) => CH6_VICTORY,
        (_, StoryBeat::Intro) => CH7_INTRO,
        (_, StoryBeat::BossIntro) => CH7_BOSS,
        (_, StoryBeat::Victory) => CH7_VICTORY,
    }
}

/// Active cutscene playback state for letterbox UI, voice triggers, camera pan, and 3D diorama staging.
#[derive(Debug, Clone)]
pub struct StoryCutsceneState {
    pub chapter_idx: usize,
    pub beat: StoryBeat,
    pub line_index: usize,
    pub char_progress: f32,
    pub camera_time: f32,
    pub post_voice_pause: f32,
}

impl StoryCutsceneState {
    pub fn new(chapter_idx: usize, beat: StoryBeat) -> Self {
        Self {
            chapter_idx: chapter_idx.min(STORY_CHAPTERS.len() - 1),
            beat,
            line_index: 0,
            char_progress: 0.0,
            camera_time: 0.0,
            post_voice_pause: 0.0,
        }
    }

    pub fn current_chapter(&self) -> &'static StoryChapter {
        &STORY_CHAPTERS[self.chapter_idx.min(STORY_CHAPTERS.len() - 1)]
    }

    pub fn current_lines(&self) -> &'static [DialogueLine] {
        lines_for_chapter_beat(self.chapter_idx, self.beat)
    }

    pub fn current_line(&self) -> &'static DialogueLine {
        let lines = self.current_lines();
        &lines[self.line_index.min(lines.len().saturating_sub(1))]
    }

    pub fn is_line_fully_revealed(&self) -> bool {
        let total = crate::i18n::tr_raw(self.current_line().text).chars().count();
        (self.char_progress as usize) >= total
    }

    /// Returns the revealed portion of the current dialogue line in *logical* character order.
    /// Call `crate::i18n::shape_wrapped_for_display(&revealed, max_chars)` before drawing.
    pub fn revealed_text(&self) -> String {
        let full = crate::i18n::tr_raw(self.current_line().text);
        let count = (self.char_progress as usize).min(full.chars().count());
        full.chars().take(count).collect()
    }

    pub fn tick(&mut self, dt: f32) {
        let dt = dt.clamp(0.0, 0.1);
        self.camera_time += dt;
        let max_chars = crate::i18n::tr_raw(self.current_line().text).chars().count() as f32;
        if self.char_progress < max_chars {
            self.char_progress = (self.char_progress + dt * 48.0).min(max_chars);
        }
    }

    /// Advances cutscene timers and automatically hands turn to the next speaker
    /// 0.55s after both text reveal and current dialogue voice finish playing.
    pub fn tick_with_voice(&mut self, dt: f32, is_voice_playing: bool) -> Option<CutsceneStepResult> {
        let clamped_dt = dt.clamp(0.0, 0.1);
        self.tick(clamped_dt);
        if self.is_line_fully_revealed() && !is_voice_playing {
            self.post_voice_pause += clamped_dt;
            if self.post_voice_pause >= 0.55 && self.line_index + 1 < self.current_lines().len() {
                return Some(self.advance_or_finish());
            }
        } else {
            self.post_voice_pause = 0.0;
        }
        None
    }

    /// Reveals the rest of the current line, or advances to the next line / completes the beat.
    pub fn advance_or_finish(&mut self) -> CutsceneStepResult {
        if !self.is_line_fully_revealed() {
            self.char_progress = self.current_line().text.chars().count() as f32;
            return CutsceneStepResult::RevealedCurrent;
        }
        let lines = self.current_lines();
        if self.line_index + 1 < lines.len() {
            self.line_index += 1;
            self.char_progress = 0.0;
            self.post_voice_pause = 0.0;
            return CutsceneStepResult::AdvancedLine(lines[self.line_index].vox_id);
        }
        CutsceneStepResult::CompletedBeat(self.chapter_idx, self.beat)
    }

    /// Returns 3D diorama actor and set-piece poses for this cutscene beat.
    pub fn stage_actors(&self, selected_hero: CharacterId) -> Vec<StoryActorPose> {
        let ch = self.current_chapter();
        let hero_mesh = selected_hero.mesh_id();
        let mut actors = vec![StoryActorPose {
            mesh_id: hero_mesh,
            pos: Vec3::new(-1.15, 0.0, 1.35),
            yaw: 2.8,
            scale: 1.0,
            is_skinned: true,
            anim_clip: "Idle",
        }];

        match (self.chapter_idx, self.beat) {
            (0, StoryBeat::Intro) => {
                actors.push(StoryActorPose {
                    mesh_id: "story_metusalem_jenny",
                    pos: Vec3::new(1.55, 0.0, -1.65),
                    yaw: -0.45,
                    scale: 1.05,
                    is_skinned: false,
                    anim_clip: "Idle",
                });
                actors.push(StoryActorPose {
                    mesh_id: "story_merchant_capture",
                    pos: Vec3::new(-2.25, 0.0, -1.10),
                    yaw: 0.55,
                    scale: 1.0,
                    is_skinned: false,
                    anim_clip: "Idle",
                });
            }
            (_, StoryBeat::BossIntro) => {
                actors.push(StoryActorPose {
                    mesh_id: ch.boss.mesh_id(),
                    pos: Vec3::new(0.85, 0.0, -2.05),
                    yaw: -0.25,
                    scale: 1.08,
                    is_skinned: true,
                    anim_clip: "Attack",
                });
            }
            (2, StoryBeat::Intro) => {
                actors.push(StoryActorPose {
                    mesh_id: CharacterId::SantaClaus.mesh_id(),
                    pos: Vec3::new(1.35, 0.0, 0.75),
                    yaw: -2.4,
                    scale: 1.0,
                    is_skinned: true,
                    anim_clip: "Special",
                });
            }
            (3, StoryBeat::Intro) => {
                actors.push(StoryActorPose {
                    mesh_id: CharacterId::JerryGore.mesh_id(),
                    pos: Vec3::new(1.35, 0.0, 0.75),
                    yaw: -2.4,
                    scale: 1.0,
                    is_skinned: true,
                    anim_clip: "Shoot",
                });
            }
            (4, StoryBeat::Intro) => {
                actors.push(StoryActorPose {
                    mesh_id: "story_pit_monster",
                    pos: Vec3::new(1.10, 0.0, -2.15),
                    yaw: -0.2,
                    scale: 1.05,
                    is_skinned: false,
                    anim_clip: "Idle",
                });
            }
            (6, StoryBeat::Intro) => {
                actors.push(StoryActorPose {
                    mesh_id: "story_metusalem_jenny",
                    pos: Vec3::new(0.95, 0.0, -1.95),
                    yaw: -0.2,
                    scale: 1.1,
                    is_skinned: false,
                    anim_clip: "Idle",
                });
            }
            (6, StoryBeat::Victory) => {
                actors.push(StoryActorPose {
                    mesh_id: CharacterId::JennyHunter.mesh_id(),
                    pos: Vec3::new(0.35, 0.0, 1.05),
                    yaw: 3.1,
                    scale: 1.0,
                    is_skinned: true,
                    anim_clip: "Special",
                });
                let hover_y = 2.15 + (self.camera_time * 2.4).sin() * 0.16;
                actors.push(StoryActorPose {
                    mesh_id: "story_helicopter",
                    pos: Vec3::new(0.4, hover_y, -2.2),
                    yaw: 0.38,
                    scale: 1.28,
                    is_skinned: false,
                    anim_clip: "Idle",
                });
            }
            (_, StoryBeat::Victory) => {
                actors.push(StoryActorPose {
                    mesh_id: if self.chapter_idx % 2 == 0 {
                        "story_merchant_takeoff"
                    } else {
                        "story_merchant_landing"
                    },
                    pos: Vec3::new(1.55, 0.0, -1.35),
                    yaw: -0.45,
                    scale: 1.0,
                    is_skinned: false,
                    anim_clip: "Idle",
                });
            }
            _ => {
                actors.push(StoryActorPose {
                    mesh_id: "story_merchant_landing",
                    pos: Vec3::new(1.65, 0.0, -1.35),
                    yaw: -0.5,
                    scale: 1.0,
                    is_skinned: false,
                    anim_clip: "Idle",
                });
            }
        }
        actors
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn all_seven_story_chapters_have_valid_beats_and_actors() {
        assert_eq!(STORY_CHAPTERS.len(), 7);
        for (idx, ch) in STORY_CHAPTERS.iter().enumerate() {
            assert_eq!(ch.index, idx);
            for beat in [StoryBeat::Intro, StoryBeat::BossIntro, StoryBeat::Victory] {
                let lines = lines_for_chapter_beat(idx, beat);
                assert!(!lines.is_empty(), "chapter {idx} beat {beat:?} must have dialogue");
                let state = StoryCutsceneState::new(idx, beat);
                let actors = state.stage_actors(CharacterId::JohnHero);
                assert!(actors.len() >= 2, "chapter {idx} beat {beat:?} must stage >=2 actors");
            }
        }
    }

    #[test]
    fn typewriter_reveal_advance_and_skip_work_cleanly() {
        let mut cs = StoryCutsceneState::new(0, StoryBeat::Intro);
        assert_eq!(cs.revealed_text(), "");
        assert!(!cs.is_line_fully_revealed());

        // First advance reveals the current line completely.
        assert_eq!(cs.advance_or_finish(), CutsceneStepResult::RevealedCurrent);
        assert!(cs.is_line_fully_revealed());
        assert_eq!(cs.revealed_text(), cs.current_line().text);

        // Next advances move through lines and eventually finish the beat.
        let total = cs.current_lines().len();
        for expected_idx in 1..total {
            match cs.advance_or_finish() {
                CutsceneStepResult::AdvancedLine(_) => assert_eq!(cs.line_index, expected_idx),
                other => panic!("expected AdvancedLine, got {other:?}"),
            }
            for _ in 0..40 {
                cs.tick(0.1);
            }
            assert!(cs.is_line_fully_revealed());
        }
        assert_eq!(
            cs.advance_or_finish(),
            CutsceneStepResult::CompletedBeat(0, StoryBeat::Intro)
        );
    }

    #[test]
    fn every_story_dialogue_line_has_unique_dialogue_voice_id() {
        let mut seen = std::collections::HashSet::new();
        for ch in 0..7usize {
            for beat in [StoryBeat::Intro, StoryBeat::BossIntro, StoryBeat::Victory] {
                for line in lines_for_chapter_beat(ch, beat) {
                    let id = line.vox_id.expect("story dialogue line must specify vox_id");
                    assert!(id.starts_with("dlg_"), "unexpected vox_id prefix: {id}");
                    assert!(seen.insert(id), "duplicate story dialogue voice id: {id}");
                }
            }
        }
        assert_eq!(seen.len(), 25);
    }

    #[test]
    fn cutscene_turn_taking_auto_advances_after_voice_finishes() {
        let mut cs = StoryCutsceneState::new(0, StoryBeat::BossIntro);
        assert_eq!(cs.line_index, 0);

        // Reveal full text while voice is still playing -> must NOT advance yet.
        for _ in 0..40 {
            assert!(cs.tick_with_voice(0.1, true).is_none());
        }
        assert!(cs.is_line_fully_revealed());
        assert_eq!(cs.line_index, 0);

        // Once voice stops, hold 0.55s beat pause then advance cleanly to speaker 2.
        let mut advanced = None;
        for _ in 0..7 {
            if let Some(res) = cs.tick_with_voice(0.1, false) {
                advanced = Some(res);
                break;
            }
        }
        assert_eq!(
            advanced,
            Some(CutsceneStepResult::AdvancedLine(Some("dlg_ch01_boss_02")))
        );
        assert_eq!(cs.line_index, 1);
    }
}
