use std::collections::BTreeMap;
use std::path::{Path, PathBuf};

use windows::core::{Interface, PCWSTR, PWSTR};
use windows::Win32::Foundation::{BOOL, HANDLE, HWND, LPARAM, RECT, SIZE, WIN32_ERROR};
use windows::Win32::Graphics::Dwm::{DwmSetWindowAttribute, DWMWINDOWATTRIBUTE};
use windows::Win32::Graphics::Gdi::{
    CreateCompatibleDC, DeleteDC, DeleteObject, GetDIBits, BITMAPINFO, BITMAPINFOHEADER, DIB_RGB_COLORS,
    HBITMAP, HDC,
};
use windows::Win32::System::Com::{CoCreateInstance, CoInitializeEx, CLSCTX_ALL, COINIT_APARTMENTTHREADED};
use windows::Win32::System::Performance::{
    PdhAddEnglishCounterW, PdhCloseQuery, PdhCollectQueryData, PdhGetFormattedCounterArrayW,
    PdhOpenQueryW, PDH_FMT_COUNTERVALUE_ITEM_W, PDH_FMT_DOUBLE,
};
use windows::Win32::System::ProcessStatus::{K32GetProcessMemoryInfo, PROCESS_MEMORY_COUNTERS};
use windows::Win32::System::Registry::{
    RegCloseKey, RegOpenKeyExW, RegQueryValueExW, RegSetValueExW, HKEY, HKEY_CURRENT_USER, KEY_READ,
    KEY_WRITE, REG_DWORD, REG_SZ,
};
use windows::Win32::System::SystemInformation::{GlobalMemoryStatusEx, MEMORYSTATUSEX};
use windows::Win32::System::Threading::{CreateMutexW, GetCurrentProcess, GetProcessTimes};
use windows::Win32::UI::Controls::Dialogs::{
    GetOpenFileNameW, GetSaveFileNameW, OFN_ALLOWMULTISELECT, OFN_EXPLORER, OFN_FILEMUSTEXIST,
    OFN_NOCHANGEDIR, OFN_OVERWRITEPROMPT, OFN_PATHMUSTEXIST, OPENFILENAMEW,
};
use windows::Win32::UI::Shell::{
    IShellItemImageFactory, SHAppBarMessage, SHCreateItemFromParsingName, ABS_ALWAYSONTOP,
    ABS_AUTOHIDE, ABM_SETSTATE, APPBARDATA, SIIGBF_BIGGERSIZEOK, SIIGBF_ICONONLY,
};
use windows::Win32::UI::WindowsAndMessaging::{
    FindWindowExW, FindWindowW, GetWindowRect, MessageBoxW, SendMessageTimeoutW, SetWindowPos,
    ShowWindow, SystemParametersInfoW, HWND_BOTTOM, HWND_BROADCAST, HWND_TOPMOST, HWND_TOP,
    MB_ICONERROR, MB_OK, MB_SETFOREGROUND, SMTO_NORMAL, SPI_GETWORKAREA, SPI_SETDESKWALLPAPER,
    SPIF_SENDCHANGE, SPIF_UPDATEINIFILE, SWP_NOACTIVATE, SWP_SHOWWINDOW, SW_HIDE, SW_SHOW,
    SYSTEM_PARAMETERS_INFO_UPDATE_FLAGS, WM_SETTINGCHANGE,
};

use crate::util::{log, wstr};

pub const CURSOR_KEYS: &[(&str, &str)] = &[
    ("Arrow", "aero_arrow.cur"),
    ("Help", "aero_helpsel.cur"),
    ("AppStarting", "aero_working.ani"),
    ("Wait", "aero_busy.ani"),
    ("Crosshair", "cross_r.cur"),
    ("IBeam", "beam_r.cur"),
    ("NWPen", "pen_r.cur"),
    ("No", "no_r.cur"),
    ("SizeNS", "vert_r.cur"),
    ("SizeWE", "horz_r.cur"),
    ("SizeNWSE", "dgn1_r.cur"),
    ("SizeNESW", "dgn2_r.cur"),
    ("SizeAll", "move_r.cur"),
    ("UpArrow", "up.cur"),
    ("Hand", "hand.cur"),
    ("Pin", "pin.cur"),
    ("Person", "person.cur"),
];

fn last_error_msg() -> String {
    format!("错误码 {}", unsafe { windows::Win32::Foundation::GetLastError().0 })
}

pub fn message_box(text: &str, title: &str, error: bool) {
    unsafe {
        let t = wstr(text);
        let c = wstr(title);
        let flags = if error { MB_OK | MB_ICONERROR | MB_SETFOREGROUND } else { MB_OK | MB_SETFOREGROUND };
        MessageBoxW(None, PCWSTR(t.as_ptr()), PCWSTR(c.as_ptr()), flags);
    }
}

fn reg_set(subkey: &str, name: &str, value: &[u8], ty: windows::Win32::System::Registry::REG_VALUE_TYPE) -> bool {
    unsafe {
        let mut key = HKEY::default();
        let sk = wstr(subkey);
        let status = RegOpenKeyExW(HKEY_CURRENT_USER, PCWSTR(sk.as_ptr()), 0, KEY_READ | KEY_WRITE, &mut key);
        if status.is_err() {
            log(format!("打开注册表失败: {}", subkey));
            return false;
        }
        let n = wstr(name);
        let st = RegSetValueExW(key, PCWSTR(n.as_ptr()), 0, ty, Some(value));
        let _ = RegCloseKey(key);
        st.is_ok()
    }
}

fn reg_set_sz(subkey: &str, name: &str, value: &str) -> bool {
    let wide: Vec<u16> = value.encode_utf16().chain(std::iter::once(0)).collect();
    let bytes: Vec<u8> = wide.iter().flat_map(|u| u.to_le_bytes()).collect();
    reg_set(subkey, name, &bytes, REG_SZ)
}

fn reg_set_dword(subkey: &str, name: &str, value: u32) -> bool {
    reg_set(subkey, name, &value.to_le_bytes(), REG_DWORD)
}

fn reg_create(subkey: &str) -> Option<HKEY> {
    unsafe {
        use windows::Win32::System::Registry::{RegCreateKeyExW, REG_OPTION_NON_VOLATILE};
        let mut key = HKEY::default();
        let sk = wstr(subkey);
        let status = RegCreateKeyExW(
            HKEY_CURRENT_USER,
            PCWSTR(sk.as_ptr()),
            0,
            PWSTR::null(),
            REG_OPTION_NON_VOLATILE,
            KEY_READ | KEY_WRITE,
            None,
            &mut key,
            None,
        );
        if status.is_ok() { Some(key) } else { None }
    }
}

fn reg_create_dword(subkey: &str, name: &str, value: u32) -> bool {
    let Some(key) = reg_create(subkey) else { return false };
    let n = wstr(name);
    let ok = unsafe { RegSetValueExW(key, PCWSTR(n.as_ptr()), 0, REG_DWORD, Some(&value.to_le_bytes())).is_ok() };
    unsafe { let _ = RegCloseKey(key); }
    ok
}

fn reg_create_default_sz(subkey: &str, value: &str) -> bool {
    let Some(key) = reg_create(subkey) else { return false };
    let wide: Vec<u16> = value.encode_utf16().chain(std::iter::once(0)).collect();
    let bytes: Vec<u8> = wide.iter().flat_map(|u| u.to_le_bytes()).collect();
    let ok = unsafe { RegSetValueExW(key, PCWSTR::null(), 0, REG_SZ, Some(&bytes)).is_ok() };
    unsafe { let _ = RegCloseKey(key); }
    ok
}

