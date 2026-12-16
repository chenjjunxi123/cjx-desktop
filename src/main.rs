#![windows_subsystem = "windows"]

mod audio;
mod config;
mod cur;
mod desktop;
mod msvc_compat;
mod server;
mod sys;
mod tray;
mod util;
mod weather;

use std::collections::{BTreeMap, HashMap};
use std::path::PathBuf;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::Arc;

use serde_json::{json, Value};
use tao::dpi::{PhysicalPosition, PhysicalSize};
use tao::event::{Event, StartCause, WindowEvent};
use tao::event_loop::{ControlFlow, EventLoopBuilder, EventLoopProxy, EventLoopWindowTarget};
use tao::platform::windows::WindowExtWindows;
use tao::window::{Window, WindowBuilder, WindowId};
use wry::{WebContext, WebView, WebViewBuilder};
use windows::Win32::Foundation::HWND;

use config::{Config, DockApp, EffectPreset, Paths};
use tray::Tray;
use util::{base64_encode, json_str, log};

pub enum UserEvent {
    Ipc { id: WindowId, msg: String },
    Audio(Vec<f32>),
    StatsTick,
    WeatherTick,
    WeatherUpdated(weather::WeatherData),
    WeatherSearchResult { id: WindowId, result: Result<Vec<weather::Place>, String> },
    TrayShowMain,
    TrayToggleEffects,
    TrayQuit,
}

pub const VERSION: &str = "1.2.1";

static LAYER_VISIBLE: AtomicBool = AtomicBool::new(true);

struct App {
    paths: Paths,
    cfg: Config,
    prev_cfg: Config,
    port: u16,
    proxy: EventLoopProxy<UserEvent>,
    web_ctx: WebContext,
    main_id: WindowId,
    layer_id: Option<WindowId>,
    dock_id: Option<WindowId>,
    layer_supported: bool,
    windows: HashMap<WindowId, Window>,
    webviews: HashMap<WindowId, WebView>,
    stats: sys::Stats,
    stats_monitor: sys::StatsMonitor,
    layer_fps: u32,
    custom_cursor_src: Option<PathBuf>,
    custom_cursor_preview: Option<String>,
    weather: weather::WeatherData,
    weather_busy: bool,
    weather_last_attempt: Option<std::time::Instant>,
    wallpaper_paused: bool,
    tray: Option<Tray>,
    quit: bool,
    screen: (i32, i32),
}

impl App {
    fn new(
        proxy: EventLoopProxy<UserEvent>,
        paths: Paths,
        cfg: Config,
        port: u16,
        target: &EventLoopWindowTarget<UserEvent>,
    ) -> Result<Self, String> {
        let web_ctx = WebContext::new(Some(paths.data.join("webview")));
        let mut app = App {
            paths,
            prev_cfg: cfg.clone(),
            cfg,
            port,
            proxy,
            web_ctx,
            main_id: unsafe { std::mem::zeroed() },
            layer_id: None,
            dock_id: None,
            layer_supported: true,
            windows: HashMap::new(),
            webviews: HashMap::new(),
            stats: sys::Stats::default(),
            stats_monitor: sys::StatsMonitor::new(),
            layer_fps: 0,
            custom_cursor_src: None,
            custom_cursor_preview: None,
            weather: weather::WeatherData::default(),
            weather_busy: false,
            weather_last_attempt: None,
            wallpaper_paused: false,
            tray: None,
            quit: false,
            screen: sys::screen_size(),
        };

        // 首次启动：读取系统外观，准备默认 Dock 应用
        if !app.cfg.general.initialized {
            let (dark, transparency, icons, autohide) = sys::read_appearance();
            app.cfg.appearance.dark = dark;
            app.cfg.appearance.transparency = transparency;
            app.cfg.appearance.desktop_icons = icons;
            app.cfg.appearance.taskbar_autohide = autohide;
            app.cfg.dock.apps = default_dock_apps(&app.paths);
            if let Ok(home) = std::env::var("USERPROFILE") {
                let desktop = PathBuf::from(home).join("Desktop");
                if desktop.is_dir() {
                    app.cfg.cards.folder_path = desktop.to_string_lossy().to_string();
                }
            }
            app.cfg.general.initialized = true;
            app.cfg.general.autostart = autostart_registered();
            app.cfg.save(&app.paths.config_file);
        }

        log("初始化主窗口");
        app.create_main(target)?;
        log("初始化桌面层");
        app.create_layer(target)?;
        log("初始化 Dock");
        app.create_dock(target)?;
        log("窗口初始化完成");

        let icon_path = util::exe_dir().join("app.ico");
        app.tray = Tray::create(app.proxy.clone(), &icon_path);
        Ok(app)
    }

    fn url(&self, page: &str) -> String {
        format!("http://127.0.0.1:{}/{}", self.port, page)
    }

    fn make_webview(&mut self, window: &Window, url: &str, transparent: bool) -> Result<WebView, String> {
        let id = window.id();
        let proxy = self.proxy.clone();
        let mut builder = WebViewBuilder::new(window)
            .with_url(url)
            .with_autoplay(true)
            .with_transparent(transparent)
            .with_ipc_handler(move |req| {
                let _ = proxy.send_event(UserEvent::Ipc { id, msg: req.body().clone() });
            });
        if !transparent {
            builder = builder.with_background_color((11, 11, 16, 255));
        }
        builder
            .with_web_context(&mut self.web_ctx)
            .build()
            .map_err(|e| format!("WebView 初始化失败: {}\n请确认已安装 Microsoft Edge WebView2 运行时。", e))
    }

    fn create_main(&mut self, target: &EventLoopWindowTarget<UserEvent>) -> Result<(), String> {
        let window = WindowBuilder::new()
            .with_title("CJX desktop")
            .with_inner_size(tao::dpi::LogicalSize::new(1260.0, 780.0))
            .with_min_inner_size(tao::dpi::LogicalSize::new(1040.0, 680.0))
            .with_visible(!std::env::args().any(|a| a == "--autostart"))
            .build(target)
            .map_err(|e| format!("创建主窗口失败: {}", e))?;
        let (wl, wt, wr, wb) = sys::get_work_area();
        let size = window.outer_size();
        let x = wl + (((wr - wl) - size.width as i32) / 2).max(0);
        let y = wt + (((wb - wt) - size.height as i32) / 2).max(0);
        window.set_outer_position(PhysicalPosition::new(x, y));
        let hwnd = HWND(window.hwnd() as *mut std::ffi::c_void);
        sys::apply_titlebar_dark(hwnd, self.cfg.appearance.dark);
        let url = self.url("main");
        let webview = self.make_webview(&window, &url, false)?;
        self.main_id = window.id();
        self.windows.insert(window.id(), window);
        self.webviews.insert(self.main_id, webview);
        Ok(())
    }

