//! Application state: screens, actions, input routing and autosave triggers.

pub mod battle;
pub mod ui;

use crate::audio::{Audio, Sfx};
use crate::data::profile::Profile;
use crate::data::units::UnitId;
use crate::data::upgrades::MetaId;

use battle::BattleSession;
use ui::Ui;

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum ShopTab {
    Units,
    Fortress,
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Screen {
    Title,
    StageSelect,
    Shop,
    Help,
    Settings,
}

/// Settings that can be toggled from the Settings screen.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum SettingId {
    Sound,
    Music,
    ScreenShake,
}

/// Everything the UI can ask the app to do. Renderers only push actions; the
/// `App` is the single place that mutates game/save state.
#[derive(Clone, Copy, Debug)]
pub enum Action {
    GoTitle,
    GoStageSelect,
    GoShop(ShopTab),
    GoHelp,
    GoSettings,
    ToggleSetting(SettingId),
    ShopTab(ShopTab),
    StageStep(i32),
    StagePick(u32),
    StartStage(u32),
    UnlockUnit(UnitId),
    UpgradeUnit(UnitId),
    UpgradeMeta(MetaId),
    ToggleLoadout(UnitId),
    Spawn(UnitId),
    ToggleSpeed,
    TogglePause,
    Statue,
    AimAngle(f32),
    ToggleBowMode,
    ToggleAutoAim,
    ScrollTo(f32),
    Back,
    CancelExit,
    ConfirmExit,
    Resume,
    Retreat,
    Retry,
    NextStage,
}

pub struct App {
    pub profile: Profile,
    pub screen: Screen,
    pub battle: Option<Box<BattleSession>>,
    pub shop_tab: ShopTab,
    pub selected_stage: u32,
    pub toast: Option<(String, f32)>,
    pub time: f32,
    pub save_requested: bool,
    pub show_exit_confirm: bool,
    pub quit: bool,
    pub audio: Audio,
}

impl App {
    pub fn new(profile: Profile) -> App {
        let audio = Audio::new(profile.settings.sound, profile.settings.music);
        let mut app = App {
            audio,
            profile,
            screen: Screen::Title,
            battle: None,
            shop_tab: ShopTab::Units,
            selected_stage: 1,
            toast: None,
            time: 0.0,
            save_requested: false,
            show_exit_confirm: false,
            quit: false,
        };
        app.selected_stage = app.profile.frontier_stage();
        app
    }

    pub fn toast(&mut self, msg: impl Into<String>) {
        self.toast = Some((msg.into(), 2.4));
    }

    pub fn start_battle(&mut self, stage: u32) {
        let stage = stage.max(1);
        let sess = BattleSession::new(&self.profile, stage);
        self.selected_stage = stage;
        self.battle = Some(Box::new(sess));
        self.save_requested = true;
    }

    pub fn update(&mut self, dt: f32, ui: &Ui) {
        self.time += dt;
        self.audio.update_music();
        if let Some((_, t)) = self.toast.as_mut() {
            *t -= dt;
            if *t <= 0.0 {
                self.toast = None;
            }
        }
        self.selected_stage = self.selected_stage.clamp(1, self.profile.best_stage.max(1));

        if let Some(sess) = self.battle.as_mut() {
            // Bow slider drag
            let track = crate::render::theme::bow_slider_track();
            if ui.pressed && ui.hover(crate::render::theme::bow_slider_rect()) {
                sess.dragging_slider = true;
                sess.battle.set_bow_manual(true);
                self.profile.settings.auto_aim = false;
            }
            if !ui.down {
                if sess.dragging_slider {
                    self.profile.settings.manual_angle = sess.battle.bow.angle_deg;
                    self.save_requested = true;
                }
                sess.dragging_slider = false;
            }
            if sess.dragging_slider {
                let tt = ((ui.mx - track.x) / track.w).clamp(0.0, 1.0);
                let a = crate::render::theme::slider_to_angle(tt);
                sess.battle.set_bow_angle(a);
                self.profile.settings.manual_angle = a;
            }
            let had_result = sess.result.is_some();
            let audio = &mut self.audio;
            sess.update(dt, &mut self.profile, audio);
            if !had_result && sess.result.is_some() {
                // Battle just settled: persist the rewards and unlock.
                self.profile.sanitize();
                self.save_requested = true;
            }
        }
    }

