use std::io::{BufRead, BufReader, Read, Seek, SeekFrom, Write};
use std::net::{TcpListener, TcpStream};
use std::path::{Path, PathBuf};
use std::thread;

use crate::config::Paths;
use crate::util::{log, percent_decode};

pub const BUILTIN_WALLPAPERS: &[(&str, &[u8])] = &[
    ("builtin-aurora.jpg", include_bytes!("../assets/wallpapers/aurora.jpg")),
    ("builtin-rose.jpg", include_bytes!("../assets/wallpapers/rose.jpg")),
    ("builtin-ocean.jpg", include_bytes!("../assets/wallpapers/ocean.jpg")),
    ("builtin-dusk.jpg", include_bytes!("../assets/wallpapers/dusk.jpg")),
    ("builtin-neon.jpg", include_bytes!("../assets/wallpapers/neon.jpg")),
    ("builtin-dawn.jpg", include_bytes!("../assets/wallpapers/dawn.jpg")),
];

const MAIN_HTML: &str = include_str!("../assets/web/main.html");
const MAIN_CSS: &str = include_str!("../assets/web/main.css");
const MAIN_JS: &str = include_str!("../assets/web/main.js");
const LAYER_HTML: &str = include_str!("../assets/web/layer.html");
const LAYER_CSS: &str = include_str!("../assets/web/layer.css");
const LAYER_JS: &str = include_str!("../assets/web/layer.js");
const DOCK_HTML: &str = include_str!("../assets/web/dock.html");
const DOCK_CSS: &str = include_str!("../assets/web/dock.css");
const DOCK_JS: &str = include_str!("../assets/web/dock.js");
const APP_ICO: &[u8] = include_bytes!("../assets/app.ico");

pub fn start(paths: Paths) -> Result<u16, String> {
    let listener = TcpListener::bind(("127.0.0.1", 0)).map_err(|e| format!("无法启动本地服务: {}", e))?;
    let port = listener.local_addr().map_err(|e| e.to_string())?.port();
    thread::spawn(move || {
        for stream in listener.incoming() {
            match stream {
                Ok(stream) => {
                    let p = paths.clone();
                    thread::spawn(move || {
                        if let Err(e) = handle(stream, &p) {
                            log(format!("HTTP 处理失败: {}", e));
                        }
                    });
                }
                Err(_) => break,
            }
        }
    });
    Ok(port)
}

fn handle(mut stream: TcpStream, paths: &Paths) -> std::io::Result<()> {
    let peer = stream.try_clone()?;
    let mut reader = BufReader::new(peer);
    let mut request_line = String::new();
    reader.read_line(&mut request_line)?;
    let mut range: Option<(u64, Option<u64>)> = None;
    loop {
        let mut line = String::new();
        if reader.read_line(&mut line)? == 0 {
            break;
        }
        let t = line.trim();
        if t.is_empty() {
            break;
        }
        let lower = t.to_ascii_lowercase();
        if lower.starts_with("range:") {
            if let Some(v) = t.splitn(2, ':').nth(1) {
                let v = v.trim();
                if let Some(rest) = v.strip_prefix("bytes=") {
                    let mut parts = rest.splitn(2, '-');
                    let start = parts.next().and_then(|x| x.trim().parse::<u64>().ok());
                    let end = parts.next().and_then(|x| x.trim().parse::<u64>().ok());
                    if let Some(s) = start {
                        range = Some((s, end));
                    }
                }
            }
        }
    }

    let mut parts = request_line.split_whitespace();
    let _method = parts.next().unwrap_or("GET");
    let raw_path = parts.next().unwrap_or("/");
    let path_only = raw_path.split('?').next().unwrap_or("/");
    let decoded = percent_decode(path_only);
    let route = decoded.as_str();

    let text = |stream: &mut TcpStream, ct: &str, body: &str, status: &str| -> std::io::Result<()> {
        let bytes = body.as_bytes();
        write!(stream, "HTTP/1.1 {}\r\nContent-Type: {}\r\nContent-Length: {}\r\nCache-Control: no-store\r\nConnection: close\r\n\r\n", status, ct, bytes.len())?;
        stream.write_all(bytes)?;
        Ok(())
    };

    match route {
        "/" | "/main" => return text(&mut stream, "text/html; charset=utf-8", MAIN_HTML, "200 OK"),
        "/main.css" => return text(&mut stream, "text/css; charset=utf-8", MAIN_CSS, "200 OK"),
        "/main.js" => return text(&mut stream, "text/javascript; charset=utf-8", MAIN_JS, "200 OK"),
        "/layer" => return text(&mut stream, "text/html; charset=utf-8", LAYER_HTML, "200 OK"),
        "/layer.css" => return text(&mut stream, "text/css; charset=utf-8", LAYER_CSS, "200 OK"),
        "/layer.js" => return text(&mut stream, "text/javascript; charset=utf-8", LAYER_JS, "200 OK"),
        "/dock" => return text(&mut stream, "text/html; charset=utf-8", DOCK_HTML, "200 OK"),
        "/dock.css" => return text(&mut stream, "text/css; charset=utf-8", DOCK_CSS, "200 OK"),
        "/dock.js" => return text(&mut stream, "text/javascript; charset=utf-8", DOCK_JS, "200 OK"),
        "/favicon.ico" => {
            write!(stream, "HTTP/1.1 200 OK\r\nContent-Type: image/x-icon\r\nContent-Length: {}\r\nConnection: close\r\n\r\n", APP_ICO.len())?;
            stream.write_all(APP_ICO)?;
            return Ok(());
        }
        "/health" => return text(&mut stream, "text/plain", "ok", "200 OK"),
        _ => {}
    }

    if let Some(name) = route.strip_prefix("/builtin/") {
        if let Some((_, bytes)) = BUILTIN_WALLPAPERS.iter().find(|(n, _)| *n == name) {
            write!(stream, "HTTP/1.1 200 OK\r\nContent-Type: image/jpeg\r\nContent-Length: {}\r\nCache-Control: max-age=86400\r\nConnection: close\r\n\r\n", bytes.len())?;
            stream.write_all(bytes)?;
            return Ok(());
        }
    }

    if let Some(rest) = route.strip_prefix("/wallpaper/") {
        if let Some(path) = safe_join(&paths.wallpapers, rest) {
            return serve_file(&mut stream, &path, range);
        }
    }
    if let Some(rest) = route.strip_prefix("/music/") {
        if let Some(path) = safe_join(&paths.music, rest) {
            return serve_file(&mut stream, &path, range);
        }
    }
    if let Some(rest) = route.strip_prefix("/lyrics/") {
        if let Some(path) = safe_join(&paths.music, rest) {
            return serve_file(&mut stream, &path, range);
        }
    }
    if let Some(rest) = route.strip_prefix("/icons/") {
        if let Some(path) = safe_join(&paths.icons, rest) {
            return serve_file(&mut stream, &path, range);
        }
    }
    if let Some(rest) = route.strip_prefix("/cursors/src/") {
        if let Some(path) = safe_join(&paths.cursors.join("src"), rest) {
            return serve_file(&mut stream, &path, range);
        }
    }

    write!(stream, "HTTP/1.1 404 Not Found\r\nContent-Length: 9\r\nConnection: close\r\n\r\nNot Found")?;
    Ok(())
}

