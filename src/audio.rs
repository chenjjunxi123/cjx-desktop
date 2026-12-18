use std::sync::atomic::{AtomicBool, Ordering};
use std::time::Duration;

use rustfft::num_complex::Complex;
use rustfft::FftPlanner;
use tao::event_loop::EventLoopProxy;
use windows::core::Interface;
use windows::Win32::Media::Audio::{
    eConsole, eRender, IAudioCaptureClient, IAudioClient, IMMDeviceEnumerator, MMDeviceEnumerator,
    AUDCLNT_SHAREMODE_SHARED, AUDCLNT_STREAMFLAGS_LOOPBACK,
};
use windows::Win32::System::Com::{
    CoCreateInstance, CoInitializeEx, CoTaskMemFree, CLSCTX_ALL, COINIT_MULTITHREADED,
};

use crate::util::log;
use crate::UserEvent;

const BANDS: usize = 32;
const FFT_SIZE: usize = 2048;
static NEED_AUDIO: AtomicBool = AtomicBool::new(false);

/// 仅在音频可视化 / 音频响应图层 / JS 特效启用时才采集音频，空闲时不占用 CPU
pub fn set_enabled(enabled: bool) {
    NEED_AUDIO.store(enabled, Ordering::Relaxed);
}

pub fn start(proxy: EventLoopProxy<UserEvent>) {
    std::thread::spawn(move || loop {
        if !NEED_AUDIO.load(Ordering::Relaxed) {
            std::thread::sleep(Duration::from_millis(400));
            continue;
        }
        match capture(&proxy) {
            Ok(()) => {
                std::thread::sleep(Duration::from_millis(600));
            }
            Err(e) => {
                log(format!("音频可视化不可用: {}", e));
                std::thread::sleep(Duration::from_secs(8));
            }
        }
    });
}

fn capture(proxy: &EventLoopProxy<UserEvent>) -> Result<(), String> {
    unsafe {
        let _ = CoInitializeEx(None, COINIT_MULTITHREADED);
        let enumerator: IMMDeviceEnumerator =
            CoCreateInstance(&MMDeviceEnumerator, None, CLSCTX_ALL).map_err(|e| format!("创建设备枚举器失败: {}", e))?;
        let device = enumerator
            .GetDefaultAudioEndpoint(eRender, eConsole)
            .map_err(|e| format!("获取默认播放设备失败: {}", e))?;
        let client: IAudioClient = device.Activate(CLSCTX_ALL, None).map_err(|e| format!("激活音频客户端失败: {}", e))?;
        let fmt = client.GetMixFormat().map_err(|e| format!("获取音频格式失败: {}", e))?;
        let bits = (*fmt).wBitsPerSample;
        let channels = (*fmt).nChannels.max(1) as usize;
        let rate = (*fmt).nSamplesPerSec as f32;
        let init = client.Initialize(AUDCLNT_SHAREMODE_SHARED, AUDCLNT_STREAMFLAGS_LOOPBACK, 0, 0, fmt, None);
        let _ = CoTaskMemFree(Some(fmt as *const std::ffi::c_void));
        init.map_err(|e| format!("初始化回环采集失败: {}", e))?;
        let capture: IAudioCaptureClient = client.GetService().map_err(|e| format!("获取采集接口失败: {}", e))?;
        client.Start().map_err(|e| format!("启动采集失败: {}", e))?;

        let mut planner = FftPlanner::<f32>::new();
        let fft = planner.plan_fft_forward(FFT_SIZE);
        let mut spectrum = vec![Complex::new(0.0f32, 0.0f32); FFT_SIZE];
        let mut acc: Vec<f32> = Vec::with_capacity(FFT_SIZE * 2);
        let mut smooth = vec![0.0f32; BANDS];
        let window: Vec<f32> = (0..FFT_SIZE)
            .map(|i| 0.5 - 0.5 * ((2.0 * std::f32::consts::PI * i as f32) / FFT_SIZE as f32).cos())
            .collect();

        loop {
            if !NEED_AUDIO.load(Ordering::Relaxed) {
                let _ = client.Stop();
                return Ok(());
            }
            let mut packet = capture.GetNextPacketSize().map_err(|e| e.to_string())?;
            while packet > 0 {
                let mut data: *mut u8 = std::ptr::null_mut();
                let mut frames: u32 = 0;
                let mut flags: u32 = 0;
                capture
                    .GetBuffer(&mut data, &mut frames, &mut flags, None, None)
                    .map_err(|e| e.to_string())?;
                if frames > 0 && !data.is_null() && (flags & 0x2) == 0 {
                    if bits == 32 {
                        let p = data as *const f32;
                        for i in 0..frames as usize {
                            let mut sum = 0.0f32;
                            for c in 0..channels {
                                sum += *p.add(i * channels + c);
                            }
                            acc.push(sum / channels as f32);
                        }
                    } else if bits == 16 {
                        let p = data as *const i16;
                        for i in 0..frames as usize {
                            let mut sum = 0.0f32;
                            for c in 0..channels {
                                sum += *p.add(i * channels + c) as f32 / 32768.0;
                            }
                            acc.push(sum / channels as f32);
                        }
                    }
                }
                let _ = capture.ReleaseBuffer(frames);
                packet = capture.GetNextPacketSize().map_err(|e| e.to_string())?;
                if acc.len() < FFT_SIZE * 4 {
                    continue;
                } else {
                    break;
                }
            }

            if acc.len() >= FFT_SIZE {
                let start = acc.len() - FFT_SIZE;
                for i in 0..FFT_SIZE {
                    spectrum[i] = Complex::new(acc[start + i] * window[i], 0.0);
                }
                fft.process(&mut spectrum);
                let mut bands = [0.0f32; BANDS];
                for b in 0..BANDS {
                    let f0 = 40.0 * (16000.0f32 / 40.0).powf(b as f32 / BANDS as f32);
                    let f1 = 40.0 * (16000.0f32 / 40.0).powf((b + 1) as f32 / BANDS as f32);
                    let i0 = ((f0 / rate) * FFT_SIZE as f32).max(1.0) as usize;
                    let i1 = (((f1 / rate) * FFT_SIZE as f32).ceil() as usize).min(FFT_SIZE / 2).max(i0 + 1);
                    let mut mag = 0.0f32;
                    for i in i0..i1 {
                        mag = mag.max(spectrum[i].norm());
                    }
                    let db = 20.0 * (mag.max(1e-6)).log10();
                    let norm = ((db + 70.0) / 55.0).clamp(0.0, 1.0);
                    bands[b] = norm;
                }
                for b in 0..BANDS {
                    smooth[b] = (smooth[b] * 0.55 + bands[b] * 0.45).clamp(0.0, 1.0);
                }
                let _ = proxy.send_event(UserEvent::Audio(smooth.to_vec()));
                let keep = FFT_SIZE / 2;
                let drain = acc.len().saturating_sub(keep);
                acc.drain(..drain);
            }
            std::thread::sleep(Duration::from_millis(30));
            // 静音时缓慢回落
            for s in smooth.iter_mut() {
                *s *= 0.99;
            }
        }
    }
}
