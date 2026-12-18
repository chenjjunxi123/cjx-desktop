use std::ffi::c_void;
use std::sync::Mutex;
use std::time::Instant;

use windows::Win32::Foundation::{COLORREF, HWND, POINT, SIZE};
use windows::Win32::Graphics::Gdi::{
    CreateCompatibleDC, CreateDIBSection, DeleteDC, DeleteObject, SelectObject, AC_SRC_ALPHA,
    AC_SRC_OVER, BITMAPINFO, BITMAPINFOHEADER, BI_RGB, BLENDFUNCTION, DIB_RGB_COLORS, HBITMAP, HDC,
    HGDIOBJ,
};
use windows::Win32::UI::WindowsAndMessaging::{
    CreateWindowExW, GetCursorPos, ShowWindow, UpdateLayeredWindow, SW_HIDE, SW_SHOWNOACTIVATE,
    ULW_ALPHA, WS_EX_LAYERED, WS_EX_NOACTIVATE, WS_EX_TOOLWINDOW, WS_EX_TOPMOST, WS_EX_TRANSPARENT,
    WS_POPUP, WINDOW_STYLE,
};

#[link(name = "user32")]
extern "system" {
    fn GetAsyncKeyState(vkey: i32) -> i16;
}

#[derive(Clone, Copy)]
struct ClickCfg {
    enabled: bool,
    style: u8,
    color: (u8, u8, u8),
}

static CFG: Mutex<ClickCfg> = Mutex::new(ClickCfg { enabled: false, style: 0, color: (112, 165, 255) });

struct Ripple {
    x: i32,
    y: i32,
    born: Instant,
    style: u8,
    color: (u8, u8, u8),
}

fn parse_color(hex: &str) -> (u8, u8, u8) {
    let s = hex.trim().trim_start_matches('#');
    if s.len() >= 6 {
        let r = u8::from_str_radix(&s[0..2], 16).unwrap_or(112);
        let g = u8::from_str_radix(&s[2..4], 16).unwrap_or(165);
        let b = u8::from_str_radix(&s[4..6], 16).unwrap_or(255);
        (r, g, b)
    } else {
        (112, 165, 255)
    }
}

pub fn configure(enabled: bool, style: &str, color: &str) {
    if let Ok(mut c) = CFG.lock() {
        c.enabled = enabled;
        c.style = match style {
            "glow" => 1,
            "ring" => 2,
            _ => 0,
        };
        c.color = parse_color(color);
    }
}

struct Surface {
    hwnd: HWND,
    memdc: HDC,
    bmp: HBITMAP,
    bits: *mut u32,
    w: i32,
    h: i32,
    shown: bool,
}

unsafe fn create_surface(w: i32, h: i32) -> Option<Surface> {
    let hwnd = CreateWindowExW(
        WS_EX_LAYERED | WS_EX_TRANSPARENT | WS_EX_TOPMOST | WS_EX_TOOLWINDOW | WS_EX_NOACTIVATE,
        windows::core::w!("STATIC"),
        windows::core::w!("CJX click feedback"),
        WINDOW_STYLE(WS_POPUP.0),
        0,
        0,
        w,
        h,
        None,
        None,
        None,
        None,
    )
    .ok()?;
    let screen_dc = windows::Win32::Graphics::Gdi::GetDC(None);
    let memdc = CreateCompatibleDC(screen_dc);
    let _ = windows::Win32::Graphics::Gdi::ReleaseDC(None, screen_dc);
    let mut bi = BITMAPINFO::default();
    bi.bmiHeader = BITMAPINFOHEADER {
        biSize: std::mem::size_of::<BITMAPINFOHEADER>() as u32,
        biWidth: w,
        biHeight: -h,
        biPlanes: 1,
        biBitCount: 32,
        biCompression: BI_RGB.0,
        ..Default::default()
    };
    let mut bits: *mut c_void = std::ptr::null_mut();
    let bmp = CreateDIBSection(memdc, &bi, DIB_RGB_COLORS, &mut bits, None, 0).ok()?;
    SelectObject(memdc, HGDIOBJ(bmp.0));
    Some(Surface { hwnd, memdc, bmp, bits: bits as *mut u32, w, h, shown: false })
}

impl Surface {
    unsafe fn present(&mut self) {
        if !self.shown {
            let _ = ShowWindow(self.hwnd, SW_SHOWNOACTIVATE);
            self.shown = true;
        }
        let blend = BLENDFUNCTION {
            BlendOp: AC_SRC_OVER as u8,
            BlendFlags: 0,
            SourceConstantAlpha: 255,
            AlphaFormat: AC_SRC_ALPHA as u8,
        };
        let _ = UpdateLayeredWindow(
            self.hwnd,
            HDC::default(),
            None,
            Some(&SIZE { cx: self.w, cy: self.h }),
            self.memdc,
            Some(&POINT { x: 0, y: 0 }),
            COLORREF(0),
            Some(&blend),
            ULW_ALPHA,
        );
    }

    unsafe fn hide(&mut self) {
        if self.shown {
            let _ = ShowWindow(self.hwnd, SW_HIDE);
            self.shown = false;
        }
    }
}