    fn create_layer(&mut self, target: &EventLoopWindowTarget<UserEvent>) -> Result<(), String> {
        let (sw, sh) = sys::screen_size();
        let window = WindowBuilder::new()
            .with_title("CJX desktop layer")
            .with_decorations(false)
            .with_resizable(false)
            .with_transparent(false)
            .with_visible(false)
            .with_inner_size(PhysicalSize::new(sw, sh))
            .with_position(PhysicalPosition::new(0, 0))
            .build(target)
            .map_err(|e| format!("创建桌面层失败: {}", e))?;
        let hwnd = HWND(window.hwnd() as *mut std::ffi::c_void);
        sys::set_window_no_activate(hwnd);
        let url = self.url("layer");
        let webview = self.make_webview(&window, &url, false)?;
        let ok = desktop::attach_to_desktop(hwnd, sw, sh);
        self.layer_supported = ok;
        if ok {
            window.set_visible(true);
        }
        log(format!("桌面层挂载: {}", ok));
        self.layer_id = Some(window.id());
        self.windows.insert(window.id(), window);
        self.webviews.insert(self.layer_id.unwrap(), webview);
        Ok(())
    }

    fn dock_size(&self) -> (i32, i32) {
        let n = (self.cfg.dock.apps.len() + usize::from(self.cfg.dock.recycle_bin)).max(1) as i32;
        let icon = self.cfg.dock.icon_size as i32;
        let horizontal = matches!(self.cfg.dock.position.as_str(), "bottom" | "top");
        if horizontal {
            let step = icon + if self.cfg.dock.show_labels { 98 } else { 12 };
            ((28 * 2 + n * step + 8).max(150), icon + 58)
        } else {
            (icon + if self.cfg.dock.show_labels { 150 } else { 58 }, (28 * 2 + n * (icon + 12) + 8).max(150))
        }
    }

    fn create_dock(&mut self, target: &EventLoopWindowTarget<UserEvent>) -> Result<(), String> {
        if self.dock_id.is_some() {
            return Ok(());
        }
        let (w, h) = self.dock_size();
        let window = WindowBuilder::new()
            .with_title("CJX dock")
            .with_decorations(false)
            .with_resizable(false)
            .with_transparent(false)
            .with_always_on_top(true)
            .with_visible(true)
            .with_inner_size(tao::dpi::LogicalSize::new(w as f64, h as f64))
            .build(target)
            .map_err(|e| format!("创建 Dock 失败: {}", e))?;
        let hwnd = HWND(window.hwnd() as *mut std::ffi::c_void);
        sys::set_window_no_activate(hwnd);
        let url = self.url("dock");
        let webview = self.make_webview(&window, &url, false)?;
        self.dock_id = Some(window.id());
        self.windows.insert(window.id(), window);
        self.webviews.insert(self.dock_id.unwrap(), webview);
        self.layout_dock();
        Ok(())
    }

    fn destroy_dock(&mut self) {
        if let Some(id) = self.dock_id.take() {
            self.webviews.remove(&id);
            if let Some(w) = self.windows.remove(&id) {
                drop(w);
            }
        }
    }

    fn layout_dock(&self) {
        let Some(id) = self.dock_id else { return };
        let Some(window) = self.windows.get(&id) else { return };
        window.set_visible(self.cfg.dock.enabled);
        if !self.cfg.dock.enabled {
            return;
        }
        let (w, h) = self.dock_size();
        let (wl, wt, wr, wb) = sys::get_work_area();
        window.set_inner_size(tao::dpi::LogicalSize::new(w as f64, h as f64));
        let scale = window.scale_factor();
        let pw = (w as f64 * scale).round() as i32;
        let ph = (h as f64 * scale).round() as i32;
        let (x, y) = match self.cfg.dock.position.as_str() {
            "top" => (wl + ((wr - wl) - pw) / 2, wt + 8),
            "left" => (wl + 8, wt + ((wb - wt) - ph) / 2),
            "right" => (wr - pw - 8, wt + ((wb - wt) - ph) / 2),
            _ => (wl + ((wr - wl) - pw) / 2, wb - ph - 8),
        };
        window.set_outer_position(PhysicalPosition::new(x, y));
        sys::set_round_region(HWND(window.hwnd() as *mut std::ffi::c_void), pw, ph, (14.0 * scale) as i32);
    }

    fn build_state(&self) -> Value {
        let wallpaper_url = match self.cfg.wallpaper.kind.as_str() {
            "image" | "video" => Some(format!("/wallpaper/{}", self.cfg.wallpaper.value)),
            _ => None,
        };
        let music_url = if self.cfg.music.track.is_empty() {
            None
        } else {
            Some(format!("/music/{}", self.cfg.music.track))
        };
        let lyrics_text = if self.cfg.music.lyrics.is_empty() {
            String::new()
        } else {
            std::fs::read_to_string(self.paths.music.join(&self.cfg.music.lyrics)).unwrap_or_default()
        };
        let mut wallpapers = Vec::new();
        if let Ok(entries) = std::fs::read_dir(&self.paths.wallpapers) {
            let mut files: Vec<PathBuf> = entries
                .filter_map(|e| e.ok().map(|e| e.path()))
                .filter(|p| {
                    matches!(
                        p.extension().and_then(|e| e.to_str()).map(|s| s.to_ascii_lowercase()).as_deref(),
                        Some("jpg") | Some("jpeg") | Some("png") | Some("webp") | Some("bmp") | Some("mp4") | Some("webm")
                    )
                })
                .collect();
            files.sort_by_key(|p| std::cmp::Reverse(sys::file_mtime(p)));
            for p in files {
                let name = util::file_name(&p);
                let display = match builtin_wallpaper_name(&name) {
                    Some(n) => n.to_string(),
                    None => p.file_stem().map(|s| s.to_string_lossy().to_string()).unwrap_or_else(|| name.clone()),
                };
                let kind = if name.ends_with(".mp4") || name.ends_with(".webm") { "video" } else { "image" };
                wallpapers.push(json!({
                    "file": name,
                    "name": display,
                    "kind": kind,
                    "builtin": builtin_wallpaper_name(&name).is_some(),
                    "url": format!("/wallpaper/{}", name),
                }));
            }
        }
        let running = sys::running_process_names();
        let dock_running: Vec<bool> = self.cfg.dock.apps.iter().map(|app| {
            PathBuf::from(&app.path)
                .file_name()
                .map(|n| n.to_string_lossy().to_ascii_lowercase())
                .map(|n| running.contains(&n))
                .unwrap_or(false)
        }).collect();
        let folder_items = folder_items(&self.cfg.cards.folder_path);
        json!({
            "config": self.cfg,
            "version": VERSION,
            "dataDir": self.paths.data.to_string_lossy(),
            "exeDir": util::exe_dir().to_string_lossy(),
            "isAutostart": autostart_registered(),
            "layerSupported": self.layer_supported,
            "wallpaperUrl": wallpaper_url,
            "musicUrl": music_url,
            "lyricsText": lyrics_text,
            "wallpapers": wallpapers,
            "stats": self.stats,
            "weather": self.weather,
            "dockRunning": dock_running,
            "folderItems": folder_items,
            "wallpaperPaused": self.wallpaper_paused,
            "layerFps": self.layer_fps,
            "cursorImage": self.custom_cursor_preview,
            "cursorImagePath": self.custom_cursor_src.as_ref().map(|p| p.to_string_lossy().to_string()),
            "free": true,
        })
    }

