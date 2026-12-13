use std::io::Write;
use std::path::Path;

/// 将 PNG 字节写入 Windows .cur 光标文件
pub fn write_cur(png: &[u8], hotspot: (u32, u32), out: &Path) -> Result<(), String> {
    let img = image::load_from_memory(png).map_err(|e| format!("解析图片失败: {}", e))?.to_rgba8();
    let (mut w, mut h) = img.dimensions();
    if w > 256 || h > 256 {
        let scale = (256.0 / w.max(h) as f32).min(1.0);
        w = ((w as f32 * scale).round() as u32).max(1);
        h = ((h as f32 * scale).round() as u32).max(1);
        let resized = image::imageops::resize(&img, w, h, image::imageops::FilterType::Lanczos3);
        return write_cur_from_rgba(resized, hotspot, out);
    }
    write_cur_from_rgba(img, hotspot, out)
}

fn write_cur_from_rgba(img: image::RgbaImage, hotspot: (u32, u32), out: &Path) -> Result<(), String> {
    let (w, h) = img.dimensions();
    let mask_row_bytes = ((w + 31) / 32) * 4;
    let xor_size = (w * h * 4) as usize;
    let and_size = (mask_row_bytes * h) as usize;
    let image_size = 40 + xor_size + and_size;

    let mut data: Vec<u8> = Vec::with_capacity(6 + 16 + image_size);
    // ICONDIR
    data.extend_from_slice(&0u16.to_le_bytes());
    data.extend_from_slice(&2u16.to_le_bytes()); // CUR
    data.extend_from_slice(&1u16.to_le_bytes());
    // ICONDIRENTRY
    data.push(if w >= 256 { 0 } else { w as u8 });
    data.push(if h >= 256 { 0 } else { h as u8 });
    data.push(0);
    data.push(0);
    data.extend_from_slice(&(hotspot.0.min(w.saturating_sub(1)) as u16).to_le_bytes());
    data.extend_from_slice(&(hotspot.1.min(h.saturating_sub(1)) as u16).to_le_bytes());
    data.extend_from_slice(&(image_size as u32).to_le_bytes());
    data.extend_from_slice(&22u32.to_le_bytes());
    // BITMAPINFOHEADER
    data.extend_from_slice(&40u32.to_le_bytes());
    data.extend_from_slice(&(w as i32).to_le_bytes());
    data.extend_from_slice(&((h * 2) as i32).to_le_bytes());
    data.extend_from_slice(&1u16.to_le_bytes());
    data.extend_from_slice(&32u16.to_le_bytes());
    data.extend_from_slice(&0u32.to_le_bytes());
    data.extend_from_slice(&(xor_size as u32).to_le_bytes());
    data.extend_from_slice(&0i32.to_le_bytes());
    data.extend_from_slice(&0i32.to_le_bytes());
    data.extend_from_slice(&0u32.to_le_bytes());
    data.extend_from_slice(&0u32.to_le_bytes());
    // BGRA 自下而上
    for y in (0..h).rev() {
        for x in 0..w {
            let p = img.get_pixel(x, y).0;
            data.extend_from_slice(&[p[2], p[1], p[0], p[3]]);
        }
    }
    // AND 掩码（全 0，配合 alpha 通道）
    data.extend(std::iter::repeat(0u8).take(and_size));

    if let Some(parent) = out.parent() {
        let _ = std::fs::create_dir_all(parent);
    }
    let mut f = std::fs::File::create(out).map_err(|e| format!("创建光标文件失败: {}", e))?;
    f.write_all(&data).map_err(|e| format!("写入光标文件失败: {}", e))?;
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    fn sample_png() -> Vec<u8> {
        let mut img = image::RgbaImage::new(64, 64);
        for (x, y, p) in img.enumerate_pixels_mut() {
            *p = image::Rgba([(x * 4) as u8, (y * 4) as u8, 200, if x < 32 { 255 } else { 128 }]);
        }
        let mut out = std::io::Cursor::new(Vec::new());
        image::DynamicImage::ImageRgba8(img)
            .write_to(&mut out, image::ImageFormat::Png)
            .unwrap();
        out.into_inner()
    }

    #[test]
    fn writes_valid_cur() {
        let dir = std::env::temp_dir().join("cjx-cur-test");
        let out = dir.join("Arrow.cur");
        write_cur(&sample_png(), (8, 4), &out).unwrap();
        let bytes = std::fs::read(&out).unwrap();
        assert_eq!(u16::from_le_bytes([bytes[0], bytes[1]]), 0);
        assert_eq!(u16::from_le_bytes([bytes[2], bytes[3]]), 2);
        assert_eq!(u16::from_le_bytes([bytes[10], bytes[11]]), 8);
        assert_eq!(u16::from_le_bytes([bytes[12], bytes[13]]), 4);
        unsafe {
            let path = crate::util::wstr(&out.to_string_lossy());
            let handle = windows::Win32::UI::WindowsAndMessaging::LoadImageW(
                None,
                windows::core::PCWSTR(path.as_ptr()),
                windows::Win32::UI::WindowsAndMessaging::IMAGE_CURSOR,
                0,
                0,
                windows::Win32::UI::WindowsAndMessaging::LR_LOADFROMFILE,
            );
            assert!(handle.is_ok(), "Windows 无法识别生成的 .cur 文件");
            let _ = windows::Win32::UI::WindowsAndMessaging::DestroyCursor(
                windows::Win32::UI::WindowsAndMessaging::HCURSOR(handle.unwrap().0),
            );
        }
    }
}