pub fn reg_get_dword(subkey: &str, name: &str) -> Option<u32> {
    unsafe {
        let mut key = HKEY::default();
        let sk = wstr(subkey);
        if RegOpenKeyExW(HKEY_CURRENT_USER, PCWSTR(sk.as_ptr()), 0, KEY_READ, &mut key).is_err() {
            return None;
        }
        let n = wstr(name);
        let mut ty = REG_DWORD;
        let mut buf = [0u8; 8];
        let mut len = buf.len() as u32;
        let st = RegQueryValueExW(key, PCWSTR(n.as_ptr()), None, Some(&mut ty), Some(buf.as_mut_ptr()), Some(&mut len));
        let _ = RegCloseKey(key);
        if st.is_ok() && len >= 4 {
            Some(u32::from_le_bytes([buf[0], buf[1], buf[2], buf[3]]))
        } else {
            None
        }
    }
}

pub fn reg_get_sz(subkey: &str, name: &str) -> Option<String> {
    unsafe {
        let mut key = HKEY::default();
        let sk = wstr(subkey);
        if RegOpenKeyExW(HKEY_CURRENT_USER, PCWSTR(sk.as_ptr()), 0, KEY_READ, &mut key).is_err() {
            return None;
        }
        let n = wstr(name);
        let mut ty = REG_SZ;
        let mut buf = vec![0u8; 2048];
        let mut len = buf.len() as u32;
        let st = RegQueryValueExW(key, PCWSTR(n.as_ptr()), None, Some(&mut ty), Some(buf.as_mut_ptr()), Some(&mut len));
        let _ = RegCloseKey(key);
        if st.is_err() {
            return None;
        }
        let words: Vec<u16> = buf[..len as usize]
            .chunks_exact(2)
            .map(|c| u16::from_le_bytes([c[0], c[1]]))
            .take_while(|u| *u != 0)
            .collect();
        Some(String::from_utf16_lossy(&words))
    }
}

pub fn broadcast_setting_change() {
    unsafe {
        SendMessageTimeoutW(
            HWND_BROADCAST,
            WM_SETTINGCHANGE,
            windows::Win32::Foundation::WPARAM(0),
            LPARAM(0),
            SMTO_NORMAL,
            200,
            None,
        );
    }
}

pub fn set_wallpaper(path: &Path) -> bool {
    unsafe {
        let p = path.to_string_lossy().to_string();
        let w = wstr(&p);
        let ok = SystemParametersInfoW(
            SPI_SETDESKWALLPAPER,
            0,
            Some(w.as_ptr() as *mut std::ffi::c_void),
            SPIF_UPDATEINIFILE | SPIF_SENDCHANGE,
        )
        .is_ok();
        if ok {
            let _ = reg_set_sz("Control Panel\\Desktop", "WallpaperStyle", "10");
            let _ = reg_set_sz("Control Panel\\Desktop", "TileWallpaper", "0");
        }
        ok
    }
}

pub fn set_dark_mode(dark: bool) {
    let v = if dark { 0 } else { 1 };
    let _ = reg_set_dword(
        "Software\\Microsoft\\Windows\\CurrentVersion\\Themes\\Personalize",
        "AppsUseLightTheme",
        v,
    );
    let _ = reg_set_dword(
        "Software\\Microsoft\\Windows\\CurrentVersion\\Themes\\Personalize",
        "SystemUsesLightTheme",
        v,
    );
    broadcast_setting_change();
}

pub fn set_transparency(on: bool) {
    let _ = reg_set_dword(
        "Software\\Microsoft\\Windows\\CurrentVersion\\Themes\\Personalize",
        "EnableTransparency",
        if on { 1 } else { 0 },
    );
    broadcast_setting_change();
}

fn find_desktop_listview() -> HWND {
    unsafe {
        let progman = FindWindowW(windows::core::w!("Progman"), PCWSTR::null()).unwrap_or(HWND::default());
        let mut roots = vec![progman];
        let shell = FindWindowW(windows::core::w!("Shell_TrayWnd"), PCWSTR::null());
        if let Ok(h) = shell {
            roots.push(h);
        }
        // 枚举顶层窗口，寻找 SHELLDLL_DefView
        let mut result = HWND::default();
        for root in roots {
            if root == HWND::default() {
                continue;
            }
            if let Ok(defview) = FindWindowExW(root, HWND::default(), windows::core::w!("SHELLDLL_DefView"), PCWSTR::null()) {
                if let Ok(list) = FindWindowExW(defview, HWND::default(), windows::core::w!("SysListView32"), PCWSTR::null()) {
                    result = list;
                    break;
                }
            }
        }
        result
    }
}

pub fn set_desktop_icons(show: bool) {
    let list = find_desktop_listview();
    if list != HWND::default() {
        unsafe {
            let _ = ShowWindow(list, if show { SW_SHOW } else { SW_HIDE });
        }
    }
}

pub fn desktop_icons_visible() -> bool {
    let list = find_desktop_listview();
    if list == HWND::default() {
        return true;
    }
    unsafe { windows::Win32::UI::WindowsAndMessaging::IsWindowVisible(list).as_bool() }
}

pub fn set_taskbar_autohide(on: bool) {
    unsafe {
        if let Ok(h) = FindWindowW(windows::core::w!("Shell_TrayWnd"), PCWSTR::null()) {
            let mut abd = APPBARDATA::default();
            abd.cbSize = std::mem::size_of::<APPBARDATA>() as u32;
            abd.hWnd = h;
            let state = if on { ABS_AUTOHIDE | ABS_ALWAYSONTOP } else { ABS_ALWAYSONTOP };
            abd.lParam = LPARAM(state as isize);
            SHAppBarMessage(ABM_SETSTATE, &mut abd);
        }
    }
}

#[repr(C)]
struct AccentPolicy {
    accent_state: u32,
    accent_flags: u32,
    gradient_color: u32,
    animation_id: u32,
}

#[repr(C)]
struct WindowCompositionAttribData {
    attrib: u32,
    data: *mut std::ffi::c_void,
    size: usize,
}

#[link(name = "user32")]
extern "system" {
    fn SetWindowCompositionAttribute(hwnd: HWND, data: *mut WindowCompositionAttribData) -> i32;
}

pub fn set_taskbar_transparent(on: bool) {
    unsafe {
        for class in ["Shell_TrayWnd", "Shell_SecondaryTrayWnd"] {
            if let Ok(h) = FindWindowW(&windows::core::HSTRING::from(class), PCWSTR::null()) {
                let mut policy = AccentPolicy {
                    accent_state: if on { 3 } else { 0 },
                    accent_flags: if on { 2 } else { 0 },
                    gradient_color: 0,
                    animation_id: 0,
                };
                let mut data = WindowCompositionAttribData {
                    attrib: 19,
                    data: &mut policy as *mut _ as *mut std::ffi::c_void,
                    size: std::mem::size_of::<AccentPolicy>(),
                };
                SetWindowCompositionAttribute(h, &mut data);
            }
        }
    }
}

pub fn apply_titlebar_dark(hwnd: HWND, dark: bool) {
    unsafe {
        let value: i32 = if dark { 1 } else { 0 };
        let _ = DwmSetWindowAttribute(
            hwnd,
            DWMWINDOWATTRIBUTE(20),
            &value as *const i32 as *const std::ffi::c_void,
            std::mem::size_of::<i32>() as u32,
        );
        let _ = DwmSetWindowAttribute(
            hwnd,
            DWMWINDOWATTRIBUTE(19),
            &value as *const i32 as *const std::ffi::c_void,
            std::mem::size_of::<i32>() as u32,
        );
    }
}

pub fn set_autostart(on: bool, exe: &Path) -> bool {
    let sub = "Software\\Microsoft\\Windows\\CurrentVersion\\Run";
    if on {
        let cmd = format!("\"{}\" --autostart", exe.display());
        reg_set_sz(sub, "CJX desktop", &cmd)
    } else {
        unsafe {
            let mut key = HKEY::default();
            let sk = wstr(sub);
            if RegOpenKeyExW(HKEY_CURRENT_USER, PCWSTR(sk.as_ptr()), 0, KEY_READ | KEY_WRITE, &mut key).is_err() {
                return false;
            }
            let name = wstr("CJX desktop");
            let st = windows::Win32::System::Registry::RegDeleteValueW(key, PCWSTR(name.as_ptr()));
            let _ = RegCloseKey(key);
            st.is_ok()
        }
    }
}

