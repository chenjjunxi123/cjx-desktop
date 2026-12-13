use std::sync::atomic::{AtomicIsize, Ordering};

use windows::Win32::Foundation::{BOOL, HWND, LPARAM};
use windows::Win32::UI::WindowsAndMessaging::{
    EnumWindows, FindWindowExW, FindWindowW, GetParent, SendMessageTimeoutW, SetParent,
    SetWindowPos, HWND_BOTTOM, SMTO_NORMAL, SWP_NOACTIVATE, SWP_SHOWWINDOW,
};
use windows::core::{w, PCWSTR};

use crate::util::log;

static FOUND_VIEW: AtomicIsize = AtomicIsize::new(0);

unsafe extern "system" fn find_view_cb(top: HWND, _l: LPARAM) -> BOOL {
    if let Ok(defview) = FindWindowExW(top, HWND::default(), w!("SHELLDLL_DefView"), PCWSTR::null()) {
        if defview != HWND::default() {
            FOUND_VIEW.store(defview.0 as isize, Ordering::SeqCst);
            return BOOL(0);
        }
    }
    BOOL(1)
}

fn find_desktop_view() -> HWND {
    unsafe {
        let progman = FindWindowW(w!("Progman"), PCWSTR::null()).unwrap_or(HWND::default());
        if progman != HWND::default() {
            if let Ok(defview) = FindWindowExW(progman, HWND::default(), w!("SHELLDLL_DefView"), PCWSTR::null()) {
                if defview != HWND::default() {
                    return defview;
                }
            }
        }
        FOUND_VIEW.store(0, Ordering::SeqCst);
        let _ = EnumWindows(Some(find_view_cb), LPARAM(0));
        let v = FOUND_VIEW.load(Ordering::SeqCst);
        if v != 0 {
            HWND(v as *mut std::ffi::c_void)
        } else {
            HWND::default()
        }
    }
}

/// 将窗口挂到桌面图标层的正下方：图标仍可点击，壁纸层覆盖系统壁纸。
pub fn attach_to_desktop(hwnd: HWND, width: i32, height: i32) -> bool {
    unsafe {
        let progman = FindWindowW(w!("Progman"), PCWSTR::null()).unwrap_or(HWND::default());
        if progman != HWND::default() {
            // 0x052C 尝试让资源管理器生成独立的壁纸 WorkerW
            let _ = SendMessageTimeoutW(
                progman,
                0x052C,
                windows::Win32::Foundation::WPARAM(0),
                LPARAM(0),
                SMTO_NORMAL,
                1200,
                None,
            );
        }

        let defview = find_desktop_view();
        let mut parent = progman;
        let mut insert_after = HWND::default();
        if defview != HWND::default() {
            if let Ok(p) = GetParent(defview) {
                if p != HWND::default() {
                    parent = p;
                }
            }
            insert_after = defview;
        }
        if parent == HWND::default() {
            log("未找到桌面窗口，动态壁纸层降级为隐藏窗口");
            return false;
        }
        if SetParent(hwnd, parent).is_err() {
            log("SetParent 到桌面失败");
            return false;
        }
        // 直接插入到 SHELLDLL_DefView 下方：位于图标之下、系统壁纸之上
        let after = if insert_after != HWND::default() { insert_after } else { HWND_BOTTOM };
        let ok = SetWindowPos(hwnd, after, 0, 0, width, height, SWP_NOACTIVATE | SWP_SHOWWINDOW).is_ok();
        if !ok {
            log("桌面层定位失败");
        }
        ok
    }
}

pub fn reattach(hwnd: HWND, width: i32, height: i32) {
    attach_to_desktop(hwnd, width, height);
}
