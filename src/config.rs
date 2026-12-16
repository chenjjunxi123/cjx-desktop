use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;
use std::path::PathBuf;

use crate::util::log;

#[derive(Clone, Serialize, Deserialize, Debug)]
pub struct Paths {
    #[serde(skip)]
    pub data: PathBuf,
    #[serde(skip)]
    pub wallpapers: PathBuf,
    #[serde(skip)]
    pub music: PathBuf,
    #[serde(skip)]
    pub icons: PathBuf,
    #[serde(skip)]
    pub cursors: PathBuf,
    #[serde(skip)]
    pub config_file: PathBuf,
}

impl Paths {
    pub fn init() -> Self {
        let base = std::env::var("CJX_DATA_DIR")
            .ok()
            .map(PathBuf::from)
            .unwrap_or_else(|| {
                let local = std::env::var("LOCALAPPDATA").unwrap_or_else(|_| ".".into());
                PathBuf::from(local).join("CJX desktop")
            });
        let paths = Paths {
            wallpapers: base.join("wallpapers"),
            music: base.join("music"),
            icons: base.join("icons"),
            cursors: base.join("cursors"),
            config_file: base.join("config.json"),
            data: base,
        };
        for d in [&paths.data, &paths.wallpapers, &paths.music, &paths.icons, &paths.cursors] {
            let _ = std::fs::create_dir_all(d);
        }
        let _ = std::fs::create_dir_all(paths.cursors.join("generated"));
        let _ = std::fs::create_dir_all(paths.cursors.join("imported"));
        let _ = std::fs::create_dir_all(paths.cursors.join("src"));
        paths.write_builtin_wallpapers();
        paths
    }

    fn write_builtin_wallpapers(&self) {
        for (name, bytes) in crate::server::BUILTIN_WALLPAPERS {
            let p = self.wallpapers.join(name);
            if !p.exists() {
                if let Err(e) = std::fs::write(&p, bytes) {
                    log(format!("写入内置壁纸失败 {}: {}", name, e));
                }
            }
        }
    }
}

#[derive(Clone, Serialize, Deserialize, Debug)]
#[serde(default)]
pub struct WallpaperCfg {
    pub kind: String,
    pub value: String,
    pub fit: String,
    pub speed: f32,
    pub muted: bool,
    pub volume: f32,
    pub brightness: f32,
    pub contrast: f32,
    pub saturation: f32,
    pub hue: f32,
    pub gamma: f32,
    pub pause_fullscreen: bool,
    pub pause_battery: bool,
}

impl Default for WallpaperCfg {
    fn default() -> Self {
        Self {
            kind: "anim".into(),
            value: "aurora".into(),
            fit: "cover".into(),
            speed: 1.0,
            muted: true,
            volume: 0.5,
            brightness: 100.0,
            contrast: 100.0,
            saturation: 100.0,
            hue: 0.0,
            gamma: 100.0,
            pause_fullscreen: true,
            pause_battery: false,
        }
    }
}

#[derive(Clone, Serialize, Deserialize, Debug)]
pub struct EffectOpt {
    pub count: u32,
    pub speed: f32,
    pub size: f32,
    pub color: String,
}

impl Default for EffectOpt {
    fn default() -> Self {
        Self { count: 120, speed: 1.0, size: 1.0, color: "#ffffff".into() }
    }
}

#[derive(Clone, Serialize, Deserialize, Debug, Default)]
pub struct EffectsCfg {
    pub active: Vec<String>,
    pub opts: BTreeMap<String, EffectOpt>,
    pub audio: bool,
}

#[derive(Clone, Serialize, Deserialize, Debug, Default)]
pub struct CardPos {
    pub x: f32,
    pub y: f32,
}

#[derive(Clone, Serialize, Deserialize, Debug)]
#[serde(default)]
pub struct CardsCfg {
    pub clock: bool,
    pub clock24: bool,
    pub calendar: bool,
    pub music: bool,
    pub weather: bool,
    pub monitor: bool,
    pub countdown: bool,
    pub notes: bool,
    pub todo: bool,
    pub app_folder: bool,
    pub dynamic_island: bool,
    pub material: String,
    pub scale: f32,
    pub countdown_target: String,
    pub countdown_title: String,
    pub notes_text: String,
    pub todo_text: String,
    pub folder_path: String,
    pub positions: BTreeMap<String, CardPos>,
}

