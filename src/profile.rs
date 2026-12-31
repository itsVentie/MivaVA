use image::AnimationDecoder;
use image::codecs::gif::GifDecoder;
use slint::{Color, ComponentHandle, Image, Rgba8Pixel, SharedPixelBuffer, Timer, TimerMode, Weak};
use std::cell::RefCell;
use std::fs::File;
use std::io::BufReader;
use std::path::{Path, PathBuf};
use std::rc::Rc;
use std::time::Duration;

use crate::storage::{ProfileRecord, Storage};
use crate::{AppWindow, Theme};

pub struct ThemePreset {
    pub key: &'static str,
    #[allow(dead_code)]
    pub label: &'static str,
    pub bg_app: Color,
    pub bg_sidebar: Color,
    pub bg_card: Color,
    pub bg_surface: Color,
    pub border: Color,
    pub border_subtle: Color,
    pub btn_idle: Color,
    pub btn_hover: Color,
    pub btn_pressed: Color,
    pub btn_primary: Color,
    pub btn_primary_hover: Color,
    pub btn_primary_pressed: Color,
    pub accent_border: Color,
    pub text_main: Color,
    pub text_secondary: Color,
    pub text_muted: Color,
}

struct GifFrame {
    image: Image,
    delay: Duration,
}

pub struct GifAvatarPlayer {
    timer: Rc<RefCell<Timer>>,
}

impl Default for GifAvatarPlayer {
    fn default() -> Self {
        Self::new()
    }
}

impl GifAvatarPlayer {
    pub fn new() -> Self {
        Self {
            timer: Rc::new(RefCell::new(Timer::default())),
        }
    }

    pub fn stop(&self) {
        self.timer.borrow_mut().stop();
    }

    pub fn play_file(&self, ui_weak: Weak<AppWindow>, path: &Path) -> Result<(), String> {
        self.stop();

        let file = File::open(path).map_err(|e| e.to_string())?;
        let reader = BufReader::new(file);
        let decoder = GifDecoder::new(reader).map_err(|e| e.to_string())?;
        let frames_raw = decoder
            .into_frames()
            .collect_frames()
            .map_err(|e| e.to_string())?;

        if frames_raw.is_empty() {
            return Err("GIF has no frames".into());
        }

        let frames: Vec<GifFrame> = frames_raw
            .into_iter()
            .map(|frame| {
                let (num, den) = frame.delay().numer_denom_ms();
                let ms = if den == 0 { 100 } else { (num / den).max(20) };
                let rgba = frame.into_buffer();
                let (w, h) = rgba.dimensions();

                let mut buf = SharedPixelBuffer::<Rgba8Pixel>::new(w, h);
                let dst = buf.make_mut_slice();
                for (out_px, px) in dst.iter_mut().zip(rgba.pixels()) {
                    let [r, g, b, a] = px.0;
                    *out_px = Rgba8Pixel { r, g, b, a };
                }

                GifFrame {
                    image: Image::from_rgba8(buf),
                    delay: Duration::from_millis(ms as u64),
                }
            })
            .collect();

        if let Some(ui) = ui_weak.upgrade() {
            ui.set_profile_avatar(frames[0].image.clone());
            ui.set_profile_has_avatar(true);
        }

        if frames.len() == 1 {
            return Ok(());
        }

        let frames = Rc::new(frames);
        let idx = Rc::new(RefCell::new(0usize));
        Self::schedule_next(self.timer.clone(), ui_weak, frames, idx);
        Ok(())
    }

    fn schedule_next(
        timer: Rc<RefCell<Timer>>,
        ui_weak: Weak<AppWindow>,
        frames: Rc<Vec<GifFrame>>,
        idx: Rc<RefCell<usize>>,
    ) {
        let current = *idx.borrow();
        let delay = frames[current].delay;
        let timer_for_cb = timer.clone();

        timer
            .borrow_mut()
            .start(TimerMode::SingleShot, delay, move || {
                let next = (*idx.borrow() + 1) % frames.len();
                *idx.borrow_mut() = next;

                if let Some(ui) = ui_weak.upgrade() {
                    ui.set_profile_avatar(frames[next].image.clone());
                }

                Self::schedule_next(
                    timer_for_cb.clone(),
                    ui_weak.clone(),
                    frames.clone(),
                    idx.clone(),
                );
            });
    }
}