pub fn get_work_area() -> (i32, i32, i32, i32) {
    unsafe {
        let mut rect = RECT::default();
        if SystemParametersInfoW(
            SPI_GETWORKAREA,
            0,
            Some(&mut rect as *mut _ as *mut std::ffi::c_void),
            SYSTEM_PARAMETERS_INFO_UPDATE_FLAGS(0),
        )
        .is_ok()
        {
            (rect.left, rect.top, rect.right, rect.bottom)
        } else {
            let (w, h) = screen_size();
            (0, 0, w, h)
        }
    }
}

pub fn screen_size() -> (i32, i32) {
    unsafe {
        use windows::Win32::UI::WindowsAndMessaging::{GetSystemMetrics, SM_CXSCREEN, SM_CYSCREEN};
        (GetSystemMetrics(SM_CXSCREEN), GetSystemMetrics(SM_CYSCREEN))
    }
}

pub fn launch(path: &str) {
    unsafe {
        use windows::Win32::UI::Shell::ShellExecuteW;
        use windows::Win32::UI::WindowsAndMessaging::SW_SHOWNORMAL;
        let op = wstr("open");
        let file = wstr(path);
        ShellExecuteW(None, PCWSTR(op.as_ptr()), PCWSTR(file.as_ptr()), PCWSTR::null(), PCWSTR::null(), SW_SHOWNORMAL);
    }
}

/// 若目标应用已在运行且存在可见主窗口，则恢复并置前该窗口，返回 true；否则返回 false 由调用方启动新实例
pub fn activate_running(path: &str) -> bool {
    use windows::Win32::Foundation::CloseHandle;
    use windows::Win32::System::Diagnostics::ToolHelp::{
        CreateToolhelp32Snapshot, Process32FirstW, Process32NextW, PROCESSENTRY32W, TH32CS_SNAPPROCESS,
    };
    use windows::Win32::UI::WindowsAndMessaging::{
        BringWindowToTop, EnumWindows, GetClassNameW, GetForegroundWindow, GetWindow,
        GetWindowLongW, GetWindowTextLengthW, GetWindowThreadProcessId, IsIconic,
        SetForegroundWindow, SetWindowPos, GW_OWNER, GWL_EXSTYLE, HWND_NOTOPMOST, HWND_TOPMOST,
        SWP_NOMOVE, SWP_NOSIZE, SWP_SHOWWINDOW, SW_RESTORE, SW_SHOW,
    };
    let target = match Path::new(path).file_name().and_then(|n| n.to_str()) {
        Some(n) if n.to_ascii_lowercase().ends_with(".exe") => n.to_ascii_lowercase(),
        _ => return false,
    };
    let mut pids: Vec<u32> = Vec::new();
    unsafe {
        let Ok(snapshot) = CreateToolhelp32Snapshot(TH32CS_SNAPPROCESS, 0) else { return false };
        let mut entry = PROCESSENTRY32W::default();
        entry.dwSize = std::mem::size_of::<PROCESSENTRY32W>() as u32;
        let mut ok = Process32FirstW(snapshot, &mut entry).is_ok();
        while ok {
            let len = entry.szExeFile.iter().position(|c| *c == 0).unwrap_or(entry.szExeFile.len());
            let name = String::from_utf16_lossy(&entry.szExeFile[..len]).to_ascii_lowercase();
            if name == target {
                pids.push(entry.th32ProcessID);
            }
            ok = Process32NextW(snapshot, &mut entry).is_ok();
        }
        let _ = CloseHandle(snapshot);
    }
    if pids.is_empty() {
        return false;
    }
    struct Ctx {
        pids: Vec<u32>,
        best: HWND,
        best_area: i64,
    }
    unsafe extern "system" fn cb(hwnd: HWND, l: LPARAM) -> BOOL {
        let ctx = &mut *(l.0 as *mut Ctx);
        let mut pid = 0u32;
        GetWindowThreadProcessId(hwnd, Some(&mut pid as *mut u32));
        if !ctx.pids.contains(&pid) {
            return BOOL(1);
        }
        if !windows::Win32::UI::WindowsAndMessaging::IsWindowVisible(hwnd).as_bool() {
            return BOOL(1);
        }
        if let Ok(owner) = GetWindow(hwnd, GW_OWNER) {
            if owner != HWND::default() {
                return BOOL(1);
            }
        }
        let ex = GetWindowLongW(hwnd, GWL_EXSTYLE) as u32;
        if ex & 0x0000_0080 != 0 {
            return BOOL(1);
        }
        if GetWindowTextLengthW(hwnd) <= 0 {
            return BOOL(1);
        }
        let mut cls = [0u16; 128];
        let n = GetClassNameW(hwnd, &mut cls);
        let class_name = if n > 0 { String::from_utf16_lossy(&cls[..n as usize]) } else { String::new() };
        if matches!(
            class_name.as_str(),
            "Progman" | "WorkerW" | "Shell_TrayWnd" | "Shell_SecondaryTrayWnd" | "Windows.UI.Core.CoreWindow"
        ) {
            return BOOL(1);
        }
        let iconic = IsIconic(hwnd).as_bool();
        let area = if iconic {
            1
        } else {
            let mut r = RECT::default();
            if GetWindowRect(hwnd, &mut r).is_err() {
                return BOOL(1);
            }
            let w = (r.right - r.left).max(0) as i64;
            let h = (r.bottom - r.top).max(0) as i64;
            if w < 200 || h < 150 {
                return BOOL(1);
            }
            w * h
        };
        if area > ctx.best_area {
            ctx.best_area = area;
            ctx.best = hwnd;
        }
        BOOL(1)
    }
    let mut ctx = Ctx { pids, best: HWND::default(), best_area: 0 };
    unsafe {
        let _ = EnumWindows(Some(cb), LPARAM(&mut ctx as *mut Ctx as isize));
        if ctx.best == HWND::default() {
            return false;
        }
        if IsIconic(ctx.best).as_bool() {
            let _ = ShowWindow(ctx.best, SW_RESTORE);
        } else {
            let _ = ShowWindow(ctx.best, SW_SHOW);
        }
        let _ = SetForegroundWindow(ctx.best);
        if GetForegroundWindow() != ctx.best {
            let fg = GetForegroundWindow();
            let fg_tid = GetWindowThreadProcessId(fg, None);
            let cur_tid = windows::Win32::System::Threading::GetCurrentThreadId();
            let _ = windows::Win32::System::Threading::AttachThreadInput(cur_tid, fg_tid, BOOL(1));
            let _ = BringWindowToTop(ctx.best);
            let _ = SetForegroundWindow(ctx.best);
            let _ = windows::Win32::System::Threading::AttachThreadInput(cur_tid, fg_tid, BOOL(0));
        }
        if GetForegroundWindow() != ctx.best {
            // 最后兜底：临时置顶再取消置顶，尽量把已有窗口带到最前
            let flags = SWP_NOMOVE | SWP_NOSIZE | SWP_SHOWWINDOW;
            let _ = SetWindowPos(ctx.best, HWND_TOPMOST, 0, 0, 0, 0, flags);
            let _ = SetWindowPos(ctx.best, HWND_NOTOPMOST, 0, 0, 0, 0, flags);
            let _ = SetForegroundWindow(ctx.best);
        }
        true
    }
}

pub fn single_instance() -> Option<HANDLE> {
    unsafe {
        let name = wstr("Local\\CJX_Desktop_SingleInstance_2026");
        let handle = CreateMutexW(None, BOOL(0), PCWSTR(name.as_ptr())).ok()?;
        if windows::Win32::Foundation::GetLastError() == WIN32_ERROR(183) {
            return None;
        }
        Some(handle)
    }
}

