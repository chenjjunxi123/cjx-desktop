use std::cell::Cell;
use std::path::{Path, PathBuf};
use std::sync::{Arc, OnceLock};

use tao::event_loop::EventLoopProxy;
use windows::Win32::Foundation::{HWND, LPARAM, LRESULT, WPARAM};
use windows::Win32::System::LibraryLoader::GetModuleHandleW;
use windows::Win32::UI::Shell::{
    Shell_NotifyIconW, NIF_ICON, NIF_MESSAGE, NIF_TIP, NIM_ADD, NIM_DELETE, NOTIFYICONDATAW,
};
use windows::Win32::UI::WindowsAndMessaging::{
    AppendMenuW, CreatePopupMenu, CreateWindowExW, DefWindowProcW, DestroyIcon, DestroyMenu,
    DestroyWindow, GetCursorPos, GetSystemMetrics, GetWindowLongPtrW, HICON, LoadImageW,
    PostMessageW, RegisterClassW, RegisterWindowMessageW, SetForegroundWindow, SetWindowLongPtrW,
    TrackPopupMenu, GWLP_USERDATA, IMAGE_ICON, LR_LOADFROMFILE, MF_SEPARATOR, MF_STRING,
    SM_CXSMICON, SM_CYSMICON, TPM_RETURNCMD, TPM_RIGHTBUTTON, WM_APP, WM_COMMAND,
    WM_LBUTTONDBLCLK, WM_NULL, WM_RBUTTONUP, WNDCLASSW,
};
use windows::core::{w, PCWSTR};

use crate::util::{log, wstr};
use crate::UserEvent;

const TRAY_ID: u32 = 1;
const CMD_SHOW: usize = 1001;
const CMD_TOGGLE: usize = 1002;
const CMD_QUIT: usize = 1003;

pub struct Tray {
    hwnd: HWND,
    ctx: *const TrayCtx,
}

struct TrayCtx {
    proxy: Arc<EventLoopProxy<UserEvent>>,
    icon_path: PathBuf,
    icon: Cell<isize>,
}

/// 资源管理器重启后系统会广播 TaskbarCreated，需要重新注册托盘图标
fn taskbar_created_msg() -> u32 {
    static MSG: OnceLock<u32> = OnceLock::new();
    *MSG.get_or_init(|| unsafe { RegisterWindowMessageW(w!("TaskbarCreated")) })
}

unsafe fn ctx_ptr(hwnd: HWND) -> *const TrayCtx {
    GetWindowLongPtrW(hwnd, GWLP_USERDATA) as *const TrayCtx
}

unsafe extern "system" fn wndproc(hwnd: HWND, msg: u32, wparam: WPARAM, lparam: LPARAM) -> LRESULT {
    if msg == taskbar_created_msg() {
        add_icon(hwnd);
        return LRESULT(0);
    }
    match msg {
        m if m == WM_APP + 1 => {
            let event = lparam.0 as u32;
            if event == WM_LBUTTONDBLCLK {
                send_cmd(hwnd, CMD_SHOW);
            } else if event == WM_RBUTTONUP {
                show_menu(hwnd);
            }
        }
        WM_COMMAND => {
            let id = (wparam.0 & 0xffff) as usize;
            if id > 0 {
                send_cmd(hwnd, id);
            }
        }
        _ => {}
    }
    DefWindowProcW(hwnd, msg, wparam, lparam)
}

unsafe fn send_cmd(hwnd: HWND, cmd: usize) {
    let ptr = ctx_ptr(hwnd);
    if ptr.is_null() {
        return;
    }
    let ev = match cmd {
        CMD_SHOW => UserEvent::TrayShowMain,
        CMD_TOGGLE => UserEvent::TrayToggleEffects,
        CMD_QUIT => UserEvent::TrayQuit,
        _ => return,
    };
    let _ = (*ptr).proxy.send_event(ev);
}