    fn push_state(&self) {
        let state = self.build_state();
        let js = format!("window.CJX && CJX.onState({});", state);
        for webview in self.webviews.values() {
            let _ = webview.evaluate_script(&js);
        }
    }

    fn push_state_to(&self, id: WindowId) {
        if let Some(webview) = self.webviews.get(&id) {
            let state = self.build_state();
            let js = format!("window.CJX && CJX.onState({});", state);
            let _ = webview.evaluate_script(&js);
        }
    }

    fn request_weather(&mut self, force: bool) {
        if !self.cfg.weather.enabled {
            self.weather_busy = false;
            self.weather = weather::WeatherData {
                loading: false,
                condition: "真实天气已关闭".into(),
                ..weather::WeatherData::default()
            };
            self.push_state();
            return;
        }
        if self.weather_busy {
            return;
        }
        if !force {
            let wait = std::time::Duration::from_secs(self.cfg.weather.refresh_minutes.clamp(5, 240) as u64 * 60);
            if self.weather_last_attempt.map(|t| t.elapsed() < wait).unwrap_or(false) {
                return;
            }
        }
        self.weather_busy = true;
        self.weather_last_attempt = Some(std::time::Instant::now());
        self.weather.loading = true;
        self.push_state();
        let proxy = self.proxy.clone();
        let cfg = self.cfg.weather.clone();
        std::thread::spawn(move || {
            let data = weather::fetch(&cfg);
            let _ = proxy.send_event(UserEvent::WeatherUpdated(data));
        });
    }

    fn toast(&self, id: WindowId, message: &str) {
        if let Some(webview) = self.webviews.get(&id) {
            let js = format!("window.CJX && CJX.toast({});", serde_json::to_string(message).unwrap_or_default());
            let _ = webview.evaluate_script(&js);
        }
    }

    fn set_config_path(&mut self, path: &str, value: Value) -> bool {
        if self.set_config_path_raw(path, value) {
            self.after_config_change();
            true
        } else {
            false
        }
    }

    fn set_config_path_raw(&mut self, path: &str, value: Value) -> bool {
        let mut v = match serde_json::to_value(&self.cfg) {
            Ok(v) => v,
            Err(_) => return false,
        };
        let parts: Vec<&str> = path.split('.').filter(|s| !s.is_empty()).collect();
        if parts.is_empty() || !insert_json_path(&mut v, &parts, value) {
            return false;
        }
        match serde_json::from_value::<Config>(v) {
            Ok(cfg) => {
                self.cfg = cfg;
                true
            }
            Err(e) => {
                log(format!("配置写入校验失败 {}: {}", path, e));
                false
            }
        }
    }

    fn after_config_change(&mut self) {
        let old = self.prev_cfg.clone();
        if self.cfg.appearance.dark != old.appearance.dark {
            sys::set_dark_mode(self.cfg.appearance.dark);
            if let Some(window) = self.windows.get(&self.main_id) {
                sys::apply_titlebar_dark(HWND(window.hwnd() as *mut std::ffi::c_void), self.cfg.appearance.dark);
            }
        }
        if self.cfg.appearance.transparency != old.appearance.transparency {
            sys::set_transparency(self.cfg.appearance.transparency);
        }
        if self.cfg.appearance.desktop_icons != old.appearance.desktop_icons {
            sys::set_desktop_icons(self.cfg.appearance.desktop_icons);
        }
        if self.cfg.appearance.taskbar_autohide != old.appearance.taskbar_autohide {
            sys::set_taskbar_autohide(self.cfg.appearance.taskbar_autohide);
        }
        if self.cfg.appearance.taskbar_transparent != old.appearance.taskbar_transparent {
            sys::set_taskbar_transparent(self.cfg.appearance.taskbar_transparent);
        }
        if self.cfg.general.autostart != old.general.autostart {
            let exe = std::env::current_exe().unwrap_or_default();
            sys::set_autostart(self.cfg.general.autostart, &exe);
        }
        if self.cfg.mods != old.mods {
            sys::apply_mods(&self.cfg.mods, &old.mods);
        }
        if self.cfg.cursor.base_size != old.cursor.base_size
            || self.cfg.cursor.trails != old.cursor.trails
            || self.cfg.cursor.shadow != old.cursor.shadow
            || self.cfg.cursor.precision != old.cursor.precision
        {
            sys::apply_cursor_options(&self.cfg.cursor);
        }
        let weather_changed = self.cfg.weather != old.weather;
        self.cfg.save(&self.paths.config_file);
        self.prev_cfg = self.cfg.clone();
        self.layout_dock();
        self.push_state();
        if weather_changed {
            self.request_weather(true);
        }
    }