static FOUND_WND: std::sync::atomic::AtomicIsize = std::sync::atomic::AtomicIsize::new(0);

unsafe extern "system" fn find_title_cb(hwnd: HWND, _l: LPARAM) -> BOOL {
    use windows::Win32::UI::WindowsAndMessaging::GetWindowTextW;
    let mut buf = [0u16; 256];
    let n = GetWindowTextW(hwnd, &mut buf);
    if n > 0 {
        let title = String::from_utf16_lossy(&buf[..n as usize]);
        if title == "CJX desktop" {
            FOUND_WND.store(hwnd.0 as isize, std::sync::atomic::Ordering::SeqCst);
            return BOOL(0);
        }
    }
    BOOL(1)
}

pub fn focus_existing_window() {
    unsafe {
        use windows::Win32::UI::WindowsAndMessaging::{
            EnumWindows, SetForegroundWindow, ShowWindow, SW_RESTORE,
        };
        FOUND_WND.store(0, std::sync::atomic::Ordering::SeqCst);
        let _ = EnumWindows(Some(find_title_cb), LPARAM(0));
        let v = FOUND_WND.load(std::sync::atomic::Ordering::SeqCst);
        if v != 0 {
            let h = HWND(v as *mut std::ffi::c_void);
            let _ = ShowWindow(h, SW_RESTORE);
            let _ = SetForegroundWindow(h);
        }
    }
}

// ---------------- 指针 ----------------
pub fn cursor_registry_values() -> BTreeMap<String, String> {
    let mut out = BTreeMap::new();
    for (key, _) in CURSOR_KEYS {
        let v = reg_get_sz("Control Panel\\Cursors", key).unwrap_or_default();
        out.insert(key.to_string(), v);
    }
    out
}

pub fn default_cursor_values() -> BTreeMap<String, String> {
    let root = std::env::var("SystemRoot").unwrap_or_else(|_| "C:\\Windows".into());
    let mut out = BTreeMap::new();
    for (key, file) in CURSOR_KEYS {
        out.insert(key.to_string(), format!("{}\\Cursors\\{}", root, file));
    }
    out
}

pub fn apply_cursor_values(values: &BTreeMap<String, String>) -> bool {
    let mut ok = true;
    for (key, _) in CURSOR_KEYS {
        let v = values.get(*key).cloned().unwrap_or_default();
        if !reg_set_sz("Control Panel\\Cursors", key, &v) {
            ok = false;
        }
    }
    // 方案名置空，避免资源管理器切回旧方案
    let _ = reg_set_sz("Control Panel\\Cursors", "(default)", "");
    let _ = reg_set_sz("Control Panel\\Cursors", "Scheme Source", "1");
    unsafe {
        use windows::Win32::UI::WindowsAndMessaging::SPI_SETCURSORS;
        let _ = SystemParametersInfoW(SPI_SETCURSORS, 0, None, SPIF_UPDATEINIFILE | SPIF_SENDCHANGE);
    }
    ok
}

pub fn apply_cursor_options(cfg: &crate::config::CursorCfg) {
    let _ = reg_set_dword("Control Panel\\Cursors", "CursorBaseSize", cfg.base_size.clamp(16, 96));
    let _ = reg_set_sz("Control Panel\\Mouse", "MouseSpeed", if cfg.precision { "1" } else { "0" });
    let _ = reg_set_sz("Control Panel\\Mouse", "MouseThreshold1", if cfg.precision { "6" } else { "0" });
    let _ = reg_set_sz("Control Panel\\Mouse", "MouseThreshold2", if cfg.precision { "10" } else { "0" });
    unsafe {
        use windows::Win32::UI::WindowsAndMessaging::SPI_SETMOUSETRAILS;
        let _ = SystemParametersInfoW(
            SPI_SETMOUSETRAILS,
            if cfg.trails { 7 } else { 0 },
            None,
            SPIF_UPDATEINIFILE | SPIF_SENDCHANGE,
        );
        let set_cursor_shadow: windows::Win32::UI::WindowsAndMessaging::SYSTEM_PARAMETERS_INFO_ACTION =
            std::mem::transmute(0x101Bu32);
        let _ = SystemParametersInfoW(
            set_cursor_shadow,
            0,
            Some(cfg.shadow as usize as *mut std::ffi::c_void),
            SPIF_UPDATEINIFILE | SPIF_SENDCHANGE,
        );
    }
    broadcast_setting_change();
}

pub fn apply_mods(cfg: &crate::config::ModsCfg, old: &crate::config::ModsCfg) {
    let advanced = "Software\\Microsoft\\Windows\\CurrentVersion\\Explorer\\Advanced";
    if cfg.file_extensions != old.file_extensions {
        let _ = reg_set_dword(advanced, "HideFileExt", if cfg.file_extensions { 0 } else { 1 });
    }
    if cfg.hidden_files != old.hidden_files {
        let _ = reg_set_dword(advanced, "Hidden", if cfg.hidden_files { 1 } else { 2 });
    }
    if cfg.taskbar_left != old.taskbar_left {
        let _ = reg_set_dword(advanced, "TaskbarAl", if cfg.taskbar_left { 0 } else { 1 });
    }
    if cfg.disable_widgets != old.disable_widgets {
        let _ = reg_set_dword(advanced, "TaskbarDa", if cfg.disable_widgets { 0 } else { 1 });
    }
    if cfg.disable_search != old.disable_search {
        let _ = reg_create_dword(
            "Software\\Policies\\Microsoft\\Windows\\Explorer",
            "DisableSearchBoxSuggestions",
            if cfg.disable_search { 1 } else { 0 },
        );
    }
    if cfg.classic_menu != old.classic_menu {
        let classic = "Software\\Classes\\CLSID\\{86ca1aa0-34aa-4e8b-a509-50c905bae2a2}\\InprocServer32";
        if cfg.classic_menu {
            let _ = reg_create_default_sz(classic, "");
        } else {
            unsafe {
                let _ = windows::Win32::System::Registry::RegDeleteTreeW(HKEY_CURRENT_USER, PCWSTR(wstr(classic).as_ptr()));
            }
        }
    }
    if cfg.fast_menu != old.fast_menu {
        let _ = reg_set_sz("Control Panel\\Desktop", "MenuShowDelay", if cfg.fast_menu { "80" } else { "400" });
    }
    if cfg.snap_assist != old.snap_assist {
        let _ = reg_set_sz("Control Panel\\Desktop", "WindowArrangementActive", if cfg.snap_assist { "1" } else { "0" });
    }
    if cfg.file_extensions != old.file_extensions || cfg.hidden_files != old.hidden_files {
        unsafe {
            windows::Win32::UI::Shell::SHChangeNotify(
                windows::Win32::UI::Shell::SHCNE_ASSOCCHANGED,
                windows::Win32::UI::Shell::SHCNF_IDLIST,
                None,
                None,
            );
        }
    }
    broadcast_setting_change();
}

pub fn restart_explorer() {
    use std::os::windows::process::CommandExt;
    let _ = std::process::Command::new("taskkill")
        .args(["/F", "/IM", "explorer.exe"])
        .creation_flags(0x08000000)
        .output();
    std::thread::sleep(std::time::Duration::from_millis(500));
    let _ = std::process::Command::new("explorer.exe").creation_flags(0x08000000).spawn();
}