/// 注册（或重新注册）托盘图标，返回是否成功
unsafe fn add_icon(hwnd: HWND) -> bool {
    let ptr = ctx_ptr(hwnd);
    if ptr.is_null() {
        return false;
    }
    let ctx = &*ptr;
    let path = wstr(&ctx.icon_path.to_string_lossy());
    let cx = GetSystemMetrics(SM_CXSMICON).max(16);
    let cy = GetSystemMetrics(SM_CYSMICON).max(16);
    let icon = match LoadImageW(None, PCWSTR(path.as_ptr()), IMAGE_ICON, cx, cy, LR_LOADFROMFILE) {
        Ok(h) => HICON(h.0),
        Err(_) => return false,
    };

    let mut nid = NOTIFYICONDATAW::default();
    nid.cbSize = std::mem::size_of::<NOTIFYICONDATAW>() as u32;
    nid.hWnd = hwnd;
    nid.uID = TRAY_ID;
    nid.uFlags = NIF_ICON | NIF_MESSAGE | NIF_TIP;
    nid.uCallbackMessage = WM_APP + 1;
    nid.hIcon = icon;
    let tip: Vec<u16> = "CJX desktop · 桌面美化".encode_utf16().collect();
    for (i, c) in tip.iter().take(127).enumerate() {
        nid.szTip[i] = *c;
    }
    let ok = Shell_NotifyIconW(NIM_ADD, &nid).as_bool();

    let old = ctx.icon.replace(icon.0 as isize);
    if old != 0 {
        let _ = DestroyIcon(HICON(old as *mut std::ffi::c_void));
    }
    if !ok {
        log("托盘图标创建失败");
    }
    ok
}

unsafe fn show_menu(hwnd: HWND) {
    let Ok(menu) = CreatePopupMenu() else { return };
    let _ = AppendMenuW(menu, MF_STRING, CMD_SHOW, w!("打开 CJX desktop"));
    let _ = AppendMenuW(menu, MF_STRING, CMD_TOGGLE, w!("显示 / 隐藏桌面特效"));
    let _ = AppendMenuW(menu, MF_SEPARATOR, 0, PCWSTR::null());
    let _ = AppendMenuW(menu, MF_STRING, CMD_QUIT, w!("退出"));
    let mut pt = windows::Win32::Foundation::POINT::default();
    let _ = GetCursorPos(&mut pt);
    let _ = SetForegroundWindow(hwnd);
    // TPM_RETURNCMD：菜单项不会走 WM_COMMAND，必须用返回值分发，否则点击无任何反应
    let picked = TrackPopupMenu(menu, TPM_RETURNCMD | TPM_RIGHTBUTTON, pt.x, pt.y, 0, hwnd, None);
    let _ = PostMessageW(hwnd, WM_NULL, WPARAM(0), LPARAM(0));
    let _ = DestroyMenu(menu);
    if picked.0 > 0 {
        send_cmd(hwnd, picked.0 as usize);
    }
}

impl Tray {
    pub fn create(proxy: EventLoopProxy<UserEvent>, icon_path: &Path) -> Option<Tray> {
        unsafe {
            let hinstance = GetModuleHandleW(None).ok()?;
            let class_name = w!("CJXTrayHostWnd");
            let wc = WNDCLASSW {
                lpfnWndProc: Some(wndproc),
                hInstance: hinstance.into(),
                lpszClassName: class_name,
                ..Default::default()
            };
            RegisterClassW(&wc);
            let hwnd = CreateWindowExW(
                windows::Win32::UI::WindowsAndMessaging::WINDOW_EX_STYLE(0),
                class_name,
                w!("CJX tray"),
                windows::Win32::UI::WindowsAndMessaging::WINDOW_STYLE(0),
                0,
                0,
                0,
                0,
                None,
                None,
                hinstance,
                None,
            )
            .ok()?;

            let ctx = Box::new(TrayCtx {
                proxy: Arc::new(proxy),
                icon_path: icon_path.to_path_buf(),
                icon: Cell::new(0),
            });
            let ctx_ptr = Box::into_raw(ctx);
            SetWindowLongPtrW(hwnd, GWLP_USERDATA, ctx_ptr as isize);
            add_icon(hwnd);
            Some(Tray { hwnd, ctx: ctx_ptr })
        }
    }
}

impl Drop for Tray {
    fn drop(&mut self) {
        unsafe {
            let mut nid = NOTIFYICONDATAW::default();
            nid.cbSize = std::mem::size_of::<NOTIFYICONDATAW>() as u32;
            nid.hWnd = self.hwnd;
            nid.uID = TRAY_ID;
            let _ = Shell_NotifyIconW(NIM_DELETE, &nid);
            SetWindowLongPtrW(self.hwnd, GWLP_USERDATA, 0);
            if !self.ctx.is_null() {
                let ctx = Box::from_raw(self.ctx as *mut TrayCtx);
                let h = ctx.icon.replace(0);
                if h != 0 {
                    let _ = DestroyIcon(HICON(h as *mut std::ffi::c_void));
                }
            }
            let _ = DestroyWindow(self.hwnd);
        }
    }
}
