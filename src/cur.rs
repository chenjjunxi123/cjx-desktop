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
    let data = build_cur_bytes(&img, hotspot);
    if let Some(parent) = out.parent() {
        let _ = std::fs::create_dir_all(parent);
    }
    let mut f = std::fs::File::create(out).map_err(|e| format!("创建光标文件失败: {}", e))?;
    f.write_all(&data).map_err(|e| format!("写入光标文件失败: {}", e))?;
    Ok(())
}

fn build_cur_bytes(img: &image::RgbaImage, hotspot: (u32, u32)) -> Vec<u8> {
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
    data
}

/// 将多帧 PNG 合成为 Windows .ani 动画光标（RIFF ACON）
pub fn write_ani(frames_png: &[Vec<u8>], hotspot: (u32, u32), rate: u32, out: &Path) -> Result<(), String> {
    if frames_png.is_empty() {
        return Err("没有可用的视频帧".into());
    }
    let mut frames: Vec<Vec<u8>> = Vec::new();
    let mut size = (0u32, 0u32);
    for (i, png) in frames_png.iter().enumerate() {
        let mut img = image::load_from_memory(png).map_err(|e| format!("解析第 {} 帧失败: {}", i + 1, e))?.to_rgba8();
        if i == 0 {
            let (mut w, mut h) = img.dimensions();
            if w > 128 || h > 128 {
                let scale = (128.0 / w.max(h) as f32).min(1.0);
                w = ((w as f32 * scale).round() as u32).max(1);
                h = ((h as f32 * scale).round() as u32).max(1);
                img = image::imageops::resize(&img, w, h, image::imageops::FilterType::Lanczos3);
            }
            size = (w, h);
        } else if img.dimensions() != size {
            img = image::imageops::resize(&img, size.0, size.1, image::imageops::FilterType::Lanczos3);
        }
        let hs = (hotspot.0.min(size.0.saturating_sub(1)), hotspot.1.min(size.1.saturating_sub(1)));
        frames.push(build_cur_bytes(&img, hs));
    }

    let mut body: Vec<u8> = Vec::new();
    // anih
    body.extend_from_slice(b"anih");
    body.extend_from_slice(&36u32.to_le_bytes());
    body.extend_from_slice(&36u32.to_le_bytes());
    body.extend_from_slice(&(frames.len() as u32).to_le_bytes());
    body.extend_from_slice(&(frames.len() as u32).to_le_bytes());
    body.extend_from_slice(&size.0.to_le_bytes());
    body.extend_from_slice(&size.1.to_le_bytes());
    body.extend_from_slice(&32u32.to_le_bytes());
    body.extend_from_slice(&1u32.to_le_bytes());
    body.extend_from_slice(&rate.max(1).to_le_bytes());
    body.extend_from_slice(&1u32.to_le_bytes()); // AF_ICON
    // rate
    let rate_chunk_len = (frames.len() * 4) as u32;
    body.extend_from_slice(b"rate");
    body.extend_from_slice(&rate_chunk_len.to_le_bytes());
    for _ in 0..frames.len() {
        body.extend_from_slice(&rate.max(1).to_le_bytes());
    }
    // LIST fram
    let mut fram: Vec<u8> = Vec::new();
    fram.extend_from_slice(b"fram");
    for f in &frames {
        fram.extend_from_slice(b"icon");
        fram.extend_from_slice(&(f.len() as u32).to_le_bytes());
        fram.extend_from_slice(f);
        if f.len() % 2 == 1 {
            fram.push(0);
        }
    }
    body.extend_from_slice(b"LIST");
    body.extend_from_slice(&(fram.len() as u32).to_le_bytes());
    body.extend_from_slice(&fram);

    let mut data: Vec<u8> = Vec::with_capacity(12 + body.len());
    data.extend_from_slice(b"RIFF");
    data.extend_from_slice(&((4 + body.len()) as u32).to_le_bytes());
    data.extend_from_slice(b"ACON");
    data.extend_from_slice(&body);

    if let Some(parent) = out.parent() {
        let _ = std::fs::create_dir_all(parent);
    }
    std::fs::write(out, &data).map_err(|e| format!("写入动画光标失败: {}", e))
}

fn crc32(data: &[u8]) -> u32 {
    let mut crc: u32 = 0xFFFF_FFFF;
    for &b in data {
        crc ^= b as u32;
        for _ in 0..8 {
            if crc & 1 != 0 {
                crc = (crc >> 1) ^ 0xEDB8_8320;
            } else {
                crc >>= 1;
            }
        }
    }
    !crc
}

