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
pub struct WallpaperCfg {
    pub kind: String,
    pub value: String,
}

impl Default for WallpaperCfg {
    fn default() -> Self {
        Self { kind: "anim".into(), value: "aurora".into() }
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
pub struct CardsCfg {
    pub clock: bool,
    pub clock24: bool,
    pub calendar: bool,
    pub music: bool,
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
pub struct DockCfg {
    pub enabled: bool,
    pub position: String,
    pub icon_size: u32,
    pub magnify: f32,
    pub opacity: f32,
    pub autohide: bool,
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
            apps: Vec::new(),
        }
    }
}

#[derive(Clone, Serialize, Deserialize, Debug, Default)]
pub struct CursorCfg {
    pub scheme: String,
    pub previous: BTreeMap<String, String>,
}

#[derive(Clone, Serialize, Deserialize, Debug, Default)]
pub struct AppearanceCfg {
    pub dark: bool,
    pub transparency: bool,
    pub desktop_icons: bool,
    pub taskbar_autohide: bool,
    pub taskbar_transparent: bool,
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
pub struct Config {
    pub schema: u32,
    pub wallpaper: WallpaperCfg,
    pub effects: EffectsCfg,
    pub cards: CardsCfg,
    pub music: MusicCfg,
    pub dock: DockCfg,
    pub cursor: CursorCfg,
    pub appearance: AppearanceCfg,
    pub general: GeneralCfg,
    pub presets: Vec<EffectPreset>,
}

impl Default for Config {
    fn default() -> Self {
        Self {
            schema: 1,
            wallpaper: WallpaperCfg::default(),
            effects: EffectsCfg { active: vec!["snow".into()], audio: false, opts: BTreeMap::new() },
            cards: CardsCfg { clock: true, clock24: true, calendar: false, music: false },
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
            general: GeneralCfg::default(),
            presets: Vec::new(),
        }
    }
}

impl Config {
    pub fn load(path: &PathBuf) -> Self {
        match std::fs::read_to_string(path) {
            Ok(text) => match serde_json::from_str::<Config>(&text) {
                Ok(cfg) => cfg,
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
        _ => EffectOpt::default(),
    }
}