fn is_gif_path(path: &Path) -> bool {
    path.extension()
        .and_then(|e| e.to_str())
        .map(|e| e.eq_ignore_ascii_case("gif"))
        .unwrap_or(false)
}

pub fn set_avatar_from_path(
    ui_weak: &Weak<AppWindow>,
    gif_player: &GifAvatarPlayer,
    path: &Path,
) -> bool {
    if is_gif_path(path) {
        if gif_player.play_file(ui_weak.clone(), path).is_ok() {
            return true;
        }
    } else {
        gif_player.stop();
    }

    if let Ok(image) = Image::load_from_path(path) {
        if let Some(ui) = ui_weak.upgrade() {
            ui.set_profile_avatar(image);
            ui.set_profile_has_avatar(true);
            return true;
        }
    }
    false
}

const fn rgb(r: u8, g: u8, b: u8) -> Color {
    Color::from_rgb_u8(r, g, b)
}

pub fn theme_presets() -> [ThemePreset; 5] {
    [
        ThemePreset {
            key: "graphite",
            label: "Graphite",
            bg_app: rgb(0x0b, 0x0d, 0x12),
            bg_sidebar: rgb(0x11, 0x14, 0x1c),
            bg_card: rgb(0x15, 0x19, 0x23),
            bg_surface: rgb(0x1b, 0x20, 0x2d),
            border: rgb(0x24, 0x2a, 0x3a),
            border_subtle: rgb(0x1d, 0x22, 0x30),
            btn_idle: rgb(0x16, 0x1b, 0x26),
            btn_hover: rgb(0x20, 0x27, 0x37),
            btn_pressed: rgb(0x12, 0x16, 0x20),
            btn_primary: rgb(0x27, 0x32, 0x44),
            btn_primary_hover: rgb(0x32, 0x41, 0x58),
            btn_primary_pressed: rgb(0x1c, 0x24, 0x32),
            accent_border: rgb(0x4b, 0x61, 0x82),
            text_main: rgb(0xf3, 0xf4, 0xf6),
            text_secondary: rgb(0xd1, 0xd5, 0xdb),
            text_muted: rgb(0x8b, 0x94, 0xa6),
        },
        ThemePreset {
            key: "slate",
            label: "Slate Ice",
            bg_app: rgb(0x09, 0x0d, 0x16),
            bg_sidebar: rgb(0x0f, 0x17, 0x2a),
            bg_card: rgb(0x13, 0x1c, 0x31),
            bg_surface: rgb(0x1e, 0x29, 0x3b),
            border: rgb(0x28, 0x35, 0x48),
            border_subtle: rgb(0x1e, 0x29, 0x3b),
            btn_idle: rgb(0x15, 0x1f, 0x32),
            btn_hover: rgb(0x1e, 0x2b, 0x42),
            btn_pressed: rgb(0x0f, 0x17, 0x26),
            btn_primary: rgb(0x1d, 0x4e, 0xd8),
            btn_primary_hover: rgb(0x25, 0x63, 0xeb),
            btn_primary_pressed: rgb(0x1e, 0x40, 0xaf),
            accent_border: rgb(0x60, 0xa5, 0xfa),
            text_main: rgb(0xf8, 0xfa, 0xfc),
            text_secondary: rgb(0xcb, 0xd5, 0xe1),
            text_muted: rgb(0x94, 0xa3, 0xb8),
        },
        ThemePreset {
            key: "sand",
            label: "Sand Light",
            bg_app: rgb(0xf4, 0xf1, 0xea),
            bg_sidebar: rgb(0xeb, 0xe6, 0xdc),
            bg_card: rgb(0xff, 0xfd, 0xf9),
            bg_surface: rgb(0xf1, 0xec, 0xe2),
            border: rgb(0xd6, 0xcf, 0xc2),
            border_subtle: rgb(0xe2, 0xdc, 0xd0),
            btn_idle: rgb(0xf5, 0xf2, 0xeb),
            btn_hover: rgb(0xe7, 0xe1, 0xd5),
            btn_pressed: rgb(0xdd, 0xd5, 0xc7),
            btn_primary: rgb(0x2f, 0x3e, 0x46),
            btn_primary_hover: rgb(0x3f, 0x52, 0x5c),
            btn_primary_pressed: rgb(0x22, 0x2d, 0x33),
            accent_border: rgb(0x52, 0x79, 0x6f),
            text_main: rgb(0x18, 0x18, 0x1b),
            text_secondary: rgb(0x3f, 0x3f, 0x46),
            text_muted: rgb(0x71, 0x71, 0x7a),
        },
        ThemePreset {
            key: "forest",
            label: "Forest Night",
            bg_app: rgb(0x09, 0x11, 0x0e),
            bg_sidebar: rgb(0x0e, 0x19, 0x15),
            bg_card: rgb(0x12, 0x21, 0x1c),
            bg_surface: rgb(0x18, 0x2b, 0x24),
            border: rgb(0x23, 0x3b, 0x32),
            border_subtle: rgb(0x1a, 0x2d, 0x26),
            btn_idle: rgb(0x14, 0x24, 0x1e),
            btn_hover: rgb(0x1d, 0x33, 0x2b),
            btn_pressed: rgb(0x0f, 0x1c, 0x17),
            btn_primary: rgb(0x1f, 0x51, 0x3f),
            btn_primary_hover: rgb(0x29, 0x68, 0x51),
            btn_primary_pressed: rgb(0x16, 0x3b, 0x2e),
            accent_border: rgb(0x4d, 0x9b, 0x7c),
            text_main: rgb(0xec, 0xf5, 0xf1),
            text_secondary: rgb(0xc3, 0xd6, 0xce),
            text_muted: rgb(0x7f, 0x9a, 0x8f),
        },
        ThemePreset {
            key: "crimson",
            label: "Crimson Dusk",
            bg_app: rgb(0x12, 0x0b, 0x0e),
            bg_sidebar: rgb(0x1a, 0x10, 0x14),
            bg_card: rgb(0x21, 0x14, 0x19),
            bg_surface: rgb(0x2b, 0x1a, 0x21),
            border: rgb(0x3b, 0x24, 0x2d),
            border_subtle: rgb(0x2e, 0x1c, 0x23),
            btn_idle: rgb(0x23, 0x16, 0x1b),
            btn_hover: rgb(0x32, 0x1f, 0x27),
            btn_pressed: rgb(0x19, 0x0f, 0x13),
            btn_primary: rgb(0x6e, 0x27, 0x3b),
            btn_primary_hover: rgb(0x87, 0x31, 0x49),
            btn_primary_pressed: rgb(0x52, 0x1c, 0x2c),
            accent_border: rgb(0xb8, 0x54, 0x70),
            text_main: rgb(0xf8, 0xf1, 0xf3),
            text_secondary: rgb(0xdc, 0xc7, 0xce),
            text_muted: rgb(0x9e, 0x82, 0x8c),
        },
    ]
}