/// 生成未压缩 ZIP 包（用于光标包导出）
pub fn write_zip(entries: &[(String, Vec<u8>)], out: &Path) -> Result<(), String> {
    let mut file: Vec<u8> = Vec::new();
    let mut central: Vec<u8> = Vec::new();
    let (dos_time, dos_date): (u16, u16) = (0, 0x21); // 1980-01-01 00:00
    for (name, data) in entries {
        let name_bytes = name.as_bytes();
        let crc = crc32(data);
        let offset = file.len() as u32;
        file.extend_from_slice(&0x0403_4B50u32.to_le_bytes());
        file.extend_from_slice(&20u16.to_le_bytes());
        file.extend_from_slice(&0x0800u16.to_le_bytes()); // UTF-8
        file.extend_from_slice(&0u16.to_le_bytes()); // store
        file.extend_from_slice(&dos_time.to_le_bytes());
        file.extend_from_slice(&dos_date.to_le_bytes());
        file.extend_from_slice(&crc.to_le_bytes());
        file.extend_from_slice(&(data.len() as u32).to_le_bytes());
        file.extend_from_slice(&(data.len() as u32).to_le_bytes());
        file.extend_from_slice(&(name_bytes.len() as u16).to_le_bytes());
        file.extend_from_slice(&0u16.to_le_bytes());
        file.extend_from_slice(name_bytes);
        file.extend_from_slice(data);

        central.extend_from_slice(&0x0201_4B50u32.to_le_bytes());
        central.extend_from_slice(&20u16.to_le_bytes());
        central.extend_from_slice(&20u16.to_le_bytes());
        central.extend_from_slice(&0x0800u16.to_le_bytes());
        central.extend_from_slice(&0u16.to_le_bytes());
        central.extend_from_slice(&dos_time.to_le_bytes());
        central.extend_from_slice(&dos_date.to_le_bytes());
        central.extend_from_slice(&crc.to_le_bytes());
        central.extend_from_slice(&(data.len() as u32).to_le_bytes());
        central.extend_from_slice(&(data.len() as u32).to_le_bytes());
        central.extend_from_slice(&(name_bytes.len() as u16).to_le_bytes());
        central.extend_from_slice(&0u16.to_le_bytes());
        central.extend_from_slice(&0u16.to_le_bytes());
        central.extend_from_slice(&0u16.to_le_bytes());
        central.extend_from_slice(&0u16.to_le_bytes());
        central.extend_from_slice(&0u32.to_le_bytes());
        central.extend_from_slice(&offset.to_le_bytes());
        central.extend_from_slice(name_bytes);
    }
    let central_offset = file.len() as u32;
    let central_size = central.len() as u32;
    file.extend_from_slice(&central);
    file.extend_from_slice(&0x0605_4B50u32.to_le_bytes());
    file.extend_from_slice(&0u16.to_le_bytes());
    file.extend_from_slice(&0u16.to_le_bytes());
    file.extend_from_slice(&(entries.len() as u16).to_le_bytes());
    file.extend_from_slice(&(entries.len() as u16).to_le_bytes());
    file.extend_from_slice(&central_size.to_le_bytes());
    file.extend_from_slice(&central_offset.to_le_bytes());
    file.extend_from_slice(&0u16.to_le_bytes());
    if let Some(parent) = out.parent() {
        let _ = std::fs::create_dir_all(parent);
    }
    std::fs::write(out, &file).map_err(|e| format!("写入光标包失败: {}", e))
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
    fn writes_valid_ani_and_zip() {
        let png = sample_png();
        let dir = std::env::temp_dir().join("cjx-ani-test");
        let _ = std::fs::remove_dir_all(&dir);
        let out = dir.join("test.ani");
        write_ani(&[png.clone(), png.clone(), png], (8, 4), 5, &out).unwrap();
        let bytes = std::fs::read(&out).unwrap();
        assert_eq!(&bytes[0..4], b"RIFF");
        assert_eq!(&bytes[8..12], b"ACON");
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
            assert!(handle.is_ok(), "Windows 无法识别生成的 .ani 文件");
            let _ = windows::Win32::UI::WindowsAndMessaging::DestroyCursor(
                windows::Win32::UI::WindowsAndMessaging::HCURSOR(handle.unwrap().0),
            );
        }
        let zip = dir.join("pack.cjxpack");
        write_zip(
            &[("manifest.json".into(), b"{}".to_vec()), ("cursors/a.cur".into(), vec![1, 2, 3, 4])],
            &zip,
        )
        .unwrap();
        let z = std::fs::read(&zip).unwrap();
        assert_eq!(&z[0..4], [0x50, 0x4b, 0x03, 0x04]);
        assert_eq!(&z[z.len() - 22..z.len() - 18], [0x50, 0x4b, 0x05, 0x06]);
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