pub fn running_process_names() -> std::collections::HashSet<String> {
    use windows::Win32::Foundation::CloseHandle;
    use windows::Win32::System::Diagnostics::ToolHelp::{
        CreateToolhelp32Snapshot, Process32FirstW, Process32NextW, PROCESSENTRY32W, TH32CS_SNAPPROCESS,
    };
    let mut out = std::collections::HashSet::new();
    unsafe {
        let Ok(snapshot) = CreateToolhelp32Snapshot(TH32CS_SNAPPROCESS, 0) else { return out };
        let mut entry = PROCESSENTRY32W::default();
        entry.dwSize = std::mem::size_of::<PROCESSENTRY32W>() as u32;
        let mut ok = Process32FirstW(snapshot, &mut entry).is_ok();
        while ok {
            let len = entry.szExeFile.iter().position(|c| *c == 0).unwrap_or(entry.szExeFile.len());
            out.insert(String::from_utf16_lossy(&entry.szExeFile[..len]).to_ascii_lowercase());
            ok = Process32NextW(snapshot, &mut entry).is_ok();
        }
        let _ = CloseHandle(snapshot);
    }
    out
}

pub fn should_pause_wallpaper(fullscreen: bool, battery: bool) -> bool {
    if battery {
        unsafe {
            let mut status = windows::Win32::System::Power::SYSTEM_POWER_STATUS::default();
            if windows::Win32::System::Power::GetSystemPowerStatus(&mut status).is_ok()
                && status.ACLineStatus == 0
            {
                return true;
            }
        }
    }
    if !fullscreen {
        return false;
    }
    unsafe {
        use windows::Win32::UI::WindowsAndMessaging::{GetForegroundWindow, GetWindowLongPtrW, GetWindowTextW, GWL_STYLE, WS_CAPTION};
        let hwnd = GetForegroundWindow();
        if hwnd == HWND::default() {
            return false;
        }
        let mut title = [0u16; 256];
        let len = GetWindowTextW(hwnd, &mut title);
        let title = String::from_utf16_lossy(&title[..len.max(0) as usize]);
        if title.starts_with("CJX desktop") {
            return false;
        }
        if let Some(rect) = window_rect(hwnd) {
            let (w, h) = screen_size();
            let style = GetWindowLongPtrW(hwnd, GWL_STYLE) as u32;
            let borderless = style & WS_CAPTION.0 == 0;
            return borderless && rect.left <= 0 && rect.top <= 0 && rect.right >= w && rect.bottom >= h && !title.is_empty();
        }
    }
    false
}

// ---------------- 图标提取 ----------------
pub fn extract_icon(path: &str, out: &Path) -> bool {
    unsafe {
        let _ = CoInitializeEx(None, COINIT_APARTMENTTHREADED);
        let wide = wstr(path);
        let factory: windows::core::Result<IShellItemImageFactory> =
            SHCreateItemFromParsingName(PCWSTR(wide.as_ptr()), None);
        let factory = match factory {
            Ok(f) => f,
            Err(e) => {
                log(format!("图标提取失败 {}: {}", path, e));
                return false;
            }
        };
        let hbmp = match factory.GetImage(SIZE { cx: 64, cy: 64 }, SIIGBF_ICONONLY | SIIGBF_BIGGERSIZEOK) {
            Ok(h) => h,
            Err(e) => {
                log(format!("GetImage 失败 {}: {}", path, e));
                return false;
            }
        };
        let result = hbitmap_to_png(hbmp, out);
        let _ = DeleteObject(hbmp);
        result
    }
}

unsafe fn hbitmap_to_png(hbmp: HBITMAP, out: &Path) -> bool {
    let hdc: HDC = CreateCompatibleDC(HDC::default());
    if hdc == HDC::default() {
        return false;
    }
    let mut bi = BITMAPINFO::default();
    bi.bmiHeader.biSize = std::mem::size_of::<BITMAPINFOHEADER>() as u32;
    bi.bmiHeader.biWidth = 64;
    bi.bmiHeader.biHeight = -64;
    bi.bmiHeader.biPlanes = 1;
    bi.bmiHeader.biBitCount = 32;
    bi.bmiHeader.biCompression = 0;
    let mut buf = vec![0u8; 64 * 64 * 4];
    let lines = GetDIBits(
        hdc,
        hbmp,
        0,
        64,
        Some(buf.as_mut_ptr() as *mut std::ffi::c_void),
        &mut bi,
        DIB_RGB_COLORS,
    );
    let _ = DeleteDC(hdc);
    if lines == 0 {
        return false;
    }
    let mut has_alpha = false;
    for px in buf.chunks_exact(4) {
        if px[3] != 0 {
            has_alpha = true;
            break;
        }
    }
    let mut rgba = Vec::with_capacity(buf.len());
    for px in buf.chunks_exact(4) {
        let a = if has_alpha { px[3] } else { 255 };
        rgba.extend_from_slice(&[px[2], px[1], px[0], a]);
    }
    match image::RgbaImage::from_raw(64, 64, rgba) {
        Some(img) => img.save(out).is_ok(),
        None => false,
    }
}

// ---------------- 文件对话框 ----------------
pub fn open_files(owner: HWND, title: &str, filter: &str, multi: bool) -> Vec<PathBuf> {
    unsafe {
        let mut file_buf = vec![0u16; 65536];
        let title_w = wstr(title);
        let filter_w: Vec<u16> = filter.encode_utf16().chain(std::iter::once(0)).collect();
        let mut ofn = OPENFILENAMEW::default();
        ofn.lStructSize = std::mem::size_of::<OPENFILENAMEW>() as u32;
        ofn.hwndOwner = owner;
        ofn.lpstrFilter = PCWSTR(filter_w.as_ptr());
        ofn.lpstrFile = PWSTR(file_buf.as_mut_ptr());
        ofn.nMaxFile = file_buf.len() as u32;
        ofn.lpstrTitle = PCWSTR(title_w.as_ptr());
        ofn.Flags = OFN_EXPLORER | OFN_FILEMUSTEXIST | OFN_PATHMUSTEXIST | OFN_NOCHANGEDIR;
        if multi {
            ofn.Flags |= OFN_ALLOWMULTISELECT;
        }
        let ok = GetOpenFileNameW(&mut ofn);
        if !ok.as_bool() {
            return Vec::new();
        }
        let mut paths = Vec::new();
        let mut idx = 0usize;
        let mut segments: Vec<String> = Vec::new();
        loop {
            let mut end = idx;
            while end < file_buf.len() && file_buf[end] != 0 {
                end += 1;
            }
            if end == idx {
                break;
            }
            segments.push(String::from_utf16_lossy(&file_buf[idx..end]));
            idx = end + 1;
            if idx >= file_buf.len() {
                break;
            }
        }
        if segments.len() == 1 {
            paths.push(PathBuf::from(&segments[0]));
        } else if segments.len() > 1 {
            let dir = PathBuf::from(&segments[0]);
            for seg in &segments[1..] {
                paths.push(dir.join(seg));
            }
        }
        paths
    }
}

pub fn save_file(owner: HWND, title: &str, filter: &str, default_name: &str, default_ext: &str) -> Option<PathBuf> {
    unsafe {
        let mut file_buf = vec![0u16; 4096];
        let name: Vec<u16> = default_name.encode_utf16().chain(std::iter::once(0)).collect();
        for (i, ch) in name.iter().enumerate() {
            if i < file_buf.len() {
                file_buf[i] = *ch;
            }
        }
        let title_w = wstr(title);
        let ext_w = wstr(default_ext);
        let filter_w: Vec<u16> = filter.encode_utf16().chain(std::iter::once(0)).collect();
        let mut ofn = OPENFILENAMEW::default();
        ofn.lStructSize = std::mem::size_of::<OPENFILENAMEW>() as u32;
        ofn.hwndOwner = owner;
        ofn.lpstrFilter = PCWSTR(filter_w.as_ptr());
        ofn.lpstrFile = PWSTR(file_buf.as_mut_ptr());
        ofn.nMaxFile = file_buf.len() as u32;
        ofn.lpstrTitle = PCWSTR(title_w.as_ptr());
        ofn.lpstrDefExt = PCWSTR(ext_w.as_ptr());
        ofn.Flags = OFN_EXPLORER | OFN_PATHMUSTEXIST | OFN_OVERWRITEPROMPT | OFN_NOCHANGEDIR;
        let ok = GetSaveFileNameW(&mut ofn);
        if !ok.as_bool() {
            return None;
        }
        let len = file_buf.iter().position(|c| *c == 0).unwrap_or(0);
        Some(PathBuf::from(String::from_utf16_lossy(&file_buf[..len])))
    }
}