pub fn sync_activity(ui: &AppWindow, storage: &Storage) {
    if let Ok(summary) = storage.activity_summary() {
        let stats = slint::ModelRc::new(slint::VecModel::from(vec![
            crate::ActivityStat {
                label: "Contacts".into(),
                total: summary.contacts_count as i32,
                done: summary.contacts_count as i32,
            },
            crate::ActivityStat {
                label: "Gifts".into(),
                total: summary.gifts_total as i32,
                done: summary.gifts_done as i32,
            },
            crate::ActivityStat {
                label: "Lists".into(),
                total: summary.lists_total as i32,
                done: summary.lists_done as i32,
            },
        ]));

        ui.set_profile_activity(crate::ProfileActivity {
            contacts_count: summary.contacts_count as i32,
            gifts_total: summary.gifts_total as i32,
            gifts_done: summary.gifts_done as i32,
            lists_total: summary.lists_total as i32,
            lists_done: summary.lists_done as i32,
            db_path: summary.db_path.into(),
            stats,
        });
    }
}

pub fn normalize_theme_key(name: &str) -> &'static str {
    theme_presets()
        .iter()
        .find(|preset| preset.key == name)
        .map(|preset| preset.key)
        .unwrap_or("graphite")
}

pub fn apply_theme(ui: &AppWindow, name: &str) {
    let presets = theme_presets();
    let preset = presets
        .iter()
        .find(|p| p.key == name)
        .unwrap_or(&presets[0]);

    let theme = ui.global::<Theme>();
    theme.set_name(preset.key.into());
    theme.set_bg_app(preset.bg_app);
    theme.set_bg_sidebar(preset.bg_sidebar);
    theme.set_bg_card(preset.bg_card);
    theme.set_bg_surface(preset.bg_surface);
    theme.set_border(preset.border);
    theme.set_border_subtle(preset.border_subtle);
    theme.set_btn_idle(preset.btn_idle);
    theme.set_btn_hover(preset.btn_hover);
    theme.set_btn_pressed(preset.btn_pressed);
    theme.set_btn_primary(preset.btn_primary);
    theme.set_btn_primary_hover(preset.btn_primary_hover);
    theme.set_btn_primary_pressed(preset.btn_primary_pressed);
    theme.set_accent_border(preset.accent_border);
    theme.set_text_main(preset.text_main);
    theme.set_text_secondary(preset.text_secondary);
    theme.set_text_muted(preset.text_muted);
    ui.set_theme_name(preset.key.into());
}

