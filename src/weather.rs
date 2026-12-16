use serde::Serialize;
use serde_json::Value;
use std::path::PathBuf;

use crate::config::WeatherCfg;
use crate::util::log;

#[derive(Clone, Serialize, Debug)]
pub struct WeatherData {
    pub ok: bool,
    pub loading: bool,
    pub error: String,
    pub city: String,
    pub region: String,
    pub country: String,
    pub latitude: f64,
    pub longitude: f64,
    pub temperature: f64,
    pub apparent: f64,
    pub humidity: i64,
    pub precipitation: f64,
    pub cloud_cover: i64,
    pub wind_speed: f64,
    pub code: u32,
    pub is_day: bool,
    pub temp_max: f64,
    pub temp_min: f64,
    pub updated: u64,
    pub condition: String,
    pub effects: Vec<String>,
    pub frost_strength: f32,
    pub source: String,
}

impl Default for WeatherData {
    fn default() -> Self {
        Self {
            ok: false,
            loading: true,
            error: String::new(),
            city: String::new(),
            region: String::new(),
            country: String::new(),
            latitude: 0.0,
            longitude: 0.0,
            temperature: 0.0,
            apparent: 0.0,
            humidity: 0,
            precipitation: 0.0,
            cloud_cover: 0,
            wind_speed: 0.0,
            code: 0,
            is_day: true,
            temp_max: 0.0,
            temp_min: 0.0,
            updated: 0,
            condition: "等待天气数据".into(),
            effects: Vec::new(),
            frost_strength: 0.0,
            source: "Open-Meteo".into(),
        }
    }
}

#[derive(Clone, Serialize, Debug)]
pub struct Place {
    pub name: String,
    pub admin: String,
    pub country: String,
    pub latitude: f64,
    pub longitude: f64,
}

pub fn fetch(cfg: &WeatherCfg) -> WeatherData {
    match fetch_inner(cfg) {
        Ok(data) => data,
        Err(e) => {
            log(format!("天气更新失败: {}", e));
            WeatherData {
                loading: false,
                error: e,
                city: cfg.city.clone(),
                condition: "天气暂不可用".into(),
                ..WeatherData::default()
            }
        }
    }
}

fn fetch_inner(cfg: &WeatherCfg) -> Result<WeatherData, String> {
    let (lat, lon, auto_city, region, country) = if cfg.auto_location {
        locate()?
    } else {
        if cfg.city.trim().is_empty() || cfg.latitude == 0.0 && cfg.longitude == 0.0 {
            return Err("请搜索并选择一个城市".into());
        }
        (cfg.latitude, cfg.longitude, cfg.city.clone(), String::new(), String::new())
    };

    let url = format!(
        "https://api.open-meteo.com/v1/forecast?latitude={lat:.5}&longitude={lon:.5}&current=temperature_2m,relative_humidity_2m,apparent_temperature,is_day,precipitation,weather_code,cloud_cover,wind_speed_10m&daily=temperature_2m_max,temperature_2m_min&timezone=auto&forecast_days=1"
    );
    let root = curl_json(&url)?;
    let current = root.get("current").ok_or_else(|| "天气服务缺少当前天气".to_string())?;
    let code = current.get("weather_code").and_then(Value::as_u64).unwrap_or(0) as u32;
    let temperature = current.get("temperature_2m").and_then(Value::as_f64).unwrap_or(0.0);
    let is_day = current.get("is_day").and_then(Value::as_i64).unwrap_or(1) != 0;
    let (mut condition, mut effects) = describe(code, is_day, temperature);
    if temperature <= 0.0 && !effects.iter().any(|e| e == "frost") {
        effects.push("frost".into());
    }

    let air_url = format!(
        "https://air-quality-api.open-meteo.com/v1/air-quality?latitude={lat:.5}&longitude={lon:.5}&current=dust&timezone=auto"
    );
    if let Ok(air) = curl_json(&air_url) {
        let dust = air.pointer("/current/dust").and_then(Value::as_f64).unwrap_or(0.0);
        if dust >= 80.0 {
            condition.push_str(" · 沙尘");
            if !effects.iter().any(|e| e == "dust") {
                effects.push("dust".into());
            }
        }
    }

    let daily = root.get("daily");
    let temp_max = daily
        .and_then(|d| d.get("temperature_2m_max"))
        .and_then(Value::as_array)
        .and_then(|a| a.first())
        .and_then(Value::as_f64)
        .unwrap_or(temperature);
    let temp_min = daily
        .and_then(|d| d.get("temperature_2m_min"))
        .and_then(Value::as_array)
        .and_then(|a| a.first())
        .and_then(Value::as_f64)
        .unwrap_or(temperature);
    let updated = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map(|d| d.as_secs())
        .unwrap_or(0);

    Ok(WeatherData {
        ok: true,
        loading: false,
        error: String::new(),
        city: if auto_city.is_empty() { format!("{lat:.2}, {lon:.2}") } else { auto_city },
        region,
        country,
        latitude: lat,
        longitude: lon,
        temperature,
        apparent: current.get("apparent_temperature").and_then(Value::as_f64).unwrap_or(temperature),
        humidity: current.get("relative_humidity_2m").and_then(Value::as_i64).unwrap_or(0),
        precipitation: current.get("precipitation").and_then(Value::as_f64).unwrap_or(0.0),
        cloud_cover: current.get("cloud_cover").and_then(Value::as_i64).unwrap_or(0),
        wind_speed: current.get("wind_speed_10m").and_then(Value::as_f64).unwrap_or(0.0),
        code,
        is_day,
        temp_max,
        temp_min,
        updated,
        condition,
        effects,
        frost_strength: if temperature <= 0.0 { ((-temperature / 18.0) as f32).clamp(0.18, 1.0) } else { 0.0 },
        source: "Open-Meteo".into(),
    })
}