    fn handle_ipc(&mut self, id: WindowId, msg: &str, target: &EventLoopWindowTarget<UserEvent>) {
        let v: Value = match serde_json::from_str(msg) {
            Ok(v) => v,
            Err(_) => return,
        };
        let action = v.get("action").and_then(|a| a.as_str()).unwrap_or("");
        match action {
            "ready" | "get_state" => self.push_state_to(id),
            "weather_refresh" => self.request_weather(true),
            "weather_search" => {
                let query = json_str(&v, "query").unwrap_or_default();
                let proxy = self.proxy.clone();
                std::thread::spawn(move || {
                    let result = weather::search_places(&query);
                    let _ = proxy.send_event(UserEvent::WeatherSearchResult { id, result });
                });
            }
            "weather_set_city" => {
                if let Some(place) = v.get("place") {
                    let lat = place.get("latitude").and_then(Value::as_f64).unwrap_or(999.0);
                    let lon = place.get("longitude").and_then(Value::as_f64).unwrap_or(999.0);
                    let name = place.get("name").and_then(Value::as_str).unwrap_or("").trim();
                    if !name.is_empty() && (-90.0..=90.0).contains(&lat) && (-180.0..=180.0).contains(&lon) {
                        self.cfg.weather.auto_location = false;
                        self.cfg.weather.city = name.to_string();
                        self.cfg.weather.latitude = lat;
                        self.cfg.weather.longitude = lon;
                        self.after_config_change();
                        self.toast(id, "天气地点已更新");
                    }
                }
            }
            "card_move" => {
                if let Some(card) = json_str(&v, "card") {
                    if matches!(card.as_str(), "clock" | "calendar" | "music" | "weather" | "monitor" | "countdown" | "notes" | "todo" | "folder" | "island") {
                        let x = v.get("x").and_then(Value::as_f64).unwrap_or(0.0).clamp(0.0, 95.0) as f32;
                        let y = v.get("y").and_then(Value::as_f64).unwrap_or(0.0).clamp(0.0, 95.0) as f32;
                        self.cfg.cards.positions.insert(card, config::CardPos { x, y });
                        self.cfg.save(&self.paths.config_file);
                        self.prev_cfg = self.cfg.clone();
                    }
                }
            }
            "folder_launch" => {
                if let Some(path) = json_str(&v, "path") {
                    let root = std::fs::canonicalize(&self.cfg.cards.folder_path).ok();
                    let target = std::fs::canonicalize(path).ok();
                    if let (Some(root), Some(target)) = (root, target) {
                        if target.starts_with(root) {
                            sys::launch(&target.to_string_lossy());
                        }
                    }
                }
            }
            "open_folder" => {
                let path = self.cfg.cards.folder_path.clone();
                if std::path::Path::new(&path).is_dir() {
                    sys::launch(&path);
                } else {
                    self.toast(id, "请先在桌面组件中设置有效文件夹");
                }
            }
            "set" => {
                if let (Some(path), Some(value)) = (json_str(&v, "path"), v.get("value").cloned()) {
                    self.set_config_path(&path, value);
                }
            }
            "batch_set" => {
                if let Some(items) = v.get("items").and_then(|x| x.as_array()) {
                    let mut changed = false;
                    for item in items {
                        if let (Some(path), Some(value)) = (json_str(item, "path"), item.get("value").cloned()) {
                            changed |= self.set_config_path_raw(&path, value);
                        }
                    }
                    if changed {
                        self.after_config_change();
                    }
                }
            }
            "effect_toggle" => {
                if let Some(effect) = json_str(&v, "effect") {
                    let mut active = self.cfg.effects.active.clone();
                    if active.iter().any(|e| e == &effect) {
                        active.retain(|e| e != &effect);
                    } else {
                        active.push(effect);
                    }
                    self.cfg.effects.active = active;
                    self.after_config_change();
                }
            }
            "effect_opt" => {
                if let (Some(effect), Some(key), Some(value)) = (json_str(&v, "effect"), json_str(&v, "key"), v.get("value")) {
                    let mut opt = self.cfg.effect_opt(&effect);
                    match key.as_str() {
                        "count" => opt.count = value.as_u64().unwrap_or(opt.count as u64) as u32,
                        "speed" => opt.speed = value.as_f64().unwrap_or(opt.speed as f64) as f32,
                        "size" => opt.size = value.as_f64().unwrap_or(opt.size as f64) as f32,
                        "color" => opt.color = value.as_str().unwrap_or(&opt.color).to_string(),
                        _ => {}
                    }
                    self.cfg.effects.opts.insert(effect.clone(), opt);
                    // 调整参数时自动启用该特效
                    if !self.cfg.effects.active.iter().any(|e| e == &effect) {
                        self.cfg.effects.active.push(effect);
                    }
                    self.after_config_change();
                }
            }
            "preset_save" => {
                let name = json_str(&v, "name").unwrap_or_else(|| format!("特效组合 {}", self.cfg.presets.len() + 1));
                self.cfg.presets.push(EffectPreset {
                    name,
                    active: self.cfg.effects.active.clone(),
                    opts: self.cfg.effects.opts.clone(),
                    audio: self.cfg.effects.audio,
                });
                self.after_config_change();
                self.toast(id, "已保存到特效库");
            }
            "preset_apply" => {
                if let Some(index) = v.get("index").and_then(|x| x.as_u64()).map(|x| x as usize) {
                    if let Some(p) = self.cfg.presets.get(index).cloned() {
                        self.cfg.effects.active = p.active;
                        self.cfg.effects.opts = p.opts;
                        self.cfg.effects.audio = p.audio;
                        self.after_config_change();
                        self.toast(id, "已应用特效组合");
                    }
                }
            }
            "preset_delete" => {
                if let Some(index) = v.get("index").and_then(|x| x.as_u64()).map(|x| x as usize) {
                    if index < self.cfg.presets.len() {
                        self.cfg.presets.remove(index);
                        self.after_config_change();
                    }
                }
            }
            "apply_wallpaper" => {
                if let (Some(kind), Some(value)) = (json_str(&v, "kind"), json_str(&v, "value")) {
                    self.cfg.wallpaper.kind = kind;
                    self.cfg.wallpaper.value = value;
                    self.after_config_change();
                    self.toast(id, "壁纸已切换");
                }
            }
            "pick_wallpaper" => {
                let kind = json_str(&v, "kind").unwrap_or_else(|| "image".into());
                let (filter, title) = if kind == "video" {
                    ("视频文件\0*.mp4;*.webm\0所有文件\0*.*\0\0", "选择动态壁纸视频")
                } else {
                    ("图片文件\0*.jpg;*.jpeg;*.png;*.webp;*.bmp\0所有文件\0*.*\0\0", "选择壁纸图片")
                };
                let owner = self.main_hwnd();
                let files = sys::open_files(owner, title, filter, false);
                if let Some(src) = files.first() {
                    if let Some(name) = self.import_to_wallpapers(src) {
                        self.cfg.wallpaper.kind = kind.clone();
                        self.cfg.wallpaper.value = name;
                        self.after_config_change();
                        self.toast(id, "壁纸已导入并应用");
                    }
                }
            }
            "set_system_wallpaper" => {
                if let Some(file) = json_str(&v, "file") {
                    let path = self.paths.wallpapers.join(&file);
                    if path.is_file() {
                        if file.ends_with(".mp4") || file.ends_with(".webm") {
                            self.toast(id, "视频不能设为系统静态壁纸");
                        } else if sys::set_wallpaper(&path) {
                            self.toast(id, "已设为系统壁纸");
                        } else {
                            self.toast(id, "设置系统壁纸失败");
                        }
                    }
                }
            }
            "delete_wallpaper" => {
                if let Some(file) = json_str(&v, "file") {
                    if builtin_wallpaper_name(&file).is_none() {
                        let _ = std::fs::remove_file(self.paths.wallpapers.join(&file));
                        if self.cfg.wallpaper.value == file {
                            self.cfg.wallpaper.kind = "anim".into();
                            self.cfg.wallpaper.value = "aurora".into();
                        }
                        self.after_config_change();
                    }
                }
            }
            "pick_music" => {
                let owner = self.main_hwnd();
                let files = sys::open_files(owner, "选择音乐文件", "音频文件\0*.mp3;*.wav;*.flac;*.m4a;*.ogg\0所有文件\0*.*\0\0", false);
                if let Some(src) = files.first() {
                    if let Some(name) = self.import_music(src) {
                        self.cfg.music.track = name.clone();
                        self.cfg.music.title = src.file_stem().map(|s| s.to_string_lossy().to_string()).unwrap_or_default();
                        self.cfg.music.enabled = true;
                        self.cfg.cards.music = true;
                        // 自动匹配同名歌词
                        let lrc = src.with_extension("lrc");
                        if lrc.is_file() {
                            if let Some(lrc_name) = self.import_music(&lrc) {
                                self.cfg.music.lyrics = lrc_name;
                            }
                        } else {
                            self.cfg.music.lyrics.clear();
                        }
                        self.after_config_change();
                        self.toast(id, "音乐已添加");
                    }
                }
            }
            "pick_lyrics" => {
                let owner = self.main_hwnd();
                let files = sys::open_files(owner, "选择歌词文件（.lrc）", "歌词文件\0*.lrc\0所有文件\0*.*\0\0", false);
                if let Some(src) = files.first() {
                    if let Some(name) = self.import_music(src) {
                        self.cfg.music.lyrics = name;
                        self.after_config_change();
                        self.toast(id, "歌词已导入");
                    }
                }
            }
            "clear_music" => {
                self.cfg.music = config::MusicCfg::default();
                self.cfg.cards.music = false;
                self.after_config_change();
            }
            "dock_add" => {
                let owner = self.main_hwnd();
                let files = sys::open_files(
                    owner,
                    "选择要添加到 Dock 的应用",
                    "应用\0*.exe;*.lnk;*.bat;*.cmd\0所有文件\0*.*\0\0",
                    true,
                );
                let mut added = 0;
                for f in files {
                    if let Some(app) = self.make_dock_app(&f) {
                        self.cfg.dock.apps.push(app);
                        added += 1;
                    }
                }
                if added > 0 {
                    self.after_config_change();
                    self.toast(id, &format!("已添加 {} 个应用", added));
                }
            }
            "dock_remove" => {
                if let Some(index) = v.get("index").and_then(|x| x.as_u64()).map(|x| x as usize) {
                    if index < self.cfg.dock.apps.len() {
                        self.cfg.dock.apps.remove(index);
                        self.after_config_change();
                    }
                }
            }
            "dock_move" => {
                let from = v.get("from").and_then(|x| x.as_u64()).map(|x| x as usize);
                let to = v.get("to").and_then(|x| x.as_u64()).map(|x| x as usize);
                if let (Some(from), Some(to)) = (from, to) {
                    if from < self.cfg.dock.apps.len() && to < self.cfg.dock.apps.len() && from != to {
                        let app = self.cfg.dock.apps.remove(from);
                        self.cfg.dock.apps.insert(to, app);
                        self.after_config_change();
                    }
                }
            }
            "dock_launch" => {
                if let Some(index) = v.get("index").and_then(|x| x.as_u64()).map(|x| x as usize) {
                    if let Some(app) = self.cfg.dock.apps.get(index) {
                        sys::launch(&app.path);
                    }
                }
            }
            "dock_recycle" => sys::launch("shell:RecycleBinFolder"),
            "restart_explorer" => {
                sys::restart_explorer();
                self.toast(id, "资源管理器已重新启动");
            }
            "mods_restore" => {
                self.cfg.mods = config::ModsCfg::default();
                self.after_config_change();
                self.toast(id, "系统模组已恢复默认");
            }
            "cursor_import_file" => {
                let owner = self.main_hwnd();
                let files = sys::open_files(owner, "导入 Windows 指针", "鼠标指针\0*.cur;*.ani\0所有文件\0*.*\0\0", false);
                if let Some(src) = files.first() {
                    let ext = src.extension().and_then(|e| e.to_str()).unwrap_or("").to_ascii_lowercase();
                    if matches!(ext.as_str(), "cur" | "ani") {
                        let stamp = std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).map(|d| d.as_millis()).unwrap_or(0);
                        let name = format!("pointer-{stamp}.{ext}");
                        let out = self.paths.cursors.join("imported").join(&name);
                        if std::fs::copy(src, &out).is_ok() {
                            if self.cfg.cursor.previous.is_empty() {
                                self.cfg.cursor.previous = sys::cursor_registry_values();
                            }
                            let mut values = BTreeMap::new();
                            let path = out.to_string_lossy().to_string();
                            values.insert("Arrow".to_string(), path.clone());
                            values.insert("Hand".to_string(), path);
                            sys::apply_cursor_values(&values);
                            self.cfg.cursor.scheme = "imported".into();
                            self.cfg.cursor.imported_file = name;
                            self.cfg.save(&self.paths.config_file);
                            self.prev_cfg = self.cfg.clone();
                            self.push_state();
                            self.toast(id, "指针文件已导入并应用");
                        }
                    }
                }
            }
            "cursor_apply" => {
                let scheme = json_str(&v, "scheme").unwrap_or_default();
                let images = v.get("images").and_then(|x| x.as_object()).cloned().unwrap_or_default();
                let hotspots = v.get("hotspots").and_then(|x| x.as_object()).cloned().unwrap_or_default();
                if images.is_empty() {
                    self.toast(id, "指针数据为空");
                } else {
                    let dir = self.paths.cursors.join("generated").join(&scheme);
                    let _ = std::fs::create_dir_all(&dir);
                    let mut values = std::collections::BTreeMap::new();
                    let mut ok_count = 0;
                    for (kind, data) in images.iter() {
                        if let Some(url) = data.as_str() {
                            if let Some(bytes) = util::base64_decode(url) {
                                let out = dir.join(format!("{}.cur", kind));
                                let hotspot = hotspots
                                    .get(kind)
                                    .and_then(|x| x.as_array())
                                    .map(|a| {
                                        (
                                            a.first().and_then(|n| n.as_u64()).unwrap_or(0) as u32,
                                            a.get(1).and_then(|n| n.as_u64()).unwrap_or(0) as u32,
                                        )
                                    })
                                    .unwrap_or((0, 0));
                                if cur::write_cur(&bytes, hotspot, &out).is_ok() {
                                    values.insert(kind.clone(), out.to_string_lossy().to_string());
                                    ok_count += 1;
                                }
                            }
                        }
                    }
                    if ok_count == 0 {
                        self.toast(id, "生成指针失败");
                    } else {
                        if self.cfg.cursor.previous.is_empty() {
                            self.cfg.cursor.previous = sys::cursor_registry_values();
                        }
                        sys::apply_cursor_values(&values);
                        self.cfg.cursor.scheme = scheme;
                        self.cfg.save(&self.paths.config_file);
                        self.prev_cfg = self.cfg.clone();
                        self.push_state();
                        self.toast(id, "指针方案已应用");
                    }
                }
            }
            "cursor_pick_image" => {
                let owner = self.main_hwnd();
                let files = sys::open_files(owner, "选择指针图片（PNG）", "图片文件\0*.png;*.jpg;*.jpeg;*.webp;*.bmp\0所有文件\0*.*\0\0", false);
                if let Some(src) = files.first() {
                    let ext = src.extension().and_then(|e| e.to_str()).unwrap_or("png").to_ascii_lowercase();
                    let dest = self.paths.cursors.join("src").join(format!("custom.{}", ext));
                    if std::fs::copy(src, &dest).is_ok() {
                        let bytes = std::fs::read(&dest).unwrap_or_default();
                        self.custom_cursor_preview = Some(format!("data:image/{};base64,{}", if ext == "png" { "png" } else { "jpeg" }, base64_encode(&bytes)));
                        self.custom_cursor_src = Some(dest);
                        self.push_state();
                        self.toast(id, "已载入图片，点击预览图设置热点");
                    }
                }
            }
            "cursor_apply_custom" => {
                let Some(src) = self.custom_cursor_src.clone() else {
                    self.toast(id, "请先选择图片");
                    return;
                };
                let hx = v.get("x").and_then(|x| x.as_f64()).unwrap_or(0.0).clamp(0.0, 1.0);
                let hy = v.get("y").and_then(|y| y.as_f64()).unwrap_or(0.0).clamp(0.0, 1.0);
                let bytes = match std::fs::read(&src) {
                    Ok(b) => b,
                    Err(_) => return,
                };
                // 计算实际尺寸用于热点
                let size = image::load_from_memory(&bytes).map(|i| i.width()).unwrap_or(64) as f32;
                let dir = self.paths.cursors.join("generated").join("custom");
                let _ = std::fs::create_dir_all(&dir);
                let out = dir.join("Arrow.cur");
                let hotspot = ((hx * size as f64) as u32, (hy * size as f64) as u32);
                if cur::write_cur(&bytes, hotspot, &out).is_err() {
                    self.toast(id, "生成指针失败");
                    return;
                }
                let mut values = std::collections::BTreeMap::new();
                values.insert("Arrow".to_string(), out.to_string_lossy().to_string());
                let hand = dir.join("Hand.cur");
                if cur::write_cur(&bytes, hotspot, &hand).is_ok() {
                    values.insert("Hand".to_string(), hand.to_string_lossy().to_string());
                }
                if self.cfg.cursor.previous.is_empty() {
                    self.cfg.cursor.previous = sys::cursor_registry_values();
                }
                sys::apply_cursor_values(&values);
                self.cfg.cursor.scheme = "custom".into();
                self.cfg.save(&self.paths.config_file);
                self.prev_cfg = self.cfg.clone();
                self.push_state();
                self.toast(id, "自定义指针已应用");
            }
            "cursor_restore" => {
                let values = if self.cfg.cursor.previous.is_empty() {
                    sys::default_cursor_values()
                } else {
                    self.cfg.cursor.previous.clone()
                };
                sys::apply_cursor_values(&values);
                self.cfg.cursor.scheme = "default".into();
                self.cfg.cursor.imported_file.clear();
                self.cfg.save(&self.paths.config_file);
                self.prev_cfg = self.cfg.clone();
                self.push_state();
                self.toast(id, "已恢复系统默认指针");
            }
            "theme_export" => {
                let owner = self.main_hwnd();
                if let Some(path) = sys::save_file(owner, "导出主题包", "CJX 主题包\0*.cjxtheme\0JSON\0*.json\0\0", "我的主题.cjxtheme", "cjxtheme") {
                    if let Ok(text) = serde_json::to_string_pretty(&self.cfg) {
                        if std::fs::write(&path, text).is_ok() {
                            self.toast(id, "主题包已导出");
                        }
                    }
                }
            }
            "theme_import" => {
                let owner = self.main_hwnd();
                let files = sys::open_files(owner, "导入主题包", "CJX 主题包\0*.cjxtheme;*.json\0所有文件\0*.*\0\0", false);
                if let Some(path) = files.first() {
                    match std::fs::read_to_string(path).ok().and_then(|t| serde_json::from_str::<Config>(&t).ok()) {
                        Some(mut cfg) => {
                            cfg.general.autostart = self.cfg.general.autostart;
                            cfg.general.initialized = true;
                            self.cfg = cfg;
                            self.after_config_change();
                            self.toast(id, "主题包已导入");
                        }
                        None => self.toast(id, "主题包格式不正确"),
                    }
                }
            }
            "open_data_dir" => {
                sys::launch(&self.paths.data.to_string_lossy());
            }
            "open_main" => {
                if let Some(window) = self.windows.get(&self.main_id) {
                    window.set_visible(true);
                    window.set_focus();
                }
                if let Some(page) = json_str(&v, "page") {
                    if let Some(webview) = self.webviews.get(&self.main_id) {
                        let js = format!("window.CJX && CJX.goto({});", serde_json::to_string(&page).unwrap_or_default());
                        let _ = webview.evaluate_script(&js);
                    }
                }
            }
            "hide_main" => {
                if let Some(window) = self.windows.get(&self.main_id) {
                    window.set_visible(false);
                }
            }
            "reset_defaults" => {
                let cursor_values = if self.cfg.cursor.previous.is_empty() {
                    sys::default_cursor_values()
                } else {
                    self.cfg.cursor.previous.clone()
                };
                sys::apply_cursor_values(&cursor_values);
                let autostart = self.cfg.general.autostart;
                let mut cfg = Config::default();
                cfg.general.autostart = autostart;
                cfg.general.initialized = true;
                self.cfg = cfg;
                self.after_config_change();
                self.toast(id, "已恢复默认设置");
            }
            "layer_fps" => {
                if let Some(fps) = v.get("value").and_then(|x| x.as_u64()) {
                    self.layer_fps = fps as u32;
                }
            }
            "quit" => {
                self.tray = None;
                self.quit = true;
            }
            "layer_context" => {
                if let Some(action) = json_str(&v, "value") {
                    match action.as_str() {
                        "open_main" => {
                            if let Some(window) = self.windows.get(&self.main_id) {
                                window.set_visible(true);
                                window.set_focus();
                            }
                        }
                        "refresh" => {
                            if let Some(webview) = self.webviews.get(&id) {
                                let _ = webview.evaluate_script("location.reload();");
                            }
                        }
                        "quit" => {
                            self.tray = None;
                            self.quit = true;
                        }
                        _ => {}
                    }
                }
            }
            _ => {}
        }
        let _ = target;
    }

    fn main_hwnd(&self) -> HWND {
        self.windows
            .get(&self.main_id)
            .map(|w| HWND(w.hwnd() as *mut std::ffi::c_void))
            .unwrap_or(HWND::default())
    }

    fn import_to_wallpapers(&self, src: &std::path::Path) -> Option<String> {
        let ext = src.extension()?.to_string_lossy().to_ascii_lowercase();
        let stem = src.file_stem().map(|s| s.to_string_lossy().to_string()).unwrap_or_else(|| "wallpaper".into());
        let safe: String = stem
            .chars()
            .map(|c| if c.is_alphanumeric() || c == '-' || c == '_' { c } else { '_' })
            .collect();
        let stamp = std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .map(|d| d.as_millis())
            .unwrap_or(0);
        let name = format!("{}-{}.{}", safe, stamp, ext);
        std::fs::copy(src, self.paths.wallpapers.join(&name)).ok()?;
        Some(name)
    }

    fn import_music(&self, src: &std::path::Path) -> Option<String> {
        let ext = src.extension()?.to_string_lossy().to_ascii_lowercase();
        let stem = src.file_stem().map(|s| s.to_string_lossy().to_string()).unwrap_or_else(|| "track".into());
        let stamp = std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .map(|d| d.as_millis())
            .unwrap_or(0);
        let safe: String = stem
            .chars()
            .map(|c| if c.is_alphanumeric() || c == '-' || c == '_' { c } else { '_' })
            .collect();
        let name = format!("{}-{}.{}", safe, stamp, ext);
        std::fs::copy(src, self.paths.music.join(&name)).ok()?;
        Some(name)
    }

    fn make_dock_app(&self, path: &std::path::Path) -> Option<DockApp> {
        let target = resolve_shortcut_target(path).unwrap_or_else(|| path.to_path_buf());
        let name = target
            .file_stem()
            .map(|s| s.to_string_lossy().to_string())
            .unwrap_or_else(|| util::file_name(&target));
        let icon_file = format!("{}-{:x}.png", sanitize(&name), hash_str(&target.to_string_lossy()));
        let icon_path = self.paths.icons.join(&icon_file);
        let extracted = sys::extract_icon(&target.to_string_lossy(), &icon_path);
        Some(DockApp {
            name,
            path: target.to_string_lossy().to_string(),
            icon: if extracted { icon_file } else { String::new() },
        })
    }

    fn on_window_event(&mut self, id: WindowId, event: &WindowEvent) {
        if let WindowEvent::CloseRequested = event {
            if id == self.main_id {
                // 主窗口关闭 = 收进托盘，进程继续提供桌面特效
                if let Some(window) = self.windows.get(&id) {
                    window.set_visible(false);
                }
            }
            // 桌面层与 Dock 不允许被关闭，否则窗口销毁后特效与 Dock 会永久消失
            if Some(id) == self.layer_id || Some(id) == self.dock_id {
                log("忽略桌面层 / Dock 的关闭请求");
            }
        }
    }

    /// 分辨率、缩放或多显示器变化后重新贴合桌面层与 Dock
    fn check_screen_change(&mut self) {
        let now = sys::screen_size();
        if now == self.screen {
            return;
        }
        log(format!("屏幕尺寸变化: {:?} -> {:?}", self.screen, now));
        self.screen = now;
        if let Some(id) = self.layer_id {
            if let Some(window) = self.windows.get(&id) {
                window.set_inner_size(PhysicalSize::new(now.0, now.1));
                window.set_outer_position(PhysicalPosition::new(0, 0));
            }
            if self.layer_supported {
                if let Some(window) = self.windows.get(&id) {
                    desktop::attach_to_desktop(HWND(window.hwnd() as *mut std::ffi::c_void), now.0, now.1);
                }
            }
        }
        self.layout_dock();
        if let Some(webview) = self.webviews.get(&self.main_id) {
            let _ = webview.evaluate_script("window.dispatchEvent(new Event('resize'));");
        }
    }
}

