#![windows_subsystem = "windows"]

mod audio;
mod clickfx;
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
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicBool, AtomicU32, Ordering};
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
    Stats(sys::Stats),
    WeatherTick,
    WeatherUpdated(weather::WeatherData),
    WeatherSearchResult { id: WindowId, result: Result<Vec<weather::Place>, String> },
    TrayShowMain,
    TrayToggleEffects,
    TrayQuit,
}

pub const VERSION: &str = "1.3.1";

static LAYER_VISIBLE: AtomicBool = AtomicBool::new(true);
static LAYER_FPS: AtomicU32 = AtomicU32::new(0);

/// 注入到所有页面的原生应用行为：禁止浏览器右键菜单、文本选择、拖拽与浏览器快捷键
const NATIVE_INIT_SCRIPT: &str = r#"
(function () {
  var css = 'html,body{-webkit-user-select:none!important;user-select:none!important;-webkit-user-drag:none!important;}' +
    'input,textarea,[contenteditable="true"]{-webkit-user-select:text!important;user-select:text!important;}' +
    'img,a{-webkit-user-drag:none!important;}';
  function inject() {
    if (!document.documentElement) return false;
    var s = document.createElement('style');
    s.id = 'cjx-native-style';
    s.textContent = css;
    (document.head || document.documentElement).appendChild(s);
    return true;
  }
  if (!inject()) {
    document.addEventListener('DOMContentLoaded', inject, { once: true });
  }
  document.addEventListener('contextmenu', function (e) { e.preventDefault(); }, true);
  document.addEventListener('selectstart', function (e) {
    var t = e.target;
    if (t && (t.tagName === 'INPUT' || t.tagName === 'TEXTAREA' || t.isContentEditable)) return;
    e.preventDefault();
  }, true);
  document.addEventListener('dragstart', function (e) { e.preventDefault(); }, true);
  window.addEventListener('keydown', function (e) {
    var k = e.key || '';
    var ctrl = e.ctrlKey || e.metaKey;
    var t = e.target;
    var editing = !!(t && (t.tagName === 'INPUT' || t.tagName === 'TEXTAREA' || t.isContentEditable));
    var block = k === 'F5' || k === 'F7' || k === 'F12' ||
      (ctrl && ['r', 'R', 'p', 'P', 's', 'S', 'u', 'U', 'f', 'F', '0', '+', '-', '='].indexOf(k) >= 0) ||
      (ctrl && e.shiftKey && ['i', 'I', 'j', 'J', 'c', 'C'].indexOf(k) >= 0) ||
      (e.altKey && (k === 'ArrowLeft' || k === 'ArrowRight')) ||
      (k === 'Backspace' && !editing);
    if (block) { e.preventDefault(); e.stopPropagation(); }
  }, true);
  try { window.open = function () { return null; }; } catch (e) {}
})();
"#;

fn harden_webview(webview: &WebView) {
    use webview2_com::Microsoft::Web::WebView2::Win32::{
        ICoreWebView2Settings3, ICoreWebView2Settings5, ICoreWebView2Settings6, ICoreWebView2Settings8,
    };
    use windows::core::Interface;
    use wry::WebViewExtWindows;
    let controller = webview.controller();
    let core = match unsafe { controller.CoreWebView2() } {
        Ok(c) => c,
        Err(_) => return,
    };
    let settings = match unsafe { core.Settings() } {
        Ok(s) => s,
        Err(_) => return,
    };
    unsafe {
        let _ = settings.SetAreDefaultContextMenusEnabled(false);
        let _ = settings.SetAreDevToolsEnabled(false);
        let _ = settings.SetIsZoomControlEnabled(false);
        let _ = settings.SetIsStatusBarEnabled(false);
        let _ = settings.SetIsBuiltInErrorPageEnabled(false);
        if let Ok(s3) = settings.cast::<ICoreWebView2Settings3>() {
            let _ = s3.SetAreBrowserAcceleratorKeysEnabled(false);
        }
        if let Ok(s5) = settings.cast::<ICoreWebView2Settings5>() {
            let _ = s5.SetIsPinchZoomEnabled(false);
        }
        if let Ok(s6) = settings.cast::<ICoreWebView2Settings6>() {
            let _ = s6.SetIsSwipeNavigationEnabled(false);
        }
        if let Ok(s8) = settings.cast::<ICoreWebView2Settings8>() {
            let _ = s8.SetIsGeneralAutofillEnabled(false);
            let _ = s8.SetIsPasswordAutosaveEnabled(false);
        }
    }
}

fn launch_async(path: String) {
    std::thread::spawn(move || sys::launch(&path));
}