fn safe_join(base: &Path, name: &str) -> Option<PathBuf> {
    if name.is_empty() || name.contains('/') || name.contains('\\') || name.contains("..") {
        return None;
    }
    let p = base.join(name);
    if p.is_file() {
        Some(p)
    } else {
        None
    }
}

fn content_type(ext: &str) -> &'static str {
    match ext.to_ascii_lowercase().as_str() {
        "jpg" | "jpeg" => "image/jpeg",
        "png" => "image/png",
        "webp" => "image/webp",
        "bmp" => "image/bmp",
        "gif" => "image/gif",
        "mp4" => "video/mp4",
        "webm" => "video/webm",
        "mp3" => "audio/mpeg",
        "wav" => "audio/wav",
        "flac" => "audio/flac",
        "m4a" => "audio/mp4",
        "ogg" => "audio/ogg",
        "lrc" | "txt" => "text/plain; charset=utf-8",
        _ => "application/octet-stream",
    }
}

fn serve_file(stream: &mut TcpStream, path: &Path, range: Option<(u64, Option<u64>)>) -> std::io::Result<()> {
    let mut file = std::fs::File::open(path)?;
    let len = file.metadata()?.len();
    let ext = path.extension().map(|e| e.to_string_lossy().to_string()).unwrap_or_default();
    let ct = content_type(&ext);

    if let Some((start, end)) = range {
        if start < len {
            let end = end.unwrap_or(len - 1).min(len - 1);
            let count = end.saturating_sub(start) + 1;
            write!(
                stream,
                "HTTP/1.1 206 Partial Content\r\nContent-Type: {}\r\nContent-Length: {}\r\nContent-Range: bytes {}-{}/{}\r\nAccept-Ranges: bytes\r\nCache-Control: no-store\r\nConnection: close\r\n\r\n",
                ct, count, start, end, len
            )?;
            file.seek(SeekFrom::Start(start))?;
            copy_range(&mut file, stream, count)?;
            return Ok(());
        }
    }

    write!(
        stream,
        "HTTP/1.1 200 OK\r\nContent-Type: {}\r\nContent-Length: {}\r\nAccept-Ranges: bytes\r\nCache-Control: no-store\r\nConnection: close\r\n\r\n",
        ct, len
    )?;
    copy_range(&mut file, stream, len)?;
    Ok(())
}

fn copy_range(file: &mut std::fs::File, stream: &mut TcpStream, mut remaining: u64) -> std::io::Result<()> {
    let mut buf = vec![0u8; 64 * 1024];
    while remaining > 0 {
        let want = remaining.min(buf.len() as u64) as usize;
        let n = file.read(&mut buf[..want])?;
        if n == 0 {
            break;
        }
        stream.write_all(&buf[..n])?;
        remaining -= n as u64;
    }
    Ok(())
}