fn folder_items(folder: &str) -> Vec<Value> {
    let mut out = Vec::new();
    if folder.trim().is_empty() {
        return out;
    }
    let Ok(entries) = std::fs::read_dir(folder) else { return out };
    let mut items: Vec<(bool, String, PathBuf)> = entries.filter_map(|entry| {
        let entry = entry.ok()?;
        let path = entry.path();
        let is_dir = entry.file_type().ok()?.is_dir();
        let ext = path.extension().and_then(|e| e.to_str()).unwrap_or("").to_ascii_lowercase();
        if !is_dir && !matches!(ext.as_str(), "exe" | "lnk" | "url" | "bat" | "cmd") {
            return None;
        }
        let name = path.file_stem().map(|s| s.to_string_lossy().to_string()).unwrap_or_else(|| util::file_name(&path));
        Some((is_dir, name, path))
    }).collect();
    items.sort_by(|a, b| b.0.cmp(&a.0).then_with(|| a.1.to_lowercase().cmp(&b.1.to_lowercase())));
    for (is_dir, name, path) in items.into_iter().take(40) {
        out.push(json!({ "name": name, "path": path.to_string_lossy(), "isDir": is_dir }));
    }
    out
}

fn insert_json_path(v: &mut Value, parts: &[&str], value: Value) -> bool {
    if parts.is_empty() {
        return false;
    }
    if parts.len() == 1 {
        return match v.as_object_mut() {
            Some(obj) => {
                obj.insert(parts[0].to_string(), value);
                true
            }
            None => false,
        };
    }
    let obj = match v.as_object_mut() {
        Some(o) => o,
        None => return false,
    };
    let entry = obj.entry(parts[0].to_string()).or_insert(Value::Null);
    if entry.is_null() {
        *entry = Value::Object(Default::default());
    }
    insert_json_path(entry, &parts[1..], value)
}