fn locate() -> Result<(f64, f64, String, String, String), String> {
    if let Ok(location) = curl_json("https://ipwho.is/") {
        if location.get("success").and_then(Value::as_bool).unwrap_or(false) {
            let lat = number(&location, "latitude")?;
            let lon = number(&location, "longitude")?;
            if (-90.0..=90.0).contains(&lat) && (-180.0..=180.0).contains(&lon) {
                return Ok((lat, lon, text(&location, "city"), text(&location, "region"), text(&location, "country")));
            }
        }
    }
    let location = curl_json("https://ipapi.co/json/")?;
    let lat = number(&location, "latitude")?;
    let lon = number(&location, "longitude")?;
    if !(-90.0..=90.0).contains(&lat) || !(-180.0..=180.0).contains(&lon) {
        return Err("定位服务返回了无效坐标".into());
    }
    Ok((lat, lon, text(&location, "city"), text(&location, "region"), text(&location, "country_name")))
}

pub fn search_places(query: &str) -> Result<Vec<Place>, String> {
    let query = query.trim();
    if query.is_empty() {
        return Ok(Vec::new());
    }
    if query.chars().count() > 80 {
        return Err("城市名称过长".into());
    }
    let url = format!(
        "https://geocoding-api.open-meteo.com/v1/search?name={}&count=8&language=zh&format=json",
        percent_encode(query)
    );
    let root = curl_json(&url)?;
    let mut out = Vec::new();
    if let Some(items) = root.get("results").and_then(Value::as_array) {
        for item in items {
            let (Ok(latitude), Ok(longitude)) = (number(item, "latitude"), number(item, "longitude")) else {
                continue;
            };
            out.push(Place {
                name: text(item, "name"),
                admin: text(item, "admin1"),
                country: text(item, "country"),
                latitude,
                longitude,
            });
        }
    }
    Ok(out)
}

fn describe(code: u32, is_day: bool, temperature: f64) -> (String, Vec<String>) {
    let mut effects = Vec::new();
    let name = match code {
        0 => {
            if !is_day { effects.push("star".into()); }
            if is_day { "晴" } else { "晴夜" }
        }
        1 => {
            if !is_day { effects.push("star".into()); }
            "大部晴朗"
        }
        2 | 3 => {
            effects.push("cloud".into());
            if code == 2 { "局部多云" } else { "阴" }
        }
        45 | 48 => {
            effects.push("fog".into());
            if code == 48 || temperature <= 0.0 { effects.push("frost".into()); }
            if code == 48 { "冻雾" } else { "雾" }
        }
        51 | 53 | 55 | 56 | 57 | 61 | 63 | 65 | 66 | 67 | 80 | 81 | 82 => {
            effects.push("rain".into());
            if matches!(code, 56 | 57 | 66 | 67) || temperature <= 0.0 { effects.push("frost".into()); }
            if matches!(code, 65 | 82) { "大雨" } else if matches!(code, 56 | 57 | 66 | 67) { "冻雨" } else { "雨" }
        }
        71 | 73 | 75 | 77 | 85 | 86 => {
            effects.push("snow".into());
            if temperature <= 0.0 { effects.push("frost".into()); }
            if matches!(code, 75 | 86) { "大雪" } else { "雪" }
        }
        95 | 96 | 99 => {
            effects.push("rain".into());
            effects.push("thunder".into());
            if matches!(code, 96 | 99) { effects.push("hail".into()); }
            if code == 95 { "雷暴" } else { "雷暴伴冰雹" }
        }
        _ => "未知天气",
    };
    (name.into(), effects)
}

fn curl_json(url: &str) -> Result<Value, String> {
    let root = std::env::var("SystemRoot").unwrap_or_else(|_| "C:\\Windows".into());
    let system_curl = PathBuf::from(root).join("System32").join("curl.exe");
    let exe = if system_curl.is_file() { system_curl } else { PathBuf::from("curl.exe") };
    let output = std::process::Command::new(exe)
        .args(["-L", "--fail", "--silent", "--show-error", "--connect-timeout", "8", "--max-time", "22", url])
        .creation_flags(0x08000000)
        .output()
        .map_err(|e| format!("无法启动系统网络组件: {e}"))?;
    if !output.status.success() {
        let message = String::from_utf8_lossy(&output.stderr).trim().to_string();
        return Err(if message.is_empty() { "网络请求失败，请检查网络连接".into() } else { message });
    }
    serde_json::from_slice(&output.stdout).map_err(|e| format!("天气数据解析失败: {e}"))
}

fn number(value: &Value, key: &str) -> Result<f64, String> {
    value.get(key).and_then(Value::as_f64).ok_or_else(|| format!("服务数据缺少 {key}"))
}

fn text(value: &Value, key: &str) -> String {
    value.get(key).and_then(Value::as_str).unwrap_or("").to_string()
}

fn percent_encode(input: &str) -> String {
    let mut out = String::new();
    for b in input.as_bytes() {
        if b.is_ascii_alphanumeric() || matches!(*b, b'-' | b'_' | b'.' | b'~') {
            out.push(*b as char);
        } else {
            out.push_str(&format!("%{b:02X}"));
        }
    }
    out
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
