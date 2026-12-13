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
            let gpu = self.gpu_usage();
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