fn sanitize(s: &str) -> String {    s.chars()
        .map(|c| if c.is_alphanumeric() || c == '-' || c == '_' { c } else { '_' })
        .take(24)
        .collect()
}

fn hash_str(s: &str) -> u64 {
    let mut h: u64 = 1469598103934665603;
    for b in s.bytes() {
        h ^= b as u64;
        h = h.wrapping_mul(1099511628211);
    }
    h
}

fn resolve_shortcut_target(path: &std::path::Path) -> Option<PathBuf> {
    if path.extension().and_then(|e| e.to_str()).map(|e| e.eq_ignore_ascii_case("lnk")) != Some(true) {
        return Some(path.to_path_buf());
    }
    let script = format!(
        "$s=(New-Object -ComObject WScript.Shell).CreateShortcut('{}'); $s.TargetPath",
        path.to_string_lossy().replace('\'', "''")
    );
    let out = std::process::Command::new("powershell")
        .args(["-NoProfile", "-NonInteractive", "-Command", &script])
        .creation_flags(0x08000000)
        .output()
        .ok()?;
    let text = String::from_utf8_lossy(&out.stdout).trim().to_string();
    if text.is_empty() {
        Some(path.to_path_buf())
    } else {
        Some(PathBuf::from(text))
    }
}

trait CommandExt {
    fn creation_flags(&mut self, flags: u32) -> &mut std::process::Command;
}