pub fn set_window_no_activate(hwnd: HWND) {
    use windows::Win32::UI::WindowsAndMessaging::{GetWindowLongPtrW, SetWindowLongPtrW, GWL_EXSTYLE, WS_EX_NOACTIVATE, WS_EX_TOOLWINDOW};
    unsafe {
        let ex = GetWindowLongPtrW(hwnd, GWL_EXSTYLE) as u32;
        let ex = ex | WS_EX_TOOLWINDOW.0 | WS_EX_NOACTIVATE.0;
        SetWindowLongPtrW(hwnd, GWL_EXSTYLE, ex as isize);
    }
}

pub fn window_rect(hwnd: HWND) -> Option<RECT> {
    unsafe {
        let mut r = RECT::default();
        if GetWindowRect(hwnd, &mut r).is_ok() {
            Some(r)
        } else {
            None
        }
    }
}

pub fn place_window(hwnd: HWND, x: i32, y: i32, w: i32, h: i32, topmost: bool) {
    unsafe {
        let after = if topmost { HWND_TOPMOST } else { HWND_TOP };
        let _ = SetWindowPos(hwnd, after, x, y, w, h, SWP_NOACTIVATE | SWP_SHOWWINDOW);
    }
}

pub fn make_bottom(hwnd: HWND) {
    unsafe {
        let _ = SetWindowPos(hwnd, HWND_BOTTOM, 0, 0, 0, 0, SWP_NOACTIVATE);
    }
}

/// 清除窗口的非客户区边框样式。
/// SetWindowRgn 裁剪后，残留的 WS_BORDER / WS_EX_WINDOWEDGE 会沿着区域边缘
/// 画出一圈白色细线（Dock 顶部的白色横条就是这么来的）。
fn clear_nc_frame(hwnd: HWND) {
    use windows::Win32::UI::WindowsAndMessaging::*;
    unsafe {
        let style = GetWindowLongPtrW(hwnd, GWL_STYLE) as u32;
        let style = style & !(WS_BORDER.0 | WS_DLGFRAME.0 | WS_CAPTION.0 | WS_THICKFRAME.0);
        SetWindowLongPtrW(hwnd, GWL_STYLE, style as isize);
        let ex = GetWindowLongPtrW(hwnd, GWL_EXSTYLE) as u32;
        let ex = ex & !(WS_EX_WINDOWEDGE.0 | WS_EX_DLGMODALFRAME.0 | WS_EX_STATICEDGE.0 | WS_EX_CLIENTEDGE.0);
        SetWindowLongPtrW(hwnd, GWL_EXSTYLE, ex as isize);
        let _ = SetWindowPos(
            hwnd,
            HWND::default(),
            0, 0, 0, 0,
            SWP_FRAMECHANGED | SWP_NOMOVE | SWP_NOSIZE | SWP_NOZORDER | SWP_NOACTIVATE,
        );
    }
}

/// Windows 11 优先交给 DWM 做圆角：边缘有抗锯齿，也不会产生区域裁剪的白线。
/// 返回 false 表示系统不支持（Windows 10），调用方回退到区域裁剪。
fn set_dwm_round_corners(hwnd: HWND) -> bool {
    use windows::Win32::Graphics::Dwm::{DwmSetWindowAttribute, DWMWINDOWATTRIBUTE};
    unsafe {
        // DWMWA_WINDOW_CORNER_PREFERENCE = 33, DWMWCP_ROUND = 2
        let attr: DWMWINDOWATTRIBUTE = std::mem::transmute(33u32);
        let pref: u32 = 2;
        DwmSetWindowAttribute(hwnd, attr, &pref as *const _ as *const std::ffi::c_void, 4).is_ok()
    }
}

/// 把窗口裁剪成圆角矩形（DPI 缩放后的物理尺寸）
pub fn set_round_region(hwnd: HWND, w: i32, h: i32, radius: i32) {
    use windows::Win32::Graphics::Gdi::{CreateRoundRectRgn, SetWindowRgn, HRGN};
    unsafe {
        clear_nc_frame(hwnd);
        if set_dwm_round_corners(hwnd) {
            // 移除旧的裁剪区域，圆角完全交给 DWM
            let _ = SetWindowRgn(hwnd, HRGN::default(), true);
            return;
        }
        let rgn = CreateRoundRectRgn(0, 0, w + 1, h + 1, radius * 2, radius * 2);
        if !rgn.is_invalid() {
            let _ = SetWindowRgn(hwnd, rgn, true);
        }
    }
}

// ---------------- 性能统计 ----------------
#[derive(Clone, serde::Serialize, Debug, Default)]
pub struct Stats {
    pub cpu: f32,
    pub ram: f32,
    pub gpu: f32,
    pub fps: u32,
    pub ram_total: f32,
}

pub struct StatsMonitor {
    last_cpu: u64,
    last_tick: std::time::Instant,
    gpu_query: Option<(isize, isize)>,
    gpu_cache: f32,
    gpu_age: u32,
    cpu_count: usize,
}

impl StatsMonitor {
    pub fn new() -> Self {
        unsafe {
            let mut query: isize = 0;
            let mut gpu_query = None;
            if PdhOpenQueryW(PCWSTR::null(), 0, &mut query) == 0 {
                let mut counter: isize = 0;
                if PdhAddEnglishCounterW(query, windows::core::w!("\\GPU Engine(*)\\Utilization Percentage"), 0, &mut counter) == 0 {
                    let _ = PdhCollectQueryData(query);
                    gpu_query = Some((query, counter));
                } else {
                    let _ = PdhCloseQuery(query);
                }
            }
            StatsMonitor {
                last_cpu: 0,
                last_tick: std::time::Instant::now(),
                gpu_query,
                gpu_cache: 0.0,
                gpu_age: 0,
                cpu_count: std::thread::available_parallelism().map(|n| n.get()).unwrap_or(4),
            }
        }
    }

    fn process_cpu_time() -> u64 {
        unsafe {
            let mut creation = windows::Win32::Foundation::FILETIME::default();
            let mut exit = windows::Win32::Foundation::FILETIME::default();
            let mut kernel = windows::Win32::Foundation::FILETIME::default();
            let mut user = windows::Win32::Foundation::FILETIME::default();
            if GetProcessTimes(GetCurrentProcess(), &mut creation, &mut exit, &mut kernel, &mut user).is_ok() {
                let k = ((kernel.dwHighDateTime as u64) << 32) | kernel.dwLowDateTime as u64;
                let u = ((user.dwHighDateTime as u64) << 32) | user.dwLowDateTime as u64;
                k + u
            } else {
                0
            }
        }
    }

    fn gpu_usage(&mut self) -> f32 {
        let Some((query, counter)) = self.gpu_query else { return -1.0 };
        unsafe {
            if PdhCollectQueryData(query) != 0 {
                return -1.0;
            }
            let mut size = 0u32;
            let mut count = 0u32;
            let _ = PdhGetFormattedCounterArrayW(counter, PDH_FMT_DOUBLE, &mut size, &mut count, None);
            if size == 0 {
                return 0.0;
            }
            let mut buf = vec![0u8; size as usize];
            let items = buf.as_mut_ptr() as *mut PDH_FMT_COUNTERVALUE_ITEM_W;
            if PdhGetFormattedCounterArrayW(counter, PDH_FMT_DOUBLE, &mut size, &mut count, Some(items)) != 0 {
                return -1.0;
            }
            let mut peak = 0.0f64;
            for i in 0..count as usize {
                let item = &*items.add(i);
                if item.FmtValue.CStatus == 0 {
                    let v = item.FmtValue.Anonymous.doubleValue;
                    if v > peak {
                        peak = v;
                    }
                }
            }
            (peak.min(100.0)) as f32
        }
    }