impl Default for CardsCfg {
    fn default() -> Self {
        Self {
            clock: true,
            clock24: true,
            calendar: false,
            music: false,
            weather: true,
            monitor: false,
            countdown: false,
            notes: false,
            todo: false,
            app_folder: false,
            dynamic_island: true,
            material: "glass".into(),
            scale: 1.0,
            countdown_target: String::new(),
            countdown_title: "目标日".into(),
            notes_text: String::new(),
            todo_text: String::new(),
            folder_path: String::new(),
            positions: BTreeMap::new(),
        }
    }
}

#[derive(Clone, Serialize, Deserialize, Debug)]
pub struct MusicCfg {
    pub enabled: bool,
    pub track: String,
    pub lyrics: String,
    pub title: String,
}

impl Default for MusicCfg {
    fn default() -> Self {
        Self { enabled: false, track: String::new(), lyrics: String::new(), title: String::new() }
    }
}

#[derive(Clone, Serialize, Deserialize, Debug)]
pub struct DockApp {
    pub name: String,
    pub path: String,
    pub icon: String,
}

#[derive(Clone, Serialize, Deserialize, Debug)]
#[serde(default)]
pub struct DockCfg {
    pub enabled: bool,
    pub position: String,
    pub icon_size: u32,
    pub magnify: f32,
    pub opacity: f32,
    pub autohide: bool,
    pub theme: String,
    pub show_labels: bool,
    pub running_indicator: bool,
    pub recycle_bin: bool,
    pub apps: Vec<DockApp>,
}

impl Default for DockCfg {
    fn default() -> Self {
        Self {
            enabled: true,
            position: "bottom".into(),
            icon_size: 46,
            magnify: 1.55,
            opacity: 0.82,
            autohide: false,
            theme: "glass".into(),
            show_labels: false,
            running_indicator: true,
            recycle_bin: false,
            apps: Vec::new(),
        }
    }
}

#[derive(Clone, Serialize, Deserialize, Debug, PartialEq)]
#[serde(default)]
pub struct CursorCfg {
    pub scheme: String,
    pub previous: BTreeMap<String, String>,
    pub base_size: u32,
    pub trails: bool,
    pub shadow: bool,
    pub precision: bool,
    pub imported_file: String,
}

impl Default for CursorCfg {
    fn default() -> Self {
        Self {
            scheme: String::new(),
            previous: BTreeMap::new(),
            base_size: 32,
            trails: false,
            shadow: true,
            precision: true,
            imported_file: String::new(),
        }
    }
}

#[derive(Clone, Serialize, Deserialize, Debug, Default)]
pub struct AppearanceCfg {
    pub dark: bool,
    pub transparency: bool,
    pub desktop_icons: bool,
    pub taskbar_autohide: bool,
    pub taskbar_transparent: bool,
}

#[derive(Clone, Serialize, Deserialize, Debug, PartialEq)]
#[serde(default)]
pub struct ModsCfg {
    pub file_extensions: bool,
    pub hidden_files: bool,
    pub classic_menu: bool,
    pub taskbar_left: bool,
    pub disable_search: bool,
    pub disable_widgets: bool,
    pub fast_menu: bool,
    pub snap_assist: bool,
}

impl Default for ModsCfg {
    fn default() -> Self {
        Self {
            file_extensions: false,
            hidden_files: false,
            classic_menu: false,
            taskbar_left: false,
            disable_search: false,
            disable_widgets: false,
            fast_menu: false,
            snap_assist: true,
        }
    }
}

#[derive(Clone, Serialize, Deserialize, Debug, PartialEq)]
#[serde(default)]
pub struct WeatherCfg {
    pub enabled: bool,
    pub sync_effects: bool,
    pub auto_location: bool,
    pub city: String,
    pub latitude: f64,
    pub longitude: f64,
    pub refresh_minutes: u32,
}