impl CommandExt for std::process::Command {
    fn creation_flags(&mut self, flags: u32) -> &mut std::process::Command {
        use std::os::windows::process::CommandExt as WinCommandExt;
        WinCommandExt::creation_flags(self, flags)
    }
}

fn builtin_wallpaper_name(file: &str) -> Option<&'static str> {
    match file {
        "builtin-aurora.jpg" => Some("极光"),
        "builtin-rose.jpg" => Some("玫瑰雾"),
        "builtin-ocean.jpg" => Some("深海"),
        "builtin-dusk.jpg" => Some("暮色山峦"),
        "builtin-neon.jpg" => Some("霓虹网格"),
        "builtin-dawn.jpg" => Some("晨雾"),
        _ => None,
    }
}

fn autostart_registered() -> bool {
    sys::reg_get_sz("Software\\Microsoft\\Windows\\CurrentVersion\\Run", "CJX desktop").is_some()
}

fn default_dock_apps(paths: &Paths) -> Vec<DockApp> {
    let mut apps = Vec::new();
    let system_root = std::env::var("SystemRoot").unwrap_or_else(|_| "C:\\Windows".into());
    let candidates: Vec<(&str, PathBuf)> = vec![
        ("文件资源管理器", PathBuf::from(&system_root).join("explorer.exe")),
        (
            "Microsoft Edge",
            PathBuf::from("C:\\Program Files (x86)\\Microsoft\\Edge\\Application\\msedge.exe"),
        ),
        ("记事本", PathBuf::from(&system_root).join("System32").join("notepad.exe")),
        ("计算器", PathBuf::from(&system_root).join("System32").join("calc.exe")),
    ];
    for (name, path) in candidates {
        if !path.is_file() {
            continue;
        }
        let icon_file = format!("{}-{:x}.png", sanitize(name), hash_str(&path.to_string_lossy()));
        let icon_path = paths.icons.join(&icon_file);
        let extracted = sys::extract_icon(&path.to_string_lossy(), &icon_path);
        apps.push(DockApp {
            name: name.to_string(),
            path: path.to_string_lossy().to_string(),
            icon: if extracted { icon_file } else { String::new() },
        });
        if apps.len() >= 3 {
            break;
        }
    }
    apps
}