impl Drop for Surface {
    fn drop(&mut self) {
        unsafe {
            let _ = DeleteObject(HGDIOBJ(self.bmp.0));
            let _ = DeleteDC(self.memdc);
        }
    }
}

fn ease_out(t: f32) -> f32 {
    1.0 - (1.0 - t) * (1.0 - t) * (1.0 - t)
}

unsafe fn draw_ripple(buf: *mut u32, w: i32, h: i32, r: &Ripple, t: f32) {
    let (cr, cg, cb) = r.color;
    let (max_r, rings, sigma_base, style_alpha) = match r.style {
        1 => (52.0f32, 1, 8.0f32, 0.85f32),
        2 => (62.0f32, 1, 2.4f32, 0.95f32),
        _ => (48.0f32, 2, 2.2f32, 0.95f32),
    };
    let radius = max_r * ease_out(t);
    let fade = (1.0 - t) * (1.0 - t);
    let sigma = sigma_base + 3.0 * t;
    let reach = (radius + sigma * 3.0 + 8.0) as i32;
    let x0 = (r.x - reach).max(0);
    let x1 = (r.x + reach).min(w - 1);
    let y0 = (r.y - reach).max(0);
    let y1 = (r.y + reach).min(h - 1);
    let inv2s2 = 1.0 / (2.0 * sigma * sigma);
    for y in y0..=y1 {
        let dy = (y - r.y) as f32;
        let row = y * w;
        for x in x0..=x1 {
            let dx = (x - r.x) as f32;
            let dist = (dx * dx + dy * dy).sqrt();
            let mut a = 0.0f32;
            if r.style == 1 {
                let g = (-(dist * dist) * inv2s2 * 0.35).exp();
                a += g * 0.55;
            }
            for k in 0..rings {
                let ring_r = if rings == 2 && k == 1 { radius * 0.6 } else { radius };
                let d = dist - ring_r;
                let ring = (-(d * d) * inv2s2).exp();
                a += ring * if k == 1 { 0.55 } else { 1.0 };
            }
            // 点击中心的柔光点
            let dot = (-(dist * dist) / 90.0).exp() * 0.6;
            a = ((a * style_alpha + dot) * fade).clamp(0.0, 1.0);
            if a <= 0.004 {
                continue;
            }
            let ai = (a * 255.0) as u32;
            let pr = (cr as u32 * ai) / 255;
            let pg = (cg as u32 * ai) / 255;
            let pb = (cb as u32 * ai) / 255;
            let p = buf.offset((row + x) as isize);
            let old = *p;
            let oa = old >> 24;
            let na = ai + oa - (ai * oa) / 255;
            let nr = (pr + ((old & 0xFF) * (255 - ai)) / 255).min(255);
            let ng = (pg + (((old >> 8) & 0xFF) * (255 - ai)) / 255).min(255);
            let nb = (pb + (((old >> 16) & 0xFF) * (255 - ai)) / 255).min(255);
            *p = (na.min(255) << 24) | (nb << 16) | (ng << 8) | nr;
        }
    }
}

pub fn start() {
    std::thread::spawn(move || {
        let (sw, sh) = crate::sys::screen_size();
        let mut surface: Option<Surface> = None;
        let mut ripples: Vec<Ripple> = Vec::new();
        let mut prev_down = false;
        loop {
            let cfg = match CFG.lock() {
                Ok(c) => *c,
                Err(_) => continue,
            };
            if !cfg.enabled {
                if surface.as_ref().map(|s| s.shown).unwrap_or(false) {
                    if let Some(s) = surface.as_mut() {
                        unsafe { s.hide() };
                    }
                }
                ripples.clear();
                prev_down = false;
                // 关闭时低频休眠，避免空转唤醒占用 CPU
                std::thread::sleep(std::time::Duration::from_millis(300));
                continue;
            }
            std::thread::sleep(std::time::Duration::from_millis(16));
            unsafe {
                let state = GetAsyncKeyState(1); // VK_LBUTTON
                let down = (state & 0x8000u16 as i16) != 0;
                if down && !prev_down {
                    let mut pt = POINT::default();
                    if GetCursorPos(&mut pt).is_ok() {
                        ripples.push(Ripple {
                            x: pt.x,
                            y: pt.y,
                            born: Instant::now(),
                            style: cfg.style,
                            color: cfg.color,
                        });
                    }
                }
                prev_down = down;
            }
            ripples.retain(|r| r.born.elapsed().as_secs_f32() < 0.62);
            if ripples.is_empty() {
                if let Some(s) = surface.as_mut() {
                    unsafe { s.hide() };
                }
                continue;
            }
            if surface.is_none() {
                surface = unsafe { create_surface(sw, sh) };
            }
            let Some(s) = surface.as_mut() else { continue };
            unsafe {
                let len = (s.w * s.h) as usize;
                std::ptr::write_bytes(s.bits, 0, len);
                for r in &ripples {
                    let t = (r.born.elapsed().as_secs_f32() / 0.62).clamp(0.0, 1.0);
                    draw_ripple(s.bits, s.w, s.h, r, t);
                }
                s.present();
            }
        }
    });
}