pub fn pick_avatar_file() -> Option<PathBuf> {
    rfd::FileDialog::new()
        .add_filter("Images", &["png", "jpg", "jpeg", "webp", "gif"])
        .pick_file()
}

pub fn hydrate_ui(
    ui: &AppWindow,
    storage: &Storage,
    avatar_path: &Rc<RefCell<String>>,
    gif_player: &GifAvatarPlayer,
) {
    let record = storage.load_profile().unwrap_or_default();
    ui.set_profile_full_name(record.full_name.into());
    ui.set_profile_display_name(record.display_name.into());
    ui.set_profile_email(record.email.into());
    ui.set_profile_phone(record.phone.into());
    ui.set_profile_birth_date(record.birth_date.into());
    ui.set_profile_location(record.location.into());
    ui.set_profile_bio(record.bio.into());
    ui.set_compact_mode(record.compact_mode);
    ui.set_auto_lock(record.auto_lock);

    let theme_name = storage
        .get_setting("theme")
        .ok()
        .flatten()
        .unwrap_or_else(|| "graphite".to_string());
    apply_theme(ui, &theme_name);

    if !record.avatar_path.is_empty() {
        let path = Path::new(&record.avatar_path);
        let ui_weak = ui.as_weak();
        if set_avatar_from_path(&ui_weak, gif_player, path) {
            *avatar_path.borrow_mut() = record.avatar_path;
        }
    }
}

pub fn snapshot_ui(ui: &AppWindow, avatar_path: &str) -> ProfileRecord {
    ProfileRecord {
        full_name: ui.get_profile_full_name().into(),
        display_name: ui.get_profile_display_name().into(),
        email: ui.get_profile_email().into(),
        phone: ui.get_profile_phone().into(),
        birth_date: ui.get_profile_birth_date().into(),
        location: ui.get_profile_location().into(),
        bio: ui.get_profile_bio().into(),
        avatar_path: avatar_path.to_string(),
        compact_mode: ui.get_compact_mode(),
        auto_lock: ui.get_auto_lock(),
    }
}

pub fn apply_avatar(
    ui_weak: &Weak<AppWindow>,
    storage: &Rc<RefCell<Storage>>,
    avatar_path: &Rc<RefCell<String>>,
    gif_player: &GifAvatarPlayer,
    path: PathBuf,
) {
    if set_avatar_from_path(ui_weak, gif_player, &path) {
        let path_str = path.to_string_lossy().to_string();
        *avatar_path.borrow_mut() = path_str.clone();
        if let Some(ui) = ui_weak.upgrade() {
            let record = snapshot_ui(&ui, &path_str);
            let _ = storage.borrow().save_profile(&record);
        }
    }
}

pub fn clear_avatar(
    ui_weak: &Weak<AppWindow>,
    storage: &Rc<RefCell<Storage>>,
    avatar_path: &Rc<RefCell<String>>,
    gif_player: &GifAvatarPlayer,
) {
    gif_player.stop();
    avatar_path.borrow_mut().clear();
    if let Some(ui) = ui_weak.upgrade() {
        ui.set_profile_avatar(Image::default());
        ui.set_profile_has_avatar(false);
        let record = snapshot_ui(&ui, "");
        let _ = storage.borrow().save_profile(&record);
    }
}