/// Dock 启动：应用已在运行则激活已有窗口，不重复打开新实例
fn launch_or_focus_async(path: String) {
    std::thread::spawn(move || {
        if !sys::activate_running(&path) {
            sys::launch(&path);
        }
    });
}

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
    layer_fps: u32,
    main_visible: bool,
    dock_geom: (bool, i32, i32, i32, i32),
    last_dock_running: Vec<bool>,
    custom_cursor_src: Option<PathBuf>,
    custom_cursor_preview: Option<String>,
    custom_cursor_video: Option<String>,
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
            layer_fps: 0,
            main_visible: !std::env::args().any(|a| a == "--autostart"),
            dock_geom: (false, 0, 0, 0, 0),
            last_dock_running: Vec::new(),
            custom_cursor_src: None,
            custom_cursor_preview: None,
            custom_cursor_video: None,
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
        clickfx::configure(app.cfg.cursor.click_feedback, &app.cfg.cursor.click_style, &app.cfg.cursor.click_color);
        app.update_audio_need();
        let a = &app.cfg.appearance;
        if a.taskbar_tint || a.taskbar_transparent || a.start_tint || a.notify_tint {
            sys::apply_appearance_tints(a);
        }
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
            .with_devtools(false)
            .with_hotkeys_zoom(false)
            .with_initialization_script(NATIVE_INIT_SCRIPT)
            .with_ipc_handler(move |req| {
                let _ = proxy.send_event(UserEvent::Ipc { id, msg: req.body().clone() });
            });
        if !transparent {
            builder = builder.with_background_color((11, 11, 16, 255));
        }
        let webview = builder
            .with_web_context(&mut self.web_ctx)
            .build()
            .map_err(|e| format!("界面初始化失败: {}\n请重启程序，或更新 Windows 系统组件后重试。", e))?;
        harden_webview(&webview);
        Ok(webview)
    }

    fn update_audio_need(&self) {
        let need = self.cfg.effects.audio
            || self.cfg.scene.layers.iter().any(|l| l.visible && l.kind == "audio")
            || self.cfg.scene.custom_effects.iter().any(|e| e.enabled && e.lang == "js");
        audio::set_enabled(need);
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
        let gap = self.cfg.dock.spacing as i32;
        let horizontal = matches!(self.cfg.dock.position.as_str(), "bottom" | "top");
        if horizontal {
            let step = icon + gap + if self.cfg.dock.show_labels { 98 } else { 0 };
            ((28 * 2 + n * step + 8).max(150), icon + 58)
        } else {
            (icon + if self.cfg.dock.show_labels { 150 } else { 58 }, (28 * 2 + n * (icon + gap) + 8).max(150))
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
            .with_visible(self.cfg.dock.enabled)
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
        self.dock_geom = (false, 0, 0, 0, 0);
    }

    fn layout_dock(&mut self) {
        let Some(id) = self.dock_id else { return };
        let Some(window) = self.windows.get(&id) else { return };
        let enabled = self.cfg.dock.enabled;
        if !enabled {
            if self.dock_geom.0 {
                window.set_visible(false);
                self.dock_geom = (false, 0, 0, 0, 0);
            }
            return;
        }
        let (w, h) = self.dock_size();
        let scale = window.scale_factor();
        let pw = (w as f64 * scale).round() as i32;
        let ph = (h as f64 * scale).round() as i32;
        let (wl, wt, wr, wb) = sys::get_work_area();
        let (x, y) = match self.cfg.dock.position.as_str() {
            "top" => (wl + ((wr - wl) - pw) / 2, wt + 8),
            "left" => (wl + 8, wt + ((wb - wt) - ph) / 2),
            "right" => (wr - pw - 8, wt + ((wb - wt) - ph) / 2),
            _ => (wl + ((wr - wl) - pw) / 2, wb - ph - 8),
        };
        let geom = (true, x, y, w, h);
        if self.dock_geom == geom {
            return;
        }
        let prev = self.dock_geom;
        self.dock_geom = geom;
        if !prev.0 {
            window.set_visible(true);
        }
        if prev.3 != w || prev.4 != h {
            window.set_inner_size(tao::dpi::LogicalSize::new(w as f64, h as f64));
            sys::set_round_region(HWND(window.hwnd() as *mut std::ffi::c_void), pw, ph, (14.0 * scale) as i32);
        }
        if prev.1 != x || prev.2 != y {
            window.set_outer_position(PhysicalPosition::new(x, y));
        }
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
        let scenes = self.scene_files();
        let system = sys::system_info();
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
            "cursorVideoUrl": self.custom_cursor_video.as_ref().map(|n| format!("/cursors/src/{}", n)),
            "cursorVideoName": self.custom_cursor_video,
            "scenes": scenes,
            "system": system,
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
        {
            let a = &self.cfg.appearance;
            let b = &old.appearance;
            if a.taskbar_tint != b.taskbar_tint
                || a.taskbar_color != b.taskbar_color
                || a.taskbar_opacity != b.taskbar_opacity
                || a.taskbar_transparent != b.taskbar_transparent
                || a.start_tint != b.start_tint
                || a.start_color != b.start_color
                || a.start_opacity != b.start_opacity
                || a.notify_tint != b.notify_tint
                || a.notify_color != b.notify_color
                || a.notify_opacity != b.notify_opacity
            {
                sys::apply_appearance_tints(a);
            }
        }
        if self.cfg.cursor.click_feedback != old.cursor.click_feedback
            || self.cfg.cursor.click_style != old.cursor.click_style
            || self.cfg.cursor.click_color != old.cursor.click_color
        {
            clickfx::configure(
                self.cfg.cursor.click_feedback,
                &self.cfg.cursor.click_style,
                &self.cfg.cursor.click_color,
            );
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
        self.update_audio_need();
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
                            launch_async(target.to_string_lossy().to_string());
                        }
                    }
                }
            }
            "open_folder" => {
                let path = self.cfg.cards.folder_path.clone();
                if std::path::Path::new(&path).is_dir() {
                    launch_async(path);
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
                        launch_or_focus_async(app.path.clone());
                    }
                }
            }
            "dock_recycle" => launch_async("shell:RecycleBinFolder".to_string()),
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
                        let mime = match ext.as_str() {
                            "png" => "png",
                            "webp" => "webp",
                            "bmp" => "bmp",
                            _ => "jpeg",
                        };
                        self.custom_cursor_preview = Some(format!("data:image/{};base64,{}", mime, base64_encode(&bytes)));
                        self.custom_cursor_src = Some(dest);
                        self.push_state();
                        self.toast(id, "已载入图片，点击预览图设置热点");
                    }
                }
            }
            "cursor_apply_custom" => {
                let bytes = if let Some(data) = json_str(&v, "image") {
                    match util::base64_decode(&data) {
                        Some(b) => b,
                        None => {
                            self.toast(id, "图片数据无效");
                            return;
                        }
                    }
                } else {
                    let Some(src) = self.custom_cursor_src.clone() else {
                        self.toast(id, "请先选择图片");
                        return;
                    };
                    match std::fs::read(&src) {
                        Ok(b) => b,
                        Err(_) => return,
                    }
                };
                let hx = v.get("x").and_then(|x| x.as_f64()).unwrap_or(0.0).clamp(0.0, 1.0);
                let hy = v.get("y").and_then(|y| y.as_f64()).unwrap_or(0.0).clamp(0.0, 1.0);
                // 计算实际尺寸用于热点（超过 256 时按 write_cur 的缩放比例换算）
                let (iw, ih) = image::load_from_memory(&bytes).map(|i| (i.width() as f32, i.height() as f32)).unwrap_or((64.0, 64.0));
                let scale = if iw > 256.0 || ih > 256.0 { 256.0 / iw.max(ih) } else { 1.0 };
                let dir = self.paths.cursors.join("generated").join("custom");
                let _ = std::fs::create_dir_all(&dir);
                let out = dir.join("Arrow.cur");
                let hotspot = (
                    (hx * iw as f64 * scale as f64) as u32,
                    (hy * ih as f64 * scale as f64) as u32,
                );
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
            "scene_layer_add" => {
                let kind = json_str(&v, "kind").unwrap_or_else(|| "image".into());
                let n = self.cfg.scene.layers.len() + 1;
                let mut layer = config::SceneLayer::default();
                layer.kind = kind.clone();
                match kind.as_str() {
                    "image" | "video" => {
                        let want_video = kind == "video";
                        if let Ok(entries) = std::fs::read_dir(&self.paths.wallpapers) {
                            let mut files: Vec<String> = entries
                                .filter_map(|e| e.ok().map(|e| util::file_name(&e.path())))
                                .filter(|f| {
                                    let v = f.ends_with(".mp4") || f.ends_with(".webm");
                                    v == want_video
                                })
                                .collect();
                            files.sort();
                            if let Some(f) = files.first() {
                                layer.value = f.clone();
                            }
                        }
                        layer.name = format!("{}图层 {}", if want_video { "视频" } else { "图片" }, n);
                        if want_video {
                            layer.opacity = 0.85;
                        }
                    }
                    "particle" => {
                        layer.value = "snow".into();
                        layer.name = format!("粒子图层 {}", n);
                    }
                    "ripple" => {
                        layer.name = format!("波纹图层 {}", n);
                        layer.x = 50.0;
                        layer.y = 78.0;
                        layer.count = 1;
                        layer.color = "#a8d8ff".into();
                    }
                    "audio" => {
                        layer.name = format!("音频响应 {}", n);
                        layer.x = 50.0;
                        layer.y = 86.0;
                        layer.w = 44.0;
                        layer.h = 9.0;
                    }
                    _ => layer.name = format!("图层 {}", n),
                }
                self.cfg.scene.layers.push(layer);
                self.after_config_change();
                self.toast(id, "已添加图层");
            }
            "scene_layer_pick" => {
                if let Some(index) = v.get("index").and_then(|x| x.as_u64()).map(|x| x as usize) {
                    if let Some(layer) = self.cfg.scene.layers.get(index).cloned() {
                        let (filter, title) = if layer.kind == "video" {
                            ("视频文件\0*.mp4;*.webm\0所有文件\0*.*\0\0", "选择图层视频")
                        } else {
                            ("图片文件\0*.jpg;*.jpeg;*.png;*.webp;*.bmp\0所有文件\0*.*\0\0", "选择图层图片")
                        };
                        let owner = self.main_hwnd();
                        let files = sys::open_files(owner, title, filter, false);
                        if let Some(src) = files.first() {
                            if let Some(name) = self.import_to_wallpapers(src) {
                                self.cfg.scene.layers[index].value = name;
                                self.after_config_change();
                                self.toast(id, "图层素材已导入");
                            }
                        }
                    }
                }
            }
            "scene_layer_update" => {
                let index = v.get("index").and_then(|x| x.as_u64()).map(|x| x as usize);
                let key = json_str(&v, "key");
                let value = v.get("value").cloned();
                if let (Some(index), Some(key), Some(value)) = (index, key, value) {
                    if let Some(layer) = self.cfg.scene.layers.get(index) {
                        if let Ok(mut obj) = serde_json::to_value(layer) {
                            if let Some(map) = obj.as_object_mut() {
                                map.insert(key, value);
                                if let Ok(updated) = serde_json::from_value::<config::SceneLayer>(obj) {
                                    self.cfg.scene.layers[index] = updated;
                                    self.after_config_change();
                                }
                            }
                        }
                    }
                }
            }
            "scene_layer_move" => {
                let index = v.get("index").and_then(|x| x.as_u64()).map(|x| x as usize);
                let dir = v.get("dir").and_then(|x| x.as_i64()).unwrap_or(0);
                if let Some(index) = index {
                    let len = self.cfg.scene.layers.len();
                    let target = index as i64 + dir;
                    if index < len && target >= 0 && (target as usize) < len && dir != 0 {
                        self.cfg.scene.layers.swap(index, target as usize);
                        self.after_config_change();
                    }
                }
            }
            "scene_layer_remove" => {
                if let Some(index) = v.get("index").and_then(|x| x.as_u64()).map(|x| x as usize) {
                    if index < self.cfg.scene.layers.len() {
                        self.cfg.scene.layers.remove(index);
                        self.after_config_change();
                    }
                }
            }
            "scene_save" => {
                let name = json_str(&v, "name").unwrap_or_else(|| format!("场景 {}", self.scene_files().len() + 1));
                let name = name.trim().to_string();
                if name.is_empty() {
                    return;
                }
                let safe: String = name.chars().map(|c| if c.is_alphanumeric() || c == '-' || c == '_' { c } else { '_' }).take(40).collect();
                let file = format!("{}.cjxscene", if safe.is_empty() { "scene" } else { &safe });
                let path = self.scenes_dir().join(&file);
                match self.write_scene(&path, &name) {
                    Ok(_) => {
                        self.cfg.scene.name = name;
                        self.after_config_change();
                        self.toast(id, "场景已保存");
                    }
                    Err(e) => self.toast(id, &format!("保存场景失败: {}", e)),
                }
            }
            "scene_load" => {
                if let Some(file) = json_str(&v, "file") {
                    let path = self.scenes_dir().join(&file);
                    match std::fs::read_to_string(&path).ok().and_then(|t| serde_json::from_str::<config::SceneFile>(&t).ok()) {
                        Some(scene) => {
                            let mut cfg = self.cfg.clone();
                            scene.apply_to(&mut cfg);
                            cfg.general.autostart = self.cfg.general.autostart;
                            cfg.general.initialized = true;
                            self.cfg = cfg;
                            self.after_config_change();
                            self.toast(id, "场景已载入");
                        }
                        None => self.toast(id, "场景文件无法读取"),
                    }
                }
            }
            "scene_delete" => {
                if let Some(file) = json_str(&v, "file") {
                    let path = self.scenes_dir().join(&file);
                    if path.is_file() {
                        let _ = std::fs::remove_file(path);
                        self.push_state();
                    }
                }
            }
            "scene_export" => {
                let owner = self.main_hwnd();
                let name = if self.cfg.scene.name.trim().is_empty() { "我的场景".to_string() } else { self.cfg.scene.name.clone() };
                if let Some(path) = sys::save_file(owner, "导出场景文件", "CJX 场景文件\0*.cjxscene\0JSON\0*.json\0\0", &format!("{}.cjxscene", name), "cjxscene") {
                    match self.write_scene(&path, &name) {
                        Ok(_) => self.toast(id, "场景已导出"),
                        Err(e) => self.toast(id, &format!("导出失败: {}", e)),
                    }
                }
            }
            "scene_import" => {
                let owner = self.main_hwnd();
                let files = sys::open_files(owner, "导入场景文件", "CJX 场景文件\0*.cjxscene;*.json\0所有文件\0*.*\0\0", false);
                if let Some(path) = files.first() {
                    let parsed = std::fs::read_to_string(path).ok().and_then(|text| {
                        serde_json::from_str::<config::SceneFile>(&text)
                            .ok()
                            .or_else(|| serde_json::from_str::<Config>(&text).ok().map(|c| config::SceneFile::from_config(&c, "导入的场景")))
                    });
                    match parsed {
                        Some(scene) => {
                            let mut cfg = self.cfg.clone();
                            scene.apply_to(&mut cfg);
                            cfg.general.autostart = self.cfg.general.autostart;
                            cfg.general.initialized = true;
                            self.cfg = cfg;
                            self.after_config_change();
                            self.toast(id, "场景已导入并应用");
                        }
                        None => self.toast(id, "场景文件格式不正确"),
                    }
                }
            }
            "custom_effect_add" => {
                let lang = json_str(&v, "lang").unwrap_or_else(|| "js".into());
                let n = self.cfg.scene.custom_effects.len() + 1;
                let name = match lang.as_str() {
                    "hlsl" => format!("HLSL 特效 {}", n),
                    "cpp" => format!("C++ 特效 {}", n),
                    _ => format!("JS 特效 {}", n),
                };
                self.cfg.scene.custom_effects.push(config::CustomEffect {
                    name,
                    code: effect_template(&lang).to_string(),
                    lang,
                    enabled: true,
                    check: String::new(),
                });
                self.after_config_change();
                self.toast(id, "已新增自定义特效");
            }
            "custom_effect_save" => {
                if let Some(index) = v.get("index").and_then(|x| x.as_u64()).map(|x| x as usize) {
                    if let Some(effect) = self.cfg.scene.custom_effects.get_mut(index) {
                        if let Some(name) = json_str(&v, "name") {
                            effect.name = name;
                        }
                        if let Some(lang) = json_str(&v, "lang") {
                            effect.lang = lang;
                        }
                        if let Some(code) = json_str(&v, "code") {
                            effect.code = code;
                        }
                        if let Some(enabled) = v.get("enabled").and_then(|x| x.as_bool()) {
                            effect.enabled = enabled;
                        }
                        self.after_config_change();
                        self.toast(id, "自定义特效已保存");
                    }
                }
            }
            "custom_effect_toggle" => {
                if let Some(index) = v.get("index").and_then(|x| x.as_u64()).map(|x| x as usize) {
                    if let Some(effect) = self.cfg.scene.custom_effects.get_mut(index) {
                        effect.enabled = !effect.enabled;
                        self.after_config_change();
                    }
                }
            }
            "custom_effect_delete" => {
                if let Some(index) = v.get("index").and_then(|x| x.as_u64()).map(|x| x as usize) {
                    if index < self.cfg.scene.custom_effects.len() {
                        self.cfg.scene.custom_effects.remove(index);
                        self.after_config_change();
                    }
                }
            }
            "custom_effect_check" => {
                if let Some(index) = v.get("index").and_then(|x| x.as_u64()).map(|x| x as usize) {
                    if let Some(effect) = self.cfg.scene.custom_effects.get(index).cloned() {
                        let message = match effect.lang.as_str() {
                            "hlsl" => sys::check_hlsl(&effect.code),
                            "cpp" => sys::check_cpp(&effect.code, &self.paths.data.join("tmp")),
                            _ => "JS 效果将在桌面层实时执行，已保存".to_string(),
                        };
                        if let Some(item) = self.cfg.scene.custom_effects.get_mut(index) {
                            item.check = message.clone();
                        }
                        self.after_config_change();
                        self.toast(id, &message);
                    }
                }
            }
            "cursor_pick_video" => {
                let owner = self.main_hwnd();
                let files = sys::open_files(owner, "选择光标视频", "视频文件\0*.mp4;*.webm;*.m4v;*.mov\0所有文件\0*.*\0\0", false);
                if let Some(src) = files.first() {
                    let ext = src.extension().and_then(|e| e.to_str()).unwrap_or("mp4").to_ascii_lowercase();
                    let name = format!("custom-video.{}", ext);
                    let dest = self.paths.cursors.join("src").join(&name);
                    if std::fs::copy(src, &dest).is_ok() {
                        self.custom_cursor_video = Some(name);
                        self.push_state();
                        self.toast(id, "已载入视频，可生成动画光标");
                    } else {
                        self.toast(id, "视频载入失败");
                    }
                }
            }
            "cursor_apply_video" => {
                let frames: Vec<Vec<u8>> = v
                    .get("frames")
                    .and_then(|x| x.as_array())
                    .map(|arr| arr.iter().filter_map(|f| f.as_str()).filter_map(util::base64_decode).collect())
                    .unwrap_or_default();
                if frames.is_empty() {
                    self.toast(id, "没有可用的视频帧");
                } else {
                    let hx = v.get("x").and_then(|x| x.as_f64()).unwrap_or(0.1).clamp(0.0, 1.0);
                    let hy = v.get("y").and_then(|x| x.as_f64()).unwrap_or(0.1).clamp(0.0, 1.0);
                    let size = image::load_from_memory(&frames[0]).map(|i| (i.width(), i.height())).unwrap_or((64, 64));
                    let hotspot = ((hx * size.0 as f64) as u32, (hy * size.1 as f64) as u32);
                    let dir = self.paths.cursors.join("generated").join("video");
                    let _ = std::fs::create_dir_all(&dir);
                    let arrow = dir.join("Arrow.ani");
                    let hand = dir.join("Hand.ani");
                    if cur::write_ani(&frames, hotspot, 5, &arrow).is_err() {
                        self.toast(id, "生成动画光标失败");
                        return;
                    }
                    let mut values = BTreeMap::new();
                    values.insert("Arrow".to_string(), arrow.to_string_lossy().to_string());
                    if cur::write_ani(&frames, hotspot, 5, &hand).is_ok() {
                        values.insert("Hand".to_string(), hand.to_string_lossy().to_string());
                    }
                    if self.cfg.cursor.previous.is_empty() {
                        self.cfg.cursor.previous = sys::cursor_registry_values();
                    }
                    sys::apply_cursor_values(&values);
                    self.cfg.cursor.scheme = "video".into();
                    self.cfg.cursor.imported_file = "video.ani".into();
                    self.cfg.save(&self.paths.config_file);
                    self.prev_cfg = self.cfg.clone();
                    self.push_state();
                    self.toast(id, &format!("已生成并应用动画光标（{} 帧）", frames.len()));
                }
            }
            "cursor_export_pack" => {
                let owner = self.main_hwnd();
                if let Some(path) = sys::save_file(owner, "导出光标包", "CJX 光标包\0*.cjxpack\0ZIP 压缩包\0*.zip\0\0", "CJX-cursor-pack.cjxpack", "cjxpack") {
                    let mut entries: Vec<(String, Vec<u8>)> = Vec::new();
                    let collect = |base: &Path, prefix: &str, entries: &mut Vec<(String, Vec<u8>)>| {
                        if let Ok(rd) = std::fs::read_dir(base) {
                            let mut dirs: Vec<PathBuf> = rd.filter_map(|e| e.ok().map(|e| e.path())).collect();
                            dirs.sort();
                            for p in dirs {
                                if p.is_dir() {
                                    if let Ok(inner) = std::fs::read_dir(&p) {
                                        let mut files: Vec<PathBuf> = inner.filter_map(|e| e.ok().map(|e| e.path())).filter(|f| f.is_file()).collect();
                                        files.sort();
                                        for f in files {
                                            if let Some(name) = f.file_name().and_then(|n| n.to_str()) {
                                                if let Ok(bytes) = std::fs::read(&f) {
                                                    let sub = p.file_name().and_then(|n| n.to_str()).unwrap_or("pack");
                                                    entries.push((format!("{}/{}/{}", prefix, sub, name), bytes));
                                                }
                                            }
                                        }
                                    }
                                } else if let Some(name) = p.file_name().and_then(|n| n.to_str()) {
                                    if let Ok(bytes) = std::fs::read(&p) {
                                        entries.push((format!("{}/{}", prefix, name), bytes));
                                    }
                                }
                            }
                        }
                    };
                    collect(&self.paths.cursors.join("generated"), "cursors/generated", &mut entries);
                    collect(&self.paths.cursors.join("imported"), "cursors/imported", &mut entries);
                    if entries.is_empty() {
                        self.toast(id, "还没有可导出的光标，请先生成或导入");
                    } else {
                        let manifest = json!({
                            "format": "cjx-cursor-pack",
                            "app": "CJX desktop",
                            "version": VERSION,
                            "author": "陈俊熹",
                            "scheme": self.cfg.cursor.scheme,
                            "hotspot": self.cfg.cursor.click_feedback,
                            "files": entries.iter().map(|(n, _)| n.clone()).collect::<Vec<_>>(),
                        });
                        entries.push(("manifest.json".into(), serde_json::to_string_pretty(&manifest).unwrap_or_default().into_bytes()));
                        let guide = "CJX desktop 光标包\n作者：陈俊熹\n\n使用方法：\n1. 解压本光标包到任意文件夹。\n2. 打开 Windows 设置 → 蓝牙和其他设备 → 鼠标 → 其他鼠标设置 → 指针。\n3. 在“自定义”列表中逐项点击“浏览”，选择 cursors/generated 或 cursors/imported 下对应的 .cur / .ani 文件。\n4. 点击“应用”保存方案。\n\n提示：.ani 为动画光标，.cur 为静态光标。\n";
                        entries.push(("安装说明.txt".into(), guide.as_bytes().to_vec()));
                        match cur::write_zip(&entries, &path) {
                            Ok(_) => self.toast(id, &format!("光标包已导出（{} 个文件）", entries.len())),
                            Err(e) => self.toast(id, &format!("导出光标包失败: {}", e)),
                        }
                    }
                }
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
                launch_async(self.paths.data.to_string_lossy().to_string());
            }
            "open_main" => {
                self.main_visible = true;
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
                self.main_visible = false;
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
                    LAYER_FPS.store(self.layer_fps, Ordering::Relaxed);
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
                            self.main_visible = true;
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

    fn scenes_dir(&self) -> PathBuf {
        self.paths.data.join("scenes")
    }

    fn scene_files(&self) -> Vec<Value> {
        let mut out = Vec::new();
        let dir = self.scenes_dir();
        if let Ok(entries) = std::fs::read_dir(&dir) {
            let mut files: Vec<PathBuf> = entries
                .filter_map(|e| e.ok().map(|e| e.path()))
                .filter(|p| p.extension().and_then(|e| e.to_str()).map(|e| e.eq_ignore_ascii_case("cjxscene")).unwrap_or(false))
                .collect();
            files.sort_by_key(|p| std::cmp::Reverse(sys::file_mtime(p)));
            for p in files {
                let file = util::file_name(&p);
                let name = std::fs::read_to_string(&p)
                    .ok()
                    .and_then(|t| serde_json::from_str::<config::SceneFile>(&t).ok())
                    .map(|s| s.name)
                    .filter(|n| !n.trim().is_empty())
                    .unwrap_or_else(|| p.file_stem().map(|s| s.to_string_lossy().to_string()).unwrap_or_else(|| file.clone()));
                out.push(json!({ "file": file, "name": name }));
            }
        }
        out
    }

    fn write_scene(&self, path: &Path, name: &str) -> Result<(), String> {
        let scene = config::SceneFile::from_config(&self.cfg, name);
        let text = serde_json::to_string_pretty(&scene).map_err(|e| e.to_string())?;
        if let Some(parent) = path.parent() {
            let _ = std::fs::create_dir_all(parent);
        }
        std::fs::write(path, text).map_err(|e| e.to_string())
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
                self.main_visible = false;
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

fn effect_template(lang: &str) -> &'static str {
    match lang {
        "hlsl" => {
            "cbuffer Params : register(b0) {\n    float4 _Time;  // x=秒\n    float4 _Audio; // x=音频能量\n    float4 _Mouse; // xy=鼠标归一化坐标\n};\n\nfloat4 main(float4 pos : SV_POSITION, float2 uv : TEXCOORD0) : SV_Target {\n    float2 p = uv - 0.5;\n    float d = length(p);\n    float ring = 0.5 + 0.5 * sin(d * 38.0 - _Time.x * 2.0);\n    float a = ring * 0.32 * (1.0 - d) + _Audio.x * 0.15;\n    return float4(0.35, 0.62, 1.0, saturate(a));\n}\n"
        }
        "cpp" => {
            "// C++ 自定义特效示例：可作为独立效果模块编译\n#include <cmath>\n\nstruct RGBA { float r, g, b, a; };\n\nRGBA effect(float x, float y, float t, float audio) {\n    float d = std::sqrt(x * x + y * y);\n    float ring = 0.5f + 0.5f * std::sin(d * 38.0f - t * 2.0f);\n    return { 0.35f, 0.62f, 1.0f, ring * 0.32f * (1.0f - d) + audio * 0.15f };\n}\n"
        }
        _ => {
            "// JS 自定义特效：每帧执行，可直接绘制到桌面层 canvas\nctx.globalCompositeOperation = 'lighter';\nfor (let i = 0; i < 18; i++) {\n  const a = i * Math.PI / 9 + now * 0.4;\n  const r = 80 + Math.sin(now * 1.5 + i) * 30 + level * 160;\n  ctx.fillStyle = 'hsla(' + (190 + i * 8) + ',90%,70%,0.5)';\n  ctx.beginPath();\n  ctx.arc(mouse.x + Math.cos(a) * r, mouse.y + Math.sin(a) * r, 4, 0, Math.PI * 2);\n  ctx.fill();\n}\nctx.globalCompositeOperation = 'source-over';\n"
        }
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

    // 统计线程：采样（含较重的 PDH GPU 查询）全部放到后台线程，避免卡顿界面
    {
        let proxy = proxy.clone();
        std::thread::spawn(move || {
            let mut monitor = sys::StatsMonitor::new();
            loop {
                std::thread::sleep(std::time::Duration::from_millis(3000));
                let fps = LAYER_FPS.load(Ordering::Relaxed);
                let stats = monitor.sample(fps);
                if proxy.send_event(UserEvent::Stats(stats)).is_err() {
                    break;
                }
            }
        });
    }
    audio::start(proxy.clone());
    clickfx::start();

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
                let need_audio = app.cfg.effects.audio
                    || app.cfg.scene.layers.iter().any(|l| l.visible && l.kind == "audio")
                    || app.cfg.scene.custom_effects.iter().any(|e| e.enabled && e.lang == "js");
                if need_audio {
                    if let Some(id) = app.layer_id {
                        if let Some(webview) = app.webviews.get(&id) {
                            let list = serde_json::to_string(&bands.iter().map(|b| (b * 100.0).round() / 100.0).collect::<Vec<f32>>()).unwrap_or_default();
                            let js = format!("window.CJX && CJX.onAudio({});", list);
                            let _ = webview.evaluate_script(&js);
                        }
                    }
                }
            }
            Event::UserEvent(UserEvent::Stats(stats)) => {
                app.check_screen_change();
                app.stats = stats;
                app.stats.fps = app.layer_fps;
                let stats_json = serde_json::to_string(&app.stats).unwrap_or_default();
                let js = format!("window.CJX && CJX.onStats({});", stats_json);
                // 主窗口隐藏时不唤醒其渲染进程；Dock 不展示性能数据，跳过
                if app.main_visible {
                    if let Some(webview) = app.webviews.get(&app.main_id) {
                        let _ = webview.evaluate_script(&js);
                    }
                }
                if let Some(id) = app.layer_id {
                    if let Some(webview) = app.webviews.get(&id) {
                        let _ = webview.evaluate_script(&js);
                    }
                }
                if app.cfg.dock.enabled && !app.cfg.dock.apps.is_empty() {
                    let running = sys::running_process_names();
                    let dock_running: Vec<bool> = app.cfg.dock.apps.iter().map(|dock_app| {
                        PathBuf::from(&dock_app.path)
                            .file_name()
                            .map(|n| n.to_string_lossy().to_ascii_lowercase())
                            .map(|n| running.contains(&n))
                            .unwrap_or(false)
                    }).collect();
                    // 仅在运行状态真正变化时才通知 Dock，避免无意义刷新
                    if dock_running != app.last_dock_running {
                        app.last_dock_running = dock_running.clone();
                        if let Some(id) = app.dock_id {
                            if let Some(webview) = app.webviews.get(&id) {
                                let js = format!("window.CJX && CJX.onDockRunning({});", serde_json::to_string(&dock_running).unwrap_or_default());
                                let _ = webview.evaluate_script(&js);
                            }
                        }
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
                app.main_visible = true;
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