impl Default for WeatherCfg {
    fn default() -> Self {
        Self {
            enabled: true,
            sync_effects: true,
            auto_location: true,
            city: String::new(),
            latitude: 0.0,
            longitude: 0.0,
            refresh_minutes: 30,
        }
    }
}

#[derive(Clone, Serialize, Deserialize, Debug, Default)]
pub struct GeneralCfg {
    pub autostart: bool,
    pub initialized: bool,
}

#[derive(Clone, Serialize, Deserialize, Debug, Default)]
pub struct EffectPreset {
    pub name: String,
    pub active: Vec<String>,
    pub opts: BTreeMap<String, EffectOpt>,
    pub audio: bool,
}

#[derive(Clone, Serialize, Deserialize, Debug)]
#[serde(default)]
pub struct Config {
    pub schema: u32,
    pub wallpaper: WallpaperCfg,
    pub effects: EffectsCfg,
    pub cards: CardsCfg,
    pub music: MusicCfg,
    pub dock: DockCfg,
    pub cursor: CursorCfg,
    pub appearance: AppearanceCfg,
    pub mods: ModsCfg,
    pub weather: WeatherCfg,
    pub general: GeneralCfg,
    pub presets: Vec<EffectPreset>,
}

impl Default for Config {
    fn default() -> Self {
        Self {
            schema: 2,
            wallpaper: WallpaperCfg::default(),
            effects: EffectsCfg { active: vec!["snow".into()], audio: false, opts: BTreeMap::new() },
            cards: CardsCfg::default(),
            music: MusicCfg::default(),
            dock: DockCfg::default(),
            cursor: CursorCfg::default(),
            appearance: AppearanceCfg {
                dark: true,
                transparency: true,
                desktop_icons: true,
                taskbar_autohide: false,
                taskbar_transparent: false,
            },
            mods: ModsCfg::default(),
            weather: WeatherCfg::default(),
            general: GeneralCfg::default(),
            presets: Vec::new(),
        }
    }
}

impl Config {
    pub fn load(path: &PathBuf) -> Self {
        match std::fs::read_to_string(path) {
            Ok(text) => match serde_json::from_str::<Config>(&text) {
                Ok(mut cfg) => {
                    cfg.schema = 2;
                    cfg
                }
                Err(e) => {
                    log(format!("配置解析失败，使用默认配置: {}", e));
                    let cfg = Config::default();
                    let _ = std::fs::write(path, serde_json::to_string_pretty(&cfg).unwrap_or_default());
                    cfg
                }
            },
            Err(_) => {
                let cfg = Config::default();
                let _ = std::fs::write(path, serde_json::to_string_pretty(&cfg).unwrap_or_default());
                cfg
            }
        }
    }

    pub fn save(&self, path: &PathBuf) {
        let tmp = path.with_extension("json.tmp");
        if let Ok(text) = serde_json::to_string_pretty(self) {
            if std::fs::write(&tmp, text).is_ok() {
                let _ = std::fs::remove_file(path);
                if let Err(e) = std::fs::rename(&tmp, path) {
                    log(format!("保存配置失败: {}", e));
                }
            }
        }
    }

    pub fn effect_opt(&self, id: &str) -> EffectOpt {
        self.effects.opts.get(id).cloned().unwrap_or_else(|| default_effect_opt(id))
    }
}

pub fn default_effect_opt(id: &str) -> EffectOpt {
    match id {
        "snow" => EffectOpt { count: 140, speed: 1.0, size: 1.0, color: "#ffffff".into() },
        "rain" => EffectOpt { count: 180, speed: 1.5, size: 1.0, color: "#a8d8ff".into() },
        "star" => EffectOpt { count: 100, speed: 0.5, size: 1.0, color: "#ffe9a8".into() },
        "sakura" => EffectOpt { count: 60, speed: 0.8, size: 1.0, color: "#ffb7d5".into() },
        "firefly" => EffectOpt { count: 50, speed: 0.7, size: 1.0, color: "#c8ff8a".into() },
        "hail" => EffectOpt { count: 55, speed: 1.8, size: 1.0, color: "#d9f3ff".into() },
        "dust" => EffectOpt { count: 170, speed: 1.0, size: 1.0, color: "#d7b778".into() },
        _ => EffectOpt::default(),
    }
}