    pub fn sample(&mut self, fps: u32) -> Stats {
        unsafe {
            let mut mem = PROCESS_MEMORY_COUNTERS::default();
            let ram = if K32GetProcessMemoryInfo(GetCurrentProcess(), &mut mem, std::mem::size_of::<PROCESS_MEMORY_COUNTERS>() as u32).as_bool() {
                mem.WorkingSetSize as f32 / 1024.0 / 1024.0
            } else {
                0.0
            };
            let now = std::time::Instant::now();
            let cpu_time = Self::process_cpu_time();
            let elapsed = now.duration_since(self.last_tick).as_secs_f64().max(0.001);
            let delta = cpu_time.saturating_sub(self.last_cpu) as f64;
            // FILETIME 100ns
            let cpu = (delta / 10_000_000.0 / elapsed / self.cpu_count as f64 * 100.0) as f32;
            self.last_cpu = cpu_time;
            self.last_tick = now;

            let mut ms = MEMORYSTATUSEX::default();
            ms.dwLength = std::mem::size_of::<MEMORYSTATUSEX>() as u32;
            let total = if GlobalMemoryStatusEx(&mut ms).is_ok() {
                ms.ullTotalPhys as f32 / 1024.0 / 1024.0
            } else {
                0.0
            };
            // GPU 计数器枚举开销较大，降低采样频率（每 3 次约 9 秒采样一次）
            if self.gpu_query.is_some() && (self.gpu_age == 0 || self.gpu_age >= 3) {
                self.gpu_cache = self.gpu_usage();
                self.gpu_age = 1;
            } else {
                self.gpu_age = self.gpu_age.saturating_add(1);
            }
            let gpu = self.gpu_cache;
            Stats { cpu: cpu.min(100.0), ram, gpu, fps, ram_total: total }
        }
    }
}

impl Drop for StatsMonitor {
    fn drop(&mut self) {
        if let Some((q, _)) = self.gpu_query {
            unsafe {
                let _ = PdhCloseQuery(q);
            }
        }
    }
}

pub fn read_appearance() -> (bool, bool, bool, bool) {
    let dark = reg_get_dword(
        "Software\\Microsoft\\Windows\\CurrentVersion\\Themes\\Personalize",
        "AppsUseLightTheme",
    )
    .map(|v| v == 0)
    .unwrap_or(true);
    let transparency = reg_get_dword(
        "Software\\Microsoft\\Windows\\CurrentVersion\\Themes\\Personalize",
        "EnableTransparency",
    )
    .map(|v| v == 1)
    .unwrap_or(true);
    (dark, transparency, desktop_icons_visible(), false)
}

pub fn file_mtime(path: &Path) -> u64 {
    std::fs::metadata(path)
        .ok()
        .and_then(|m| m.modified().ok())
        .and_then(|t| t.duration_since(std::time::UNIX_EPOCH).ok())
        .map(|d| d.as_secs())
        .unwrap_or(0)
}

pub fn last_windows_error() -> String {
    last_error_msg()
}

// ---------------- 系统信息与外观着色 ----------------

#[derive(Clone, serde::Serialize, Debug, Default)]
pub struct SystemInfo {
    pub major: u32,
    pub minor: u32,
    pub build: u32,
    pub name: String,
    pub display: String,
    pub cpu: String,
    pub ram_gb: f32,
    pub win11: bool,
}

fn reg_get_sz_hklm(subkey: &str, name: &str) -> Option<String> {
    use windows::Win32::System::Registry::HKEY_LOCAL_MACHINE;
    unsafe {
        let mut key = HKEY::default();
        let sk = wstr(subkey);
        if RegOpenKeyExW(HKEY_LOCAL_MACHINE, PCWSTR(sk.as_ptr()), 0, KEY_READ, &mut key).is_err() {
            return None;
        }
        let n = wstr(name);
        let mut ty = REG_SZ;
        let mut buf = vec![0u8; 2048];
        let mut len = buf.len() as u32;
        let st = RegQueryValueExW(key, PCWSTR(n.as_ptr()), None, Some(&mut ty), Some(buf.as_mut_ptr()), Some(&mut len));
        let _ = RegCloseKey(key);
        if st.is_err() {
            return None;
        }
        let words: Vec<u16> = buf[..len as usize]
            .chunks_exact(2)
            .map(|c| u16::from_le_bytes([c[0], c[1]]))
            .take_while(|u| *u != 0)
            .collect();
        Some(String::from_utf16_lossy(&words))
    }
}

fn reg_get_dword_hklm(subkey: &str, name: &str) -> Option<u32> {
    use windows::Win32::System::Registry::HKEY_LOCAL_MACHINE;
    unsafe {
        let mut key = HKEY::default();
        let sk = wstr(subkey);
        if RegOpenKeyExW(HKEY_LOCAL_MACHINE, PCWSTR(sk.as_ptr()), 0, KEY_READ, &mut key).is_err() {
            return None;
        }
        let n = wstr(name);
        let mut ty = REG_DWORD;
        let mut buf = [0u8; 8];
        let mut len = buf.len() as u32;
        let st = RegQueryValueExW(key, PCWSTR(n.as_ptr()), None, Some(&mut ty), Some(buf.as_mut_ptr()), Some(&mut len));
        let _ = RegCloseKey(key);
        if st.is_ok() && len >= 4 {
            Some(u32::from_le_bytes([buf[0], buf[1], buf[2], buf[3]]))
        } else {
            None
        }
    }
}

pub fn system_info() -> SystemInfo {
    let cv = "SOFTWARE\\Microsoft\\Windows NT\\CurrentVersion";
    let build = reg_get_sz_hklm(cv, "CurrentBuildNumber")
        .and_then(|s| s.trim().parse::<u32>().ok())
        .unwrap_or(0);
    let major = reg_get_dword_hklm(cv, "CurrentMajorVersionNumber").unwrap_or(10);
    let minor = reg_get_dword_hklm(cv, "CurrentMinorVersionNumber").unwrap_or(0);
    let display = reg_get_sz_hklm(cv, "DisplayVersion").unwrap_or_default();
    let mut name = reg_get_sz_hklm(cv, "ProductName").unwrap_or_else(|| "Windows".into());
    let win11 = build >= 22000;
    if win11 && name.contains("Windows 10") {
        name = name.replace("Windows 10", "Windows 11");
    }
    let cpu = reg_get_sz_hklm("HARDWARE\\DESCRIPTION\\System\\CentralProcessor\\0", "ProcessorNameString")
        .unwrap_or_default()
        .trim()
        .to_string();
    let mut mem = MEMORYSTATUSEX::default();
    mem.dwLength = std::mem::size_of::<MEMORYSTATUSEX>() as u32;
    let ram_gb = unsafe {
        if GlobalMemoryStatusEx(&mut mem).is_ok() {
            mem.ullTotalPhys as f32 / (1024.0 * 1024.0 * 1024.0)
        } else {
            0.0
        }
    };
    SystemInfo { major, minor, build, name, display, cpu, ram_gb, win11 }
}

fn hex_rgb(s: &str) -> (u8, u8, u8) {
    let t = s.trim().trim_start_matches('#');
    if t.len() >= 6 {
        (
            u8::from_str_radix(&t[0..2], 16).unwrap_or(11),
            u8::from_str_radix(&t[2..4], 16).unwrap_or(11),
            u8::from_str_radix(&t[4..6], 16).unwrap_or(16),
        )
    } else {
        (11, 11, 16)
    }
}

fn accent_argb(hex: &str, opacity: f32) -> u32 {
    let (r, g, b) = hex_rgb(hex);
    let a = (opacity.clamp(0.0, 100.0) / 100.0 * 255.0).round() as u32;
    (a << 24) | ((b as u32) << 16) | ((g as u32) << 8) | (r as u32)
}