fn main() {
    let paths = Paths::init();
    util::set_log_file(paths.data.join("app.log"));
    log("CJX desktop 启动");
    std::panic::set_hook(Box::new(|info| log(format!("程序崩溃: {}", info))));

    if sys::single_instance().is_none() {
        log("检测到已有实例，聚焦主界面");
        sys::focus_existing_window();
        return;
    }

    let cfg = Config::load(&paths.config_file);
    log("配置加载完成");
    let port = match server::start(paths.clone()) {
        Ok(p) => p,
        Err(e) => {
            sys::message_box(&e, "CJX desktop 启动失败", true);
            return;
        }
    };

    log(format!("本地服务已启动: {}", port));
    let event_loop = EventLoopBuilder::<UserEvent>::with_user_event().build();
    let proxy = event_loop.create_proxy();
    let mut app = match App::new(proxy.clone(), paths, cfg, port, &event_loop) {
        Ok(a) => a,
        Err(e) => {
            log(format!("初始化失败: {}", e));
            sys::message_box(&e, "CJX desktop 启动失败", true);
            return;
        }
    };

    // 统计线程
    {
        let proxy = proxy.clone();
        std::thread::spawn(move || loop {
            std::thread::sleep(std::time::Duration::from_millis(1500));
            if proxy.send_event(UserEvent::StatsTick).is_err() {
                break;
            }
        });
    }
    audio::start(proxy.clone());

    // 天气更新独立于窗口显示状态，最小刷新间隔为 5 分钟。
    {
        let proxy = proxy.clone();
        std::thread::spawn(move || loop {
            if proxy.send_event(UserEvent::WeatherTick).is_err() {
                break;
            }
            std::thread::sleep(std::time::Duration::from_secs(60));
        });
    }

    event_loop.run(move |event, target, control_flow| {
        *control_flow = ControlFlow::Wait;
        match event {
            Event::NewEvents(StartCause::Init) => {
                app.push_state();
            }
            Event::WindowEvent { window_id, event, .. } => {
                app.on_window_event(window_id, &event);
            }
            Event::UserEvent(UserEvent::Ipc { id, msg }) => {
                app.handle_ipc(id, &msg, target);
            }
            Event::UserEvent(UserEvent::Audio(bands)) => {
                if app.cfg.effects.audio {
                    if let Some(id) = app.layer_id {
                        if let Some(webview) = app.webviews.get(&id) {
                            let list = serde_json::to_string(&bands.iter().map(|b| (b * 100.0).round() / 100.0).collect::<Vec<f32>>()).unwrap_or_default();
                            let js = format!("window.CJX && CJX.onAudio({});", list);
                            let _ = webview.evaluate_script(&js);
                        }
                    }
                }
            }
            Event::UserEvent(UserEvent::StatsTick) => {
                app.check_screen_change();
                app.stats = app.stats_monitor.sample(app.layer_fps);
                let stats = serde_json::to_string(&app.stats).unwrap_or_default();
                let js = format!("window.CJX && CJX.onStats({});", stats);
                for webview in app.webviews.values() {
                    let _ = webview.evaluate_script(&js);
                }
                let running = sys::running_process_names();
                let dock_running: Vec<bool> = app.cfg.dock.apps.iter().map(|dock_app| {
                    PathBuf::from(&dock_app.path)
                        .file_name()
                        .map(|n| n.to_string_lossy().to_ascii_lowercase())
                        .map(|n| running.contains(&n))
                        .unwrap_or(false)
                }).collect();
                if let Some(id) = app.dock_id {
                    if let Some(webview) = app.webviews.get(&id) {
                        let js = format!("window.CJX && CJX.onDockRunning({});", serde_json::to_string(&dock_running).unwrap_or_default());
                        let _ = webview.evaluate_script(&js);
                    }
                }
                let paused = sys::should_pause_wallpaper(
                    app.cfg.wallpaper.pause_fullscreen,
                    app.cfg.wallpaper.pause_battery,
                );
                if paused != app.wallpaper_paused {
                    app.wallpaper_paused = paused;
                    if let Some(id) = app.layer_id {
                        if let Some(webview) = app.webviews.get(&id) {
                            let _ = webview.evaluate_script(&format!("window.CJX && CJX.onPause({});", paused));
                        }
                    }
                }
            }
            Event::UserEvent(UserEvent::WeatherTick) => app.request_weather(false),
            Event::UserEvent(UserEvent::WeatherUpdated(data)) => {
                app.weather_busy = false;
                if app.cfg.weather.enabled {
                    app.weather = data;
                }
                app.push_state();
            }
            Event::UserEvent(UserEvent::WeatherSearchResult { id, result }) => {
                if let Some(webview) = app.webviews.get(&id) {
                    let payload = match result {
                        Ok(results) => json!({ "ok": true, "results": results }),
                        Err(error) => json!({ "ok": false, "results": [], "error": error }),
                    };
                    let js = format!("window.CJX && CJX.onWeatherSearch({});", payload);
                    let _ = webview.evaluate_script(&js);
                }
            }
            Event::UserEvent(UserEvent::TrayShowMain) => {
                if let Some(window) = app.windows.get(&app.main_id) {
                    window.set_visible(true);
                    window.set_focus();
                }
            }
            Event::UserEvent(UserEvent::TrayToggleEffects) => {
                let next = !LAYER_VISIBLE.load(Ordering::Relaxed);
                LAYER_VISIBLE.store(next, Ordering::Relaxed);
                if let Some(id) = app.layer_id {
                    if let Some(window) = app.windows.get(&id) {
                        window.set_visible(next);
                    }
                }
            }
            Event::UserEvent(UserEvent::TrayQuit) => {
                // 先移除托盘图标，避免退出后任务栏残留"幽灵图标"
                app.tray = None;
                log("托盘菜单退出");
                app.quit = true;
            }
            _ => {}
        }
        if app.quit {
            *control_flow = ControlFlow::Exit;
        }
    });
}
