use std::path::Path;
use std::sync::Arc;

use tao::event_loop::EventLoopProxy;
use windows::Win32::Foundation::{HANDLE, HWND, LPARAM, LRESULT, WPARAM};
use windows::Win32::System::LibraryLoader::GetModuleHandleW;
use windows::Win32::UI::Shell::{
    Shell_NotifyIconW, NIF_ICON, NIF_MESSAGE, NIF_TIP, NIM_ADD, NIM_DELETE, NOTIFYICONDATAW,
};
use windows::Win32::UI::WindowsAndMessaging::{
    AppendMenuW, CreatePopupMenu, CreateWindowExW, DefWindowProcW, DestroyMenu, DestroyWindow,
    GetCursorPos, GetWindowLongPtrW, LoadImageW, PostMessageW, RegisterClassW, SetForegroundWindow,
    SetWindowLongPtrW, TrackPopupMenu, GWLP_USERDATA, IMAGE_ICON, LR_LOADFROMFILE, MF_SEPARATOR,
    MF_STRING, TPM_RETURNCMD, TPM_RIGHTBUTTON, WM_APP, WM_COMMAND, WM_LBUTTONDBLCLK,
    WM_NULL, WM_RBUTTONUP, WNDCLASSW,
};
use windows::core::{w, HSTRING, PCWSTR};

use crate::util::{log, wstr};
use crate::UserEvent;

const TRAY_ID: u32 = 1;
const CMD_SHOW: usize = 1001;
const CMD_TOGGLE: usize = 1002;
const CMD_QUIT: usize = 1003;

pub struct Tray {
    hwnd: HWND,
    icon: windows::Win32::UI::WindowsAndMessaging::HICON,
}

struct TrayCtx {
    proxy: Arc<EventLoopProxy<UserEvent>>,
}

unsafe extern "system" fn wndproc(hwnd: HWND, msg: u32, wparam: WPARAM, lparam: LPARAM) -> LRESULT {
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

unsafe fn proxy_of(hwnd: HWND) -> Option<Arc<EventLoopProxy<UserEvent>>> {
    let ptr = GetWindowLongPtrW(hwnd, GWLP_USERDATA) as *const TrayCtx;
    if ptr.is_null() {
        None
    } else {
        Some((*ptr).proxy.clone())
    }
}

unsafe fn send_cmd(hwnd: HWND, cmd: usize) {
    if let Some(proxy) = proxy_of(hwnd) {
        let ev = match cmd {
            CMD_SHOW => UserEvent::TrayShowMain,
            CMD_TOGGLE => UserEvent::TrayToggleEffects,
            CMD_QUIT => UserEvent::TrayQuit,
            _ => return,
        };
        let _ = proxy.send_event(ev);
    }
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
    let _ = TrackPopupMenu(menu, TPM_RETURNCMD | TPM_RIGHTBUTTON, pt.x, pt.y, 0, hwnd, None);
    let _ = PostMessageW(hwnd, WM_NULL, WPARAM(0), LPARAM(0));
    let _ = DestroyMenu(menu);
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

            let ctx = Box::new(TrayCtx { proxy: Arc::new(proxy) });
            SetWindowLongPtrW(hwnd, GWLP_USERDATA, Box::into_raw(ctx) as isize);

            let icon_h = LoadImageW(None, PCWSTR(wstr(&icon_path.to_string_lossy()).as_ptr()), IMAGE_ICON, 32, 32, LR_LOADFROMFILE).ok()?;
            let icon = windows::Win32::UI::WindowsAndMessaging::HICON(icon_h.0);

            let mut nid = NOTIFYICONDATAW::default();
            nid.cbSize = std::mem::size_of::<NOTIFYICONDATAW>() as u32;
            nid.hWnd = hwnd;
            nid.uID = TRAY_ID;
            nid.uFlags = NIF_ICON | NIF_MESSAGE | NIF_TIP;
            nid.uCallbackMessage = WM_APP + 1;
            nid.hIcon = icon;
            let tip: Vec<u16> = HSTRING::from("CJX desktop · 桌面美化").as_wide().to_vec();
            for (i, c) in tip.iter().take(127).enumerate() {
                nid.szTip[i] = *c;
            }
            if !Shell_NotifyIconW(NIM_ADD, &nid).as_bool() {
                log("托盘图标创建失败");
            }
            Some(Tray { hwnd, icon })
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
            let _ = windows::Win32::UI::WindowsAndMessaging::DestroyIcon(self.icon);
            let _ = DestroyWindow(self.hwnd);
        }
    }
}