unsafe fn apply_accent(hwnd: HWND, state: u32, flags: u32, color: u32) {
    let mut policy = AccentPolicy { accent_state: state, accent_flags: flags, gradient_color: color, animation_id: 0 };
    let mut data = WindowCompositionAttribData {
        attrib: 19,
        data: &mut policy as *mut _ as *mut std::ffi::c_void,
        size: std::mem::size_of::<AccentPolicy>(),
    };
    SetWindowCompositionAttribute(hwnd, &mut data);
}

unsafe fn apply_window_tint(class: &str, titles: &[&str], enabled: bool, color: &str, opacity: f32) {
    let class_w = wstr(class);
    for title in titles {
        let title_w = wstr(title);
        if let Ok(h) = FindWindowW(PCWSTR(class_w.as_ptr()), PCWSTR(title_w.as_ptr())) {
            if enabled {
                apply_accent(h, 3, 2, accent_argb(color, opacity));
            } else {
                apply_accent(h, 0, 0, 0);
            }
        }
    }
}

/// 任务栏、开始菜单、通知中心的底色与透明度（尽力而为，受 Windows 版本限制）
pub fn apply_appearance_tints(cfg: &crate::config::AppearanceCfg) {
    unsafe {
        for class in ["Shell_TrayWnd", "Shell_SecondaryTrayWnd"] {
            let cw = wstr(class);
            if let Ok(h) = FindWindowW(PCWSTR(cw.as_ptr()), PCWSTR::null()) {
                if cfg.taskbar_tint {
                    apply_accent(h, 3, 2, accent_argb(&cfg.taskbar_color, cfg.taskbar_opacity));
                } else if cfg.taskbar_transparent {
                    apply_accent(h, 3, 2, 0);
                } else {
                    apply_accent(h, 0, 0, 0);
                }
            }
        }
        apply_window_tint("Windows.UI.Core.CoreWindow", &["开始", "Start"], cfg.start_tint, &cfg.start_color, cfg.start_opacity);
        apply_window_tint(
            "Windows.UI.Core.CoreWindow",
            &["操作中心", "Action center", "通知中心", "Notification center"],
            cfg.notify_tint,
            &cfg.notify_color,
            cfg.notify_opacity,
        );
        apply_window_tint("ControlCenterWindow", &["控制中心", "Control Center"], cfg.notify_tint, &cfg.notify_color, cfg.notify_opacity);
    }
}

unsafe fn read_blob(blob: *mut std::ffi::c_void) -> String {
    let vtbl = *(blob as *const *const usize);
    let get_ptr: extern "system" fn(*mut std::ffi::c_void) -> *const u8 = std::mem::transmute(*vtbl.add(3));
    let get_size: extern "system" fn(*mut std::ffi::c_void) -> usize = std::mem::transmute(*vtbl.add(4));
    let ptr = get_ptr(blob);
    let len = get_size(blob);
    if ptr.is_null() || len == 0 {
        return String::new();
    }
    let bytes = std::slice::from_raw_parts(ptr, len.min(4096));
    String::from_utf8_lossy(bytes).to_string()
}

unsafe fn release_blob(blob: *mut std::ffi::c_void) {
    let vtbl = *(blob as *const *const usize);
    let release: extern "system" fn(*mut std::ffi::c_void) -> u32 = std::mem::transmute(*vtbl.add(2));
    release(blob);
}

/// 使用系统 d3dcompiler_47.dll 检查 HLSL 像素着色器语法
pub fn check_hlsl(code: &str) -> String {
    use windows::core::s;
    use windows::Win32::Foundation::FreeLibrary;
    use windows::Win32::System::LibraryLoader::{GetProcAddress, LoadLibraryW};
    unsafe {
        let Ok(dll) = LoadLibraryW(windows::core::w!("d3dcompiler_47.dll")) else {
            return "未找到 d3dcompiler_47.dll，源码已保存".into();
        };
        let Some(proc) = GetProcAddress(dll, s!("D3DCompile")) else {
            let _ = FreeLibrary(dll);
            return "d3dcompiler_47.dll 缺少 D3DCompile，源码已保存".into();
        };
        type D3DCompileFn = unsafe extern "system" fn(
            *const u8,
            usize,
            *const i8,
            *const std::ffi::c_void,
            *const std::ffi::c_void,
            *const i8,
            *const i8,
            u32,
            u32,
            *mut *mut std::ffi::c_void,
            *mut *mut std::ffi::c_void,
        ) -> i32;
        let compile: D3DCompileFn = std::mem::transmute(proc);
        let mut blob: *mut std::ffi::c_void = std::ptr::null_mut();
        let mut errs: *mut std::ffi::c_void = std::ptr::null_mut();
        let hr = compile(
            code.as_ptr(),
            code.len(),
            b"cjx_effect.hlsl\0".as_ptr() as *const i8,
            std::ptr::null(),
            std::ptr::null(),
            b"main\0".as_ptr() as *const i8,
            b"ps_5_0\0".as_ptr() as *const i8,
            0,
            0,
            &mut blob,
            &mut errs,
        );
        let msg = if !errs.is_null() { read_blob(errs) } else { String::new() };
        if !blob.is_null() {
            release_blob(blob);
        }
        if !errs.is_null() {
            release_blob(errs);
        }
        let _ = FreeLibrary(dll);
        if hr >= 0 {
            "HLSL 编译通过（ps_5_0）".into()
        } else if msg.is_empty() {
            format!("HLSL 编译失败（0x{:08X}）", hr as u32)
        } else {
            let brief: Vec<&str> = msg.lines().filter(|l| !l.trim().is_empty()).take(6).collect();
            format!("HLSL 编译失败：{}", brief.join(" | "))
        }
    }
}

#[cfg(test)]
mod hlsl_tests {
    use super::*;

    #[test]
    fn checks_hlsl_shader() {
        let good = "float4 main(float4 pos : SV_POSITION, float2 uv : TEXCOORD0) : SV_Target { return float4(uv, 0.0, 1.0); }";
        let msg = check_hlsl(good);
        assert!(msg.contains("通过") || msg.contains("未找到") || msg.contains("缺少"), "unexpected: {}", msg);
        let bad = "this is not hlsl";
        let msg2 = check_hlsl(bad);
        assert!(!msg2.contains("编译通过"), "bad shader compiled: {}", msg2);
    }
}

/// 若本机存在 MSVC 编译器则检查 C++ 语法
pub fn check_cpp(code: &str, dir: &Path) -> String {
    use std::os::windows::process::CommandExt;
    let _ = std::fs::create_dir_all(dir);
    let tmp = dir.join("cjx_cpp_check.cpp");
    if std::fs::write(&tmp, code).is_err() {
        return "无法写入临时文件".into();
    }
    let script = format!(
        "cl /nologo /Zs /std:c++17 /EHsc \"{}\"",
        tmp.to_string_lossy().replace('"', "\"\"")
    );
    let out = std::process::Command::new("cmd")
        .args(["/C", &script])
        .creation_flags(0x08000000)
        .output();
    let _ = std::fs::remove_file(&tmp);
    match out {
        Ok(o) => {
            let text = format!("{}{}", String::from_utf8_lossy(&o.stdout), String::from_utf8_lossy(&o.stderr));
            if o.status.success() {
                "C++ 语法检查通过（MSVC cl）".into()
            } else if text.contains("不是内部或外部命令") || text.to_ascii_lowercase().contains("is not recognized") {
                "未检测到 MSVC 编译器 cl.exe，源码已保存".into()
            } else {
                let brief: Vec<&str> = text.lines().filter(|l| !l.trim().is_empty()).take(5).collect();
                format!("C++ 检查失败：{}", brief.join(" | "))
            }
        }
        Err(_) => "未检测到 MSVC 编译器 cl.exe，源码已保存".into(),
    }
}