    pub fn apply_all(&mut self, actions: Vec<Action>) {
        for a in actions {
            self.apply(a);
        }
    }

    pub fn apply(&mut self, a: Action) {
        match a {
            Action::GoTitle => {
                self.audio.play(Sfx::Click);
                self.battle = None;
                self.screen = Screen::Title;
                self.save_requested = true;
            }
            Action::GoStageSelect => {
                self.audio.play(Sfx::Click);
                self.battle = None;
                self.screen = Screen::StageSelect;
                self.selected_stage = self.selected_stage.clamp(1, self.profile.best_stage.max(1));
                self.save_requested = true;
            }
            Action::GoShop(tab) => {
                self.audio.play(Sfx::Click);
                self.battle = None;
                self.shop_tab = tab;
                self.screen = Screen::Shop;
                self.save_requested = true;
            }
            Action::GoHelp => {
                self.audio.play(Sfx::Click);
                self.screen = Screen::Help;
                self.battle = None;
            }
            Action::GoSettings => {
                self.audio.play(Sfx::Click);
                self.screen = Screen::Settings;
                self.battle = None;
            }
            Action::ToggleSetting(id) => {
                {
                    let s = &mut self.profile.settings;
                    match id {
                        SettingId::Sound => s.sound = !s.sound,
                        SettingId::Music => s.music = !s.music,
                        SettingId::ScreenShake => s.screen_shake = !s.screen_shake,
                    }
                }
                self.audio.set_sound(self.profile.settings.sound);
                self.audio.set_music(self.profile.settings.music);
                self.audio.update_music();
                // Clicking the sound toggle back on gives immediate feedback.
                self.audio.play(Sfx::Click);
                self.save_requested = true;
            }
            Action::ShopTab(t) => {
                self.audio.play(Sfx::Click);
                self.shop_tab = t;
            }
            Action::StageStep(d) => {
                let n = (self.selected_stage as i32 + d).clamp(1, self.profile.best_stage.max(1) as i32);
                self.selected_stage = n as u32;
            }
            Action::StagePick(s) => {
                self.selected_stage = s.clamp(1, self.profile.best_stage.max(1));
            }
            Action::StartStage(s) => {
                let s = s.clamp(1, self.profile.best_stage.max(1));
                self.start_battle(s);
            }
            Action::UnlockUnit(id) => match self.profile.try_unlock(id) {
                Ok(_) => {
                    self.audio.play(Sfx::Buy);
                    self.toast(format!("{} joined the tribe!", crate::data::units::def(id).base_name));
                    self.save_requested = true;
                }
                Err(e) => {
                    self.audio.play(Sfx::Error);
                    self.toast(e);
                }
            },
            Action::UpgradeUnit(id) => match self.profile.try_upgrade_unit(id) {
                Ok(_) => {
                    self.audio.play(Sfx::Buy);
                    let name = self.profile.unit_title(id);
                    self.toast(format!("{} upgraded: {}", crate::data::units::def(id).base_name, name));
                    self.save_requested = true;
                }
                Err(e) => {
                    self.audio.play(Sfx::Error);
                    self.toast(e);
                }
            },
            Action::UpgradeMeta(id) => match self.profile.try_upgrade_meta(id) {
                Ok(_) => {
                    self.audio.play(Sfx::Buy);
                    self.toast(format!("{} upgraded to L{}", crate::data::upgrades::meta_def(id).name, self.profile.meta_level(id)));
                    self.save_requested = true;
                }
                Err(e) => {
                    self.audio.play(Sfx::Error);
                    self.toast(e);
                }
            },
            Action::ToggleLoadout(id) => match self.profile.toggle_loadout(id) {
                Some(true) => {}
                Some(false) => {}
                None => {
                    if !self.profile.unlocked(id) {
                        self.toast("Unlock this unit in Upgrades first");
                    } else if self.profile.selected_count() >= crate::data::units::LOADOUT_SLOTS {
                        self.toast("Loadout is full (6 cards) - tap one off first");
                    } else {
                        self.toast("At least one unit must stay in the loadout");
                    }
                }
            },
            Action::Spawn(id) => {
                if let Some(sess) = self.battle.as_mut() {
                    sess.battle.try_spawn(id);
                }
            }
            Action::ToggleSpeed => {
                if let Some(sess) = self.battle.as_mut() {
                    sess.speed_x2 = !sess.speed_x2;
                    self.profile.settings.speed_x2 = sess.speed_x2;
                    self.save_requested = true;
                }
            }
            Action::TogglePause => {
                if let Some(sess) = self.battle.as_mut() {
                    if sess.result.is_none() {
                        sess.show_pause_menu = !sess.show_pause_menu;
                        sess.paused = sess.show_pause_menu;
                    }
                }
            }
            Action::Statue => {
                if let Some(sess) = self.battle.as_mut() {
                    sess.battle.try_upgrade_statue();
                }
            }
            Action::AimAngle(a) => {
                if let Some(sess) = self.battle.as_mut() {
                    sess.battle.set_bow_angle(a);
                }
            }
            Action::ToggleBowMode => {
                if let Some(sess) = self.battle.as_mut() {
                    let m = !sess.battle.bow.manual;
                    sess.battle.set_bow_manual(m);
                    self.profile.settings.auto_aim = !m;
                    self.save_requested = true;
                }
            }
            Action::ToggleAutoAim => {
                self.profile.settings.auto_aim = !self.profile.settings.auto_aim;
                if let Some(sess) = self.battle.as_mut() {
                    sess.battle.set_bow_manual(!self.profile.settings.auto_aim);
                }
                self.save_requested = true;
            }
            Action::ScrollTo(x) => {
                if let Some(sess) = self.battle.as_mut() {
                    sess.set_cam_x(x);
                }
            }
            Action::Back => {
                if self.show_exit_confirm {
                    self.show_exit_confirm = false;
                } else if let Some(sess) = self.battle.as_mut() {
                    if sess.show_pause_menu {
                        sess.show_pause_menu = false;
                        sess.paused = false;
                    } else if sess.result.is_some() {
                        self.battle = None;
                        self.screen = Screen::StageSelect;
                        self.save_requested = true;
                    } else {
                        sess.show_pause_menu = true;
                        sess.paused = true;
                    }
                } else if self.screen != Screen::Title {
                    self.screen = Screen::Title;
                    self.save_requested = true;
                } else {
                    self.show_exit_confirm = true;
                }
            }
            Action::CancelExit => {
                self.show_exit_confirm = false;
            }
            Action::ConfirmExit => {
                self.show_exit_confirm = false;
                self.save_requested = true;
                self.quit = true;
            }
            Action::Resume => {
                if let Some(sess) = self.battle.as_mut() {
                    sess.show_pause_menu = false;
                    sess.paused = false;
                }
            }
            Action::Retreat => {
                if let Some(sess) = self.battle.as_mut() {
                    sess.retreat_requested = true;
                    sess.show_pause_menu = false;
                    sess.paused = false;
                }
            }
            Action::Retry => {
                let stage = self.battle.as_ref().map(|s| s.stage).unwrap_or(self.selected_stage);
                self.start_battle(stage);
            }
            Action::NextStage => {
                let next = self
                    .battle
                    .as_ref()
                    .and_then(|s| s.result.as_ref().map(|r| r.next_stage))
                    .unwrap_or(self.selected_stage);
                self.start_battle(next);
            }
        }
    }
}
