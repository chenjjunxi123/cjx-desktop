const S = {
  cfg: null, state: null, active: [], particles: [], fxKey: '', audio: new Array(32).fill(0),
  lyrics: [], lyricIndex: -1, musicTrack: '', wallKey: '', paused: false, frost: [],
  mouse: { x: innerWidth / 2, y: innerHeight / 2 }, trail: [], ripples: [],
  tree: { points: [], x: 0, y: 0, exploded: false, spread: 1 }, treeDrag: null,
  koi: [], food: [], kite: { x: 0, y: 0 }, cast: null, soundCtx: null,
  mistReady: false, flash: 0, lightning: [], nextThunder: 0, keyFlash: {},
  sceneKey: '', layerTimers: {}, customFns: [], customFnsKey: '',
};
const $ = (s) => document.querySelector(s);
const esc = (s) => String(s == null ? '' : s).replace(/[&<>"']/g, (c) => ({ '&': '&amp;', '<': '&lt;', '>': '&gt;', '"': '&quot;', "'": '&#39;' }[c]));
const fx = $('#fx'), fxc = fx.getContext('2d'), mist = $('#mist'), mctx = mist.getContext('2d');
const audioCanvas = $('#audio'), actx = audioCanvas.getContext('2d');
const player = $('#player');
let W = innerWidth, H = innerHeight, last = performance.now(), frames = 0, fpsTime = 0;
const WEATHER_EFFECTS = ['rain', 'snow', 'thunder', 'fog', 'frost', 'hail', 'dust', 'cloud', 'star'];
const DEFAULTS = {
  snow: [140, 1, 1, '#ffffff'], rain: [180, 1.5, 1, '#a8d8ff'], star: [100, .5, 1, '#ffe9a8'],
  sakura: [60, .8, 1, '#ffb7d5'], firefly: [50, .7, 1, '#c8ff8a'], hail: [55, 1.8, 1, '#d9f3ff'], dust: [170, 1, 1, '#d7b778'],
};
function send(action, extra) { try { window.ipc.postMessage(JSON.stringify(Object.assign({ action }, extra || {}))); } catch (_) {} }
function has(id) { return S.active.includes(id); }
let canvasScale = 1;
function applyCanvasSize() {
  const s = canvasScale;
  [fx, mist].forEach((cv) => { cv.width = Math.round(W * s); cv.height = Math.round(H * s); cv.style.width = W + 'px'; cv.style.height = H + 'px'; cv.getContext('2d').setTransform(s, 0, 0, s, 0, 0); });
  audioCanvas.width = Math.max(1, Math.round(audioCanvas.clientWidth)); audioCanvas.height = Math.max(1, Math.round(audioCanvas.clientHeight)); actx.setTransform(1, 0, 0, 1, 0, 0);
  S.mistReady = false;
}
function setCanvasScale(s) {
  if (canvasScale === s) return;
  canvasScale = s;
  applyCanvasSize();
}
function resize() {
  W = innerWidth; H = innerHeight;
  // 氛围粒子/云霜使用 0.6x 画布再拉伸铺满，交互动画才使用 1x，显著降低全屏填充与合成开销
  applyCanvasSize();
  if (!S.tree.x) { S.tree.x = W * .72; S.tree.y = H * .72; }
  S.tree.x = Math.min(W - 100, S.tree.x); S.tree.y = Math.min(H - 60, S.tree.y);
  makeFrost();
  if (S.cfg) applyScene();
}
addEventListener('resize', resize);

window.CJX = window.CJX || {};
CJX.onState = (state) => {
  S.state = state; S.cfg = state.config;
  applyWallpaper(); applyScene(); applyEffects(); applyWidgets(); applyAudio(); updateWeather(); updateIsland();
  if (typeof wakeLoop === 'function') wakeLoop();
};
CJX.onAudio = (bands) => { S.audio = bands; };
CJX.onStats = (stats) => {
  if (!S.state) S.state = { config: S.cfg };
  S.state.stats = stats; updateMonitor(stats); updateIsland();
};
CJX.onPause = (paused) => {
  S.paused = paused;
  const video = $('#wallpaper video');
  if (video) { if (paused) video.pause(); else video.play().catch(() => {}); }
  last = performance.now();
  if (typeof wakeLoop === 'function') wakeLoop();
};
CJX.onWeatherSearch = () => {};
CJX.onDockRunning = () => {};
CJX.toast = () => {};

function applyWallpaper() {
  const w = S.cfg.wallpaper, root = $('#wallpaper'), img = root.querySelector('.wp-img');
  const gamma = Math.pow(Math.max(.1, w.gamma / 100), .45);
  const bri = w.brightness / 100 * gamma;
  // 默认参数下不启用全屏滤镜，避免桌面层每帧重新滤镜合成
  const customFilter = Math.abs(bri - 1) > .005 || w.contrast !== 100 || w.saturation !== 100 || w.hue !== 0;
  root.style.filter = customFilter ? `brightness(${bri}) contrast(${w.contrast / 100}) saturate(${w.saturation / 100}) hue-rotate(${w.hue}deg)` : 'none';
  document.body.style.setProperty('--drift-a', 22 / w.speed + 's'); document.body.style.setProperty('--drift-b', 28 / w.speed + 's');
  document.body.style.setProperty('--star-speed', 90 / w.speed + 's'); document.body.style.setProperty('--flow-speed', 24 / w.speed + 's');
  document.body.dataset.wall = w.kind === 'anim' ? w.value : '';
  const key = `${w.kind}|${w.value}|${S.state.wallpaperUrl || ''}`;
  if (key !== S.wallKey) {
    S.wallKey = key;
    root.querySelectorAll('video').forEach((v) => { v.pause(); v.remove(); });
    img.style.backgroundImage = ''; img.classList.remove('show');
    if (w.kind === 'image' && S.state.wallpaperUrl) {
      img.style.backgroundImage = `url('${S.state.wallpaperUrl}')`; requestAnimationFrame(() => img.classList.add('show'));
    } else if (w.kind === 'video' && S.state.wallpaperUrl) {
      const video = document.createElement('video');
      video.src = S.state.wallpaperUrl; video.loop = true; video.autoplay = true; video.playsInline = true;
      video.oncanplay = () => { video.classList.add('show'); if (!S.paused) video.play().catch(() => {}); };
      root.appendChild(video);
    }
  }
  const fit = { cover: ['cover', 'cover'], contain: ['contain', 'contain'], stretch: ['100% 100%', 'fill'], center: ['auto', 'none'] }[w.fit] || ['cover', 'cover'];
  img.style.backgroundSize = fit[0];
  const video = root.querySelector('video');
  if (video) { video.style.objectFit = fit[1]; video.playbackRate = w.speed; video.muted = w.muted; video.volume = w.volume; }
  $('#reflection').style.backgroundImage = w.kind === 'image' && S.state.wallpaperUrl ? `url('${S.state.wallpaperUrl}')` : '';
}
function sceneLayers() { return (S.cfg && S.cfg.scene && S.cfg.scene.layers) || []; }
function sceneParticleLayers() { return sceneLayers().filter((l) => l.visible && l.kind === 'particle' && l.value); }
function audioLayer() { return sceneLayers().find((l) => l.visible && l.kind === 'audio'); }
function hexRgb(hex) {
  const t = String(hex || '').trim().replace('#', '');
  if (t.length >= 6) return [parseInt(t.slice(0, 2), 16) || 175, parseInt(t.slice(2, 4), 16) || 220, parseInt(t.slice(4, 6), 16) || 255];
  return [175, 220, 255];
}
function activeEffects() {
  const c = S.cfg, weather = S.state.weather || {};
  let list = (c.effects.active || []).slice();
  if (c.weather.enabled && c.weather.sync_effects) {
    list = list.filter((id) => !WEATHER_EFFECTS.includes(id));
    if (weather.ok) list.push(...(weather.effects || []));
  }
  for (const l of sceneParticleLayers()) list.push(l.value);
  return [...new Set(list)];
}
function opt(id) {
  const d = DEFAULTS[id] || [100, 1, 1, '#ffffff'], o = (S.cfg.effects.opts || {})[id] || {};
  const layer = sceneParticleLayers().find((l) => l.value === id);
  if (layer) return { count: layer.count ?? d[0], speed: layer.speed ?? d[1], size: layer.size ?? d[2], color: layer.color ?? d[3] };
  return { count: o.count ?? d[0], speed: o.speed ?? d[1], size: o.size ?? d[2], color: o.color ?? d[3] };
}
function applyEffects() {
  S.active = activeEffects();
  const particleKinds = S.active.filter((id) => DEFAULTS[id]);
  const key = S.active.slice().sort().join(',') + '|' + particleKinds.map((id) => { const o = opt(id); return `${id}:${o.count}:${o.speed}:${o.size}:${o.color}`; }).join('|');
  if (key !== S.fxKey) {
    S.fxKey = key; S.particles = [];
    particleKinds.forEach((kind) => { const o = opt(kind); for (let i = 0; i < o.count; i++) S.particles.push(makeParticle(kind, o, true)); });
  }
  document.body.classList.toggle('reflection', has('reflection'));
  const isDay = S.state.weather && S.state.weather.ok ? S.state.weather.is_day : (new Date().getHours() >= 6 && new Date().getHours() < 18);
  document.body.classList.toggle('daynight-night', has('daynight') && !isDay);
  document.body.classList.toggle('daynight-day', has('daynight') && isDay);
  if (!has('mist')) { mctx.clearRect(0, 0, W, H); S.mistReady = false; }
  if (has('tree') && !S.tree.points.length) initTree();
  if (has('koi') && !S.koi.length) initKoi();
  applyAudioLayer();
}
function applyAudioLayer() {
  const l = audioLayer();
  if (l) {
    audioCanvas.style.left = (l.x ?? 50) + '%'; audioCanvas.style.top = (l.y ?? 86) + '%';
    audioCanvas.style.width = (l.w ?? 44) + '%'; audioCanvas.style.height = (l.h ?? 9) + '%';
    audioCanvas.style.bottom = 'auto'; audioCanvas.style.transform = 'translate(-50%, -50%)';
    audioCanvas.style.opacity = l.opacity ?? 1;
  } else {
    audioCanvas.style.left = ''; audioCanvas.style.top = ''; audioCanvas.style.width = ''; audioCanvas.style.height = '';
    audioCanvas.style.bottom = ''; audioCanvas.style.transform = ''; audioCanvas.style.opacity = '';
  }
}
function applyCustomEffects() {
  const list = ((S.cfg.scene && S.cfg.scene.custom_effects) || []).filter((e) => e.enabled && e.lang === 'js');
  const key = list.map((e) => (e.name || '') + '\u0001' + (e.code || '')).join('\u0002');
  if (key === S.customFnsKey) return;
  S.customFnsKey = key; S.customFns = [];
  list.forEach((e, i) => {
    try {
      const fn = new Function('ctx', 'W', 'H', 'now', 'dt', 'level', 'audio', 'mouse', 'api', '"use strict";\n' + (e.code || ''));
      S.customFns.push({ fn, name: e.name || ('JS 特效 ' + (i + 1)) });
    } catch (err) { console.warn('自定义特效编译失败', e.name, err); }
  });
}
function applyScene() {
  const scene = S.cfg.scene || {}, layers = scene.layers || [];
  const key = JSON.stringify(layers);
  if (key !== S.sceneKey) {
    S.sceneKey = key; S.layerTimers = {};
    const root = $('#sceneLayers');
    root.innerHTML = '';
    layers.forEach((l, i) => {
      if (!l.visible || (l.kind !== 'image' && l.kind !== 'video')) return;
      const el = document.createElement('div');
      el.className = 'scene-layer'; el.dataset.index = String(i);
      el.style.left = (l.x ?? 0) + '%'; el.style.top = (l.y ?? 0) + '%';
      el.style.width = (l.w ?? 100) + '%'; el.style.height = (l.h ?? 100) + '%';
      el.style.opacity = String(l.opacity ?? 1);
      el.style.transform = `rotate(${l.rotation || 0}deg)`;
      el.style.mixBlendMode = l.blend || 'normal';
      if (l.mask === 'circle') {
        el.style.borderRadius = '50%';
        el.style.webkitMaskImage = 'radial-gradient(circle, #000 68%, transparent 100%)';
        el.style.maskImage = 'radial-gradient(circle, #000 68%, transparent 100%)';
      } else if (l.mask === 'rounded') {
        el.style.borderRadius = '28px';
      } else if (l.mask === 'linear') {
        el.style.webkitMaskImage = 'linear-gradient(180deg, #000 55%, transparent 100%)';
        el.style.maskImage = 'linear-gradient(180deg, #000 55%, transparent 100%)';
      }
      if (l.kind === 'image') {
        if (l.value) el.style.backgroundImage = `url('/wallpaper/${encodeURIComponent(l.value)}')`;
      } else if (l.value) {
        const v = document.createElement('video');
        v.src = `/wallpaper/${encodeURIComponent(l.value)}`;
        v.loop = true; v.muted = true; v.autoplay = true; v.playsInline = true;
        v.play().catch(() => {});
        el.appendChild(v);
      }
      root.appendChild(el);
    });
  }
  const mask = scene.mask || { kind: 'none' };
  const wp = $('#wallpaper');
  let maskImg = '';
  const feather = Math.max(0, Math.min(100, mask.feather ?? 45));
  if (mask.kind === 'vignette') maskImg = `radial-gradient(ellipse at center, #000 ${Math.max(0, 100 - feather)}%, transparent 100%)`;
  else if (mask.kind === 'circle') maskImg = `radial-gradient(circle at 50% 50%, #000 ${Math.max(0, 100 - feather)}%, transparent 100%)`;
  else if (mask.kind === 'linear') maskImg = `linear-gradient(${mask.angle ?? 180}deg, #000 ${Math.max(0, 100 - feather)}%, transparent 100%)`;
  wp.style.webkitMaskImage = maskImg; wp.style.maskImage = maskImg;
  wp.style.borderRadius = mask.kind === 'rounded' ? Math.round(Math.min(W, H) * (mask.radius ?? 18) / 200) + 'px' : '';
  applyCustomEffects();
}
function makeParticle(kind, o, spread) {
  const p = { kind, color: o.color, size: o.size, speed: o.speed, x: Math.random() * W, y: spread ? Math.random() * H : -20, vx: 0, vy: 0, r: 1, rot: Math.random() * 6.28, phase: Math.random() * 6.28, alpha: 1 };
  if (kind === 'snow') { p.r = (1.4 + Math.random() * 2.6) * o.size; p.vy = (14 + Math.random() * 26) * o.speed; p.vx = (Math.random() - .5) * 16 * o.speed; }
  else if (kind === 'rain') { p.r = .8 + Math.random(); p.vy = (320 + Math.random() * 260) * o.speed; p.vx = -70 * o.speed; p.len = (10 + Math.random() * 16) * o.size; }
  else if (kind === 'star') { p.r = (.6 + Math.random() * 1.8) * o.size; p.vx = (Math.random() - .5) * 4 * o.speed; p.vy = -2 * o.speed; }
  else if (kind === 'sakura') { p.r = (3 + Math.random() * 3.5) * o.size; p.vy = (18 + Math.random() * 22) * o.speed; p.vx = (Math.random() - .5) * 30 * o.speed; }
  else if (kind === 'firefly') { p.r = (1.2 + Math.random() * 2) * o.size; p.vx = (Math.random() - .5) * 22 * o.speed; p.vy = (Math.random() - .5) * 16 * o.speed; }
  else if (kind === 'hail') { p.r = (1.8 + Math.random() * 2.5) * o.size; p.vy = (400 + Math.random() * 260) * o.speed; p.vx = -90 * o.speed; }
  else if (kind === 'dust') { p.r = (.5 + Math.random() * 2) * o.size; p.vx = (90 + Math.random() * 170) * o.speed; p.vy = (Math.random() - .5) * 25; }
  return p;
}
function updateParticles(dt) {
  for (const p of S.particles) {
    p.phase += dt * 1.4; p.x += p.vx * dt; p.y += p.vy * dt;
    if (p.kind === 'snow') p.x += Math.sin(p.phase * .8) * 12 * dt;
    else if (p.kind === 'sakura') { p.x += Math.sin(p.phase) * 22 * dt; p.rot += dt * 1.7; }
    else if (p.kind === 'firefly') { p.x += Math.sin(p.phase) * 8 * dt; p.y += Math.cos(p.phase * .5) * 8 * dt; p.alpha = .25 + Math.abs(Math.sin(p.phase * .8)) * .6; }
    if (p.y > H + 25 || p.x < -30 || p.x > W + 30 || p.y < -25) {
      if (p.kind === 'star' || p.kind === 'firefly') { p.y = H + 10; p.x = Math.random() * W; }
      else { p.y = -20 - Math.random() * 100; p.x = Math.random() * (W + 100); }
      if (p.kind === 'dust') { p.x = -20; p.y = Math.random() * H; }
      if ((p.kind === 'rain' || p.kind === 'hail') && Math.random() < .18) S.ripples.push({ x: p.x, y: H - 20 - Math.random() * 80, life: 0, max: .55 });
    }
    if (p.kind === 'dust' && p.vx > 0 && p.x > W + 20) { p.x = -20; p.y = Math.random() * H; }
  }
}
function drawParticles() {
  if (!S.particles.length) return;
  const level = S.audio.reduce((a, b) => a + b, 0) / Math.max(1, S.audio.length);
  // 按 种类+颜色 合并为单条路径批量绘制，去掉逐粒子 save/restore 与昂贵的 shadowBlur
  const groups = new Map();
  for (const p of S.particles) {
    const k = p.kind + '|' + p.color;
    let g = groups.get(k);
    if (!g) { g = []; groups.set(k, g); }
    g.push(p);
  }
  for (const [key, list] of groups) {
    const sep = key.indexOf('|');
    const kind = key.slice(0, sep), color = key.slice(sep + 1);
    fxc.fillStyle = color; fxc.strokeStyle = color;
    if (kind === 'snow') {
      fxc.globalAlpha = .72; fxc.beginPath();
      for (const p of list) { const r = p.r * (1 + level * .4); fxc.moveTo(p.x + r, p.y); fxc.arc(p.x, p.y, r, 0, 6.283); }
      fxc.fill();
    } else if (kind === 'rain') {
      fxc.globalAlpha = .42; fxc.lineWidth = 1.35; fxc.beginPath();
      for (const p of list) { fxc.moveTo(p.x, p.y); fxc.lineTo(p.x - p.len * .28, p.y + p.len); }
      fxc.stroke();
    } else if (kind === 'star') {
      fxc.globalAlpha = .72; fxc.beginPath();
      for (const p of list) { fxc.moveTo(p.x + p.r, p.y); fxc.arc(p.x, p.y, p.r, 0, 6.283); }
      fxc.fill();
    } else if (kind === 'hail') {
      fxc.globalAlpha = .8; fxc.beginPath();
      for (const p of list) { fxc.moveTo(p.x + p.r, p.y); fxc.arc(p.x, p.y, p.r, 0, 6.283); }
      fxc.fill();
      fxc.globalAlpha = .25; fxc.beginPath();
      for (const p of list) { fxc.moveTo(p.x, p.y - 18); fxc.lineTo(p.x, p.y); }
      fxc.stroke();
    } else if (kind === 'dust') {
      fxc.globalAlpha = .25; fxc.beginPath();
      for (const p of list) { fxc.moveTo(p.x + p.r, p.y); fxc.arc(p.x, p.y, p.r, 0, 6.283); }
      fxc.fill();
    } else if (kind === 'sakura') {
      fxc.globalAlpha = .8;
      for (const p of list) {
        fxc.save(); fxc.translate(p.x, p.y); fxc.rotate(p.rot);
        fxc.beginPath(); fxc.ellipse(0, 0, p.r, p.r * .62, 0, 0, 6.283); fxc.fill(); fxc.restore();
      }
    } else if (kind === 'firefly') {
      for (const p of list) {
        fxc.globalAlpha = p.alpha; fxc.beginPath();
        fxc.moveTo(p.x + p.r, p.y); fxc.arc(p.x, p.y, p.r, 0, 6.283); fxc.fill();
      }
    }
  }
  fxc.globalAlpha = 1;
}
function drawBackAtmosphere(now) {
  if (has('dust')) { fxc.fillStyle = 'rgba(171,127,55,.10)'; fxc.fillRect(0, 0, W, H); }
  if (has('cloud')) {
    fxc.save(); fxc.globalAlpha = .15;
    for (let i = 0; i < 3; i++) { const x = (now * 8 + i * W / 2.6) % (W * 1.4) - W * .2, y = 80 + i * 110; const g = fxc.createRadialGradient(x, y, 0, x, y, 250); g.addColorStop(0, '#0b1326'); g.addColorStop(1, 'transparent'); fxc.fillStyle = g; fxc.fillRect(x - 260, y - 180, 520, 360); }
    fxc.restore();
  }
  if (has('fog')) {
    fxc.save(); fxc.globalAlpha = .36;
    for (let i = 0; i < 2; i++) { const y = H * (.3 + i * .36) + Math.sin(now * .15 + i) * 50; const g = fxc.createLinearGradient(0, y - 100, 0, y + 100); g.addColorStop(0, 'transparent'); g.addColorStop(.5, 'rgba(205,218,228,.48)'); g.addColorStop(1, 'transparent'); fxc.fillStyle = g; fxc.fillRect(0, y - 100, W, 200); }
    fxc.restore();
  }
}
function makeFrost() {
  S.frost = [];
  for (let i = 0; i < 100; i++) { const edge = i % 4, along = Math.random(); let x, y, a; if (edge === 0) { x = along * W; y = 0; a = 1.57; } else if (edge === 1) { x = W; y = along * H; a = 3.14; } else if (edge === 2) { x = along * W; y = H; a = -1.57; } else { x = 0; y = along * H; a = 0; } S.frost.push({ x, y, a: a + (Math.random() - .5) * 1.5, len: 8 + Math.random() * 42 }); }
}
function drawFrontAtmosphere(now, dt) {
  if (has('frost')) {
    const weather = S.state.weather || {}, strength = (S.cfg.weather.enabled && S.cfg.weather.sync_effects && weather.ok) ? weather.frost_strength || .2 : .65;
    fxc.save(); fxc.strokeStyle = `rgba(225,242,255,${.25 + strength * .55})`; fxc.lineWidth = .7 + strength;
    const count = Math.round(S.frost.length * strength);
    for (let i = 0; i < count; i++) { const f = S.frost[i]; fxc.beginPath(); fxc.moveTo(f.x, f.y); fxc.lineTo(f.x + Math.cos(f.a) * f.len, f.y + Math.sin(f.a) * f.len); fxc.stroke(); }
    fxc.restore();
  }
  if (has('thunder')) {
    if (now > S.nextThunder) {
      S.nextThunder = now + 4 + Math.random() * 8; S.flash = 1; S.lightning = [];
      let x = W * (.2 + Math.random() * .6), y = 0;
      while (y < H * .65) { S.lightning.push([x, y]); x += (Math.random() - .5) * 55; y += 25 + Math.random() * 40; }
    }
    S.flash = Math.max(0, S.flash - dt * 2.8);
    if (S.flash > 0) {
      fxc.save(); fxc.fillStyle = `rgba(205,225,255,${S.flash * .32})`; fxc.fillRect(0, 0, W, H); fxc.strokeStyle = `rgba(235,246,255,${S.flash})`; fxc.lineWidth = 2.5; fxc.shadowColor = '#b7d9ff'; fxc.shadowBlur = 22; fxc.beginPath(); S.lightning.forEach((p, i) => i ? fxc.lineTo(p[0], p[1]) : fxc.moveTo(p[0], p[1])); fxc.stroke(); fxc.restore();
    }
  }
  if (has('vortex')) {
    fxc.save(); fxc.translate(W / 2, H / 2); fxc.rotate(now * .18); fxc.lineWidth = 8;
    for (let i = 0; i < 32; i++) { const r = Math.min(W, H) * .16 + i * Math.max(W, H) / 55; fxc.strokeStyle = `rgba(${90 + i * 3},${110 + i * 2},190,.035)`; fxc.beginPath(); fxc.arc(0, 0, r, i * .17, i * .17 + 1.3); fxc.stroke(); }
    fxc.restore();
  }
}
function audioLevel() { return S.audio.reduce((a, b) => a + b, 0) / Math.max(1, S.audio.length); }
function initTree() {
  for (let i = 0; i < 220; i++) { const y = Math.random(), r = (1 - y) * 155 * Math.sqrt(Math.random()), a = Math.random() * 6.283; S.tree.points.push({ y, r, a, size: .7 + Math.random() * 1.7, phase: Math.random() * 6.28 }); }
}
let treeSprites = null;
function makeTreeSprite(hex) {
  const r = parseInt(hex.slice(1, 3), 16), g = parseInt(hex.slice(3, 5), 16), b = parseInt(hex.slice(5, 7), 16);
  const c = document.createElement('canvas'); c.width = c.height = 32;
  const x = c.getContext('2d');
  const grad = x.createRadialGradient(16, 16, 0, 16, 16, 16);
  grad.addColorStop(0, `rgba(${r},${g},${b},1)`);
  grad.addColorStop(.3, `rgba(${r},${g},${b},.55)`);
  grad.addColorStop(1, `rgba(${r},${g},${b},0)`);
  x.fillStyle = grad; x.fillRect(0, 0, 32, 32);
  return c;
}
function treeSpritesFor() {
  if (!treeSprites) treeSprites = { gold: makeTreeSprite('#ffe6a1'), cyan: makeTreeSprite('#9ee8ff'), purple: makeTreeSprite('#d2b0ff') };
  return treeSprites;
}
function drawTree(now, dt) {
  const t = S.tree; t.spread += ((t.exploded ? 2.3 : 1) - t.spread) * Math.min(1, dt * 3);
  const height = 275, level = audioLevel(), sprites = treeSpritesFor();
  fxc.save(); fxc.fillStyle = 'rgba(69,45,28,.75)'; fxc.fillRect(t.x - 5, t.y - 12, 10, 28);
  for (const p of t.points) {
    const a = p.a + now * .42, r = p.r * t.spread, x = t.x + Math.cos(a) * r, y = t.y - p.y * height + Math.sin(a) * r * .16;
    const glow = Math.min(1, .45 + Math.abs(Math.sin(now * 2 + p.phase)) * .55 + level * .5);
    const size = p.size * (1 + level), spr = p.y > .88 ? sprites.gold : (p.phase > 3.14 ? sprites.cyan : sprites.purple);
    fxc.globalAlpha = glow * .85;
    fxc.drawImage(spr, x - size * 6, y - size * 6, size * 12, size * 12);
    fxc.globalAlpha = glow;
    fxc.fillStyle = p.y > .88 ? '#ffe6a1' : (p.phase > 3.14 ? '#9ee8ff' : '#d2b0ff');
    fxc.beginPath(); fxc.arc(x, y, size, 0, 6.283); fxc.fill();
  }
  fxc.restore();
}
function pianoRect() { return { x: W / 2 - 280, y: H - 130, w: 560, h: 100 }; }
function drawPiano(now) {
  const r = pianoRect(), keys = 14, kw = r.w / keys;
  fxc.save(); fxc.fillStyle = 'rgba(12,16,24,.75)'; fxc.beginPath(); fxc.roundRect(r.x - 8, r.y - 8, r.w + 16, r.h + 16, 13); fxc.fill();
  for (let i = 0; i < keys; i++) { const flash = Math.max(0, 1 - (now - (S.keyFlash['p' + i] || 0)) * 3); fxc.fillStyle = flash ? `rgba(112,165,255,${.35 + flash * .6})` : 'rgba(245,247,250,.88)'; fxc.fillRect(r.x + i * kw + 1, r.y, kw - 2, r.h); }
  [0, 1, 3, 4, 5, 7, 8, 10, 11, 12].forEach((i) => { fxc.fillStyle = 'rgba(12,15,21,.95)'; fxc.fillRect(r.x + (i + 1) * kw - kw * .27, r.y, kw * .54, r.h * .58); }); fxc.restore();
}
function guzhengRect() { return { x: W / 2 - 280, y: H - 155, w: 560, h: 110 }; }
function drawGuzheng() {
  const r = guzhengRect(); fxc.save(); fxc.fillStyle = 'rgba(94,47,31,.75)'; fxc.beginPath(); fxc.roundRect(r.x, r.y, r.w, r.h, 35); fxc.fill();
  for (let i = 0; i < 13; i++) { const y = r.y + 13 + i * 7; fxc.strokeStyle = `rgba(245,215,158,${.4 + i / 30})`; fxc.beginPath(); fxc.moveTo(r.x + 25, y); fxc.lineTo(r.x + r.w - 25, y); fxc.stroke(); fxc.fillStyle = 'rgba(225,178,110,.7)'; fxc.beginPath(); fxc.moveTo(r.x + 330, y - 4); fxc.lineTo(r.x + 336, y + 4); fxc.lineTo(r.x + 324, y + 4); fxc.fill(); } fxc.restore();
}
function drawMusicBox(now) {
  const x = W / 2, y = H * .70; fxc.save(); fxc.translate(x, y); fxc.rotate(now * .35); fxc.fillStyle = 'rgba(197,164,96,.45)'; fxc.strokeStyle = 'rgba(255,226,163,.7)'; fxc.lineWidth = 2; fxc.beginPath(); fxc.ellipse(0, 0, 90, 42, 0, 0, 6.283); fxc.fill(); fxc.stroke();
  for (let i = 0; i < 18; i++) { const a = i * 6.283 / 18; fxc.beginPath(); fxc.arc(Math.cos(a) * 65, Math.sin(a) * 30, 2.3, 0, 6.283); fxc.fillStyle = '#ffe5a8'; fxc.fill(); } fxc.restore();
}
function drawRhythm(now) {
  const level = audioLevel(); fxc.save();
  for (let i = 0; i < 28; i++) { const a = i * 6.283 / 28 + now * .18, v = S.audio[i % S.audio.length] || level, r = 35 + v * 90 + Math.sin(now * 2 + i) * 4; fxc.fillStyle = `hsla(${190 + i * 5},90%,70%,${.35 + v})`; fxc.beginPath(); fxc.arc(S.mouse.x + Math.cos(a) * r, S.mouse.y + Math.sin(a) * r, 2 + v * 5, 0, 6.283); fxc.fill(); } fxc.restore();
}
function drawTrail(dt) {
  for (const p of S.trail) p.life -= dt; S.trail = S.trail.filter((p) => p.life > 0);
  if (S.trail.length < 2) return; fxc.save(); fxc.lineCap = 'round';
  for (let i = 1; i < S.trail.length; i++) { const a = S.trail[i - 1], b = S.trail[i]; fxc.strokeStyle = `hsla(${(i * 5 + performance.now() * .04) % 360},90%,70%,${Math.min(a.life,b.life)})`; fxc.lineWidth = 2 + b.life * 3; fxc.beginPath(); fxc.moveTo(a.x, a.y); fxc.lineTo(b.x, b.y); fxc.stroke(); } fxc.restore();
}
function drawKite(dt) {
  const k = S.kite, tx = S.mouse.x + 70, ty = S.mouse.y - 150; k.x += (tx - k.x) * Math.min(1, dt * 2.5); k.y += (ty - k.y) * Math.min(1, dt * 2.5);
  fxc.save(); fxc.strokeStyle = 'rgba(255,255,255,.5)'; fxc.beginPath(); fxc.moveTo(S.mouse.x, S.mouse.y); fxc.quadraticCurveTo((S.mouse.x + k.x) / 2 + 30, (S.mouse.y + k.y) / 2, k.x, k.y); fxc.stroke(); fxc.translate(k.x, k.y); fxc.rotate(Math.sin(performance.now() * .002) * .16); fxc.fillStyle = 'rgba(112,165,255,.72)'; fxc.beginPath(); fxc.moveTo(0,-35); fxc.lineTo(27,0); fxc.lineTo(0,40); fxc.lineTo(-27,0); fxc.closePath(); fxc.fill(); fxc.stroke(); fxc.beginPath(); fxc.moveTo(0,40); fxc.quadraticCurveTo(25,70,-10,100); fxc.stroke(); fxc.restore();
}
function initKoi() { for (let i = 0; i < 7; i++) S.koi.push({ x: Math.random() * W, y: H * (.65 + Math.random() * .28), a: Math.random() * 6.283, speed: 15 + Math.random() * 18, size: 10 + Math.random() * 7, color: i % 3 ? '#e7edf2' : '#ed936c' }); }
function drawKoi(dt, now) {
  fxc.save(); fxc.fillStyle = 'rgba(24,91,122,.10)'; fxc.fillRect(0, H * .58, W, H * .42);
  for (const f of S.food) { f.life -= dt; fxc.fillStyle = '#d9bd7a'; fxc.beginPath(); fxc.arc(f.x, f.y, 2, 0, 6.283); fxc.fill(); }
  S.food = S.food.filter((f) => f.life > 0);
  for (const k of S.koi) {
    let target = null, dist = Infinity;
    for (const food of S.food) { const d = Math.hypot(food.x - k.x, food.y - k.y); if (d < dist) { target = food; dist = d; } }
    if (target) k.a = Math.atan2(target.y - k.y, target.x - k.x); else k.a += Math.sin(now + k.x) * dt * .12;
    const speed = k.speed * (target ? 2.1 : 1); k.x += Math.cos(k.a) * speed * dt; k.y += Math.sin(k.a) * speed * dt;
    if (k.x < -30) k.x = W + 20; if (k.x > W + 30) k.x = -20; if (k.y < H * .58 || k.y > H + 20) k.a *= -1;
    fxc.save(); fxc.translate(k.x, k.y); fxc.rotate(k.a); fxc.fillStyle = k.color; fxc.globalAlpha = .82; fxc.beginPath(); fxc.ellipse(0, 0, k.size * 1.8, k.size * .65, 0, 0, 6.283); fxc.fill(); fxc.beginPath(); fxc.moveTo(-k.size * 1.5,0); fxc.lineTo(-k.size * 2.4,-k.size * .7); fxc.lineTo(-k.size * 2.4,k.size * .7); fxc.fill(); fxc.fillStyle = '#d76551'; fxc.beginPath(); fxc.arc(k.size * .5,-k.size * .15,k.size * .28,0,6.283); fxc.fill(); fxc.restore();
  } fxc.restore();
}
function drawFishing(now) {
  const x = W - 130, y = H * .48, bob = S.cast || { x: W * .63, y: H * .73 }; fxc.save(); fxc.strokeStyle = 'rgba(211,176,112,.85)'; fxc.lineWidth = 4; fxc.beginPath(); fxc.moveTo(x + 90, y - 140); fxc.lineTo(x, y); fxc.stroke(); fxc.strokeStyle = 'rgba(230,240,248,.55)'; fxc.lineWidth = 1; fxc.beginPath(); fxc.moveTo(x, y); fxc.lineTo(bob.x, bob.y + Math.sin(now * 3) * 3); fxc.stroke(); fxc.fillStyle = '#ef7d85'; fxc.beginPath(); fxc.arc(bob.x, bob.y + Math.sin(now * 3) * 3, 4, 0, 6.283); fxc.fill(); fxc.restore();
}
function drawRipples(dt) {
  for (const r of S.ripples) r.life += dt; S.ripples = S.ripples.filter((r) => r.life < (r.max || 1));
  fxc.save();
  for (const r of S.ripples) {
    const t = r.life / (r.max || 1), rgb = hexRgb(r.color || '#afdcff');
    fxc.strokeStyle = `rgba(${rgb[0]},${rgb[1]},${rgb[2]},${(1 - t) * .65})`;
    fxc.lineWidth = 1.5;
    const sx = (r.scale || 90) * t;
    fxc.beginPath(); fxc.ellipse(r.x, r.y, sx, Math.max(1, sx * .27), 0, 0, 6.283); fxc.stroke();
  }
  fxc.restore();
}
function updateRippleLayers(now) {
  for (const l of sceneLayers()) {
    if (!l.visible || l.kind !== 'ripple') continue;
    const key = (l.name || 'ripple') + '|' + l.x + '|' + l.y;
    if (!S.layerTimers[key]) S.layerTimers[key] = now + Math.random() * 600;
    if (now > S.layerTimers[key]) {
      const speed = Math.max(.1, l.speed || 1);
      S.layerTimers[key] = now + 2600 / speed;
      S.ripples.push({
        x: (l.x ?? 50) / 100 * W, y: (l.y ?? 50) / 100 * H, life: 0,
        max: Math.max(.6, l.size || 1), color: l.color || '#a8d8ff',
        scale: Math.max(24, (l.count || 1) * 24 * (l.size || 1)),
      });
    }
  }
}
function drawMusicAurora(now) {
  fxc.save(); fxc.globalCompositeOperation = 'screen';
  for (let j = 0; j < 4; j++) { fxc.beginPath(); for (let x = 0; x <= W; x += 24) { const band = S.audio[Math.floor(x / W * 31)] || 0, y = H * .2 + j * 45 + Math.sin(x * .008 + now + j) * (35 + band * 90); if (x) fxc.lineTo(x, y); else fxc.moveTo(x, y); } fxc.strokeStyle = `hsla(${160 + j * 35},85%,65%,.16)`; fxc.lineWidth = 26; fxc.stroke(); } fxc.restore();
}
function updateMist() {
  if (!has('mist')) return;
  if (!S.mistReady) { S.mistReady = true; mctx.globalCompositeOperation = 'source-over'; const g = mctx.createLinearGradient(0, 0, W, H); g.addColorStop(0, 'rgba(220,235,242,.72)'); g.addColorStop(1, 'rgba(154,180,196,.56)'); mctx.fillStyle = g; mctx.fillRect(0, 0, W, H); }
}
function eraseMist(x, y) {
  if (!has('mist') || !S.mistReady) return; mctx.save(); mctx.globalCompositeOperation = 'destination-out'; const g = mctx.createRadialGradient(x, y, 4, x, y, 60); g.addColorStop(0, 'rgba(0,0,0,.75)'); g.addColorStop(1, 'rgba(0,0,0,0)'); mctx.fillStyle = g; mctx.beginPath(); mctx.arc(x, y, 60, 0, 6.283); mctx.fill(); mctx.restore();
}
function drawAudio() {
  const on = S.cfg.effects.audio || audioLayer();
  if (!on) {
    if (audioCanvas.classList.contains('show')) { audioCanvas.classList.remove('show'); actx.clearRect(0, 0, audioCanvas.width, audioCanvas.height); }
    return;
  }
  audioCanvas.classList.add('show');
  const w = audioCanvas.clientWidth, h = audioCanvas.clientHeight;
  if (w <= 0 || h <= 0) return;
  actx.clearRect(0, 0, w, h);
  const n = 32, gap = 4, bw = Math.max(2, (w - gap * (n - 1)) / n);
  const g = actx.createLinearGradient(0, 0, 0, h); g.addColorStop(0, '#79b7ff'); g.addColorStop(1, 'rgba(145,105,220,.15)');
  actx.fillStyle = g; actx.beginPath();
  for (let i = 0; i < n; i++) {
    const v = Math.max(.02, S.audio[i] || 0), bh = Math.pow(v, 1.35) * (h - 6), x = i * (bw + gap);
    actx.roundRect(x, h - bh, bw, bh, 3);
    S.audio[i] *= .96;
  }
  actx.fill();
}

function applyWidgets() {
  const c = S.cfg.cards;
  document.body.dataset.material = c.material || 'glass'; document.body.style.setProperty('--card-scale', c.scale || 1);
  const map = { clock: c.clock, calendar: c.calendar, weather: c.weather, monitor: c.monitor, countdown: c.countdown, notes: c.notes, todo: c.todo, folder: c.app_folder, music: c.music && !!S.cfg.music.track, island: c.dynamic_island };
  Object.entries(map).forEach(([id, show]) => { const el = document.getElementById(id); el.classList.toggle('hidden', !show); const p = c.positions && c.positions[id]; if (p) { el.style.left = p.x + '%'; el.style.top = p.y + '%'; el.style.right = 'auto'; el.style.bottom = 'auto'; el.style.translate = 'none'; } });
  const notes = $('#notesText'); if (document.activeElement !== notes) notes.value = c.notes_text || '';
  renderTodo(c.todo_text || ''); renderFolder(S.state.folderItems || []); buildCalendar(); updateClock(); updateCountdown();
}
function pad(n) { return String(n).padStart(2, '0'); }
function updateClock() {
  if (!S.cfg) return; const now = new Date(); let h = now.getHours(), suffix = '';
  if (!S.cfg.cards.clock24) { suffix = h < 12 ? ' AM' : ' PM'; h = h % 12 || 12; }
  $('#clockTime').textContent = pad(h) + ':' + pad(now.getMinutes()) + suffix;
  $('#clockDate').textContent = `${now.getFullYear()} 年 ${now.getMonth() + 1} 月 ${now.getDate()} 日 · ${['星期日','星期一','星期二','星期三','星期四','星期五','星期六'][now.getDay()]}`;
  $('#islandTitle').textContent = `CJX · ${pad(now.getHours())}:${pad(now.getMinutes())}`;
}
let calendarKey = '';
function lunar(date) { try { return new Intl.DateTimeFormat('zh-CN-u-ca-chinese', { month: 'long', day: 'numeric' }).format(date); } catch (_) { return '农历'; } }
function holiday(date) { return { '01-01': '元旦', '02-14': '情人节', '03-08': '妇女节', '04-01': '愚人节', '05-01': '劳动节', '06-01': '儿童节', '09-10': '教师节', '10-01': '国庆节', '12-25': '圣诞节' }[`${pad(date.getMonth()+1)}-${pad(date.getDate())}`] || ''; }
function buildCalendar() {
  if (!S.cfg || !S.cfg.cards.calendar) return; const now = new Date(), year = now.getFullYear(), month = now.getMonth(), key = `${year}-${month}`;
  $('#calLunar').textContent = lunar(now); $('#calHoliday').textContent = holiday(now) ? `今日 · ${holiday(now)}` : `今日农历 · ${lunar(now)}`;
  if (calendarKey === key) return; calendarKey = key; $('#calMonth').textContent = `${year} 年 ${month + 1} 月`;
  const start = (new Date(year, month, 1).getDay() + 6) % 7, days = new Date(year, month + 1, 0).getDate(), prev = new Date(year, month, 0).getDate(), cells = [];
  for (let i = start - 1; i >= 0; i--) cells.push(`<div class="cal-day dim">${prev-i}</div>`);
  for (let d = 1; d <= days; d++) { const date = new Date(year, month, d), fest = holiday(date); cells.push(`<div class="cal-day ${d === now.getDate() ? 'today' : ''} ${fest ? 'holiday' : ''}" title="${fest || lunar(date)}">${d}</div>`); }
  let next = 1; while (cells.length % 7 || cells.length < 35) cells.push(`<div class="cal-day dim">${next++}</div>`); $('#calGrid').innerHTML = cells.join('');
}
function updateWeather() {
  const w = S.state.weather || {};
  $('#weatherTemp').textContent = w.ok ? Math.round(w.temperature) + '°' : '--°'; $('#weatherCondition').textContent = w.loading ? '更新中' : w.condition || '等待更新';
  $('#weatherCity').textContent = [w.city, w.region].filter(Boolean).join(' · ') || (S.cfg.weather.enabled ? '正在定位' : '真实天气已关闭');
  $('#weatherMeta').textContent = w.ok ? `湿度 ${w.humidity}% · 风速 ${w.wind_speed} km/h` : (w.error || '等待气象数据');
}
function updateMonitor(s) { $('#monCpu').textContent = Number(s.cpu || 0).toFixed(1) + '%'; $('#monRam').textContent = Number(s.ram || 0).toFixed(0) + ' MB'; $('#monGpu').textContent = s.gpu < 0 ? '--' : Number(s.gpu || 0).toFixed(1) + '%'; $('#monFps').textContent = (s.fps || 0) + ' FPS'; }
function updateIsland() { if (!S.state) return; $('#islandMusic').textContent = S.cfg && S.cfg.music.track ? (S.cfg.music.title || '正在播放') : '未播放音乐'; const s = S.state.stats || {}; $('#islandStats').textContent = `CPU ${Number(s.cpu || 0).toFixed(0)}%`; }
function updateCountdown() {
  if (!S.cfg) return; const c = S.cfg.cards, target = new Date(c.countdown_target); $('#countTitle').textContent = c.countdown_title || '目标日';
  if (!c.countdown_target || Number.isNaN(target.getTime())) { $('#countValue').textContent = '未设置'; $('#countTarget').textContent = '在桌面组件中选择目标时间'; return; }
  let diff = target.getTime() - Date.now(), past = diff < 0; diff = Math.abs(diff); const days = Math.floor(diff / 86400000), hours = Math.floor(diff / 3600000) % 24, min = Math.floor(diff / 60000) % 60, sec = Math.floor(diff / 1000) % 60;
  $('#countValue').textContent = `${past ? '已过 ' : ''}${days}天 ${pad(hours)}:${pad(min)}:${pad(sec)}`; $('#countTarget').textContent = target.toLocaleString('zh-CN', { hour12: false });
}
function renderTodo(text) {
  const lines = text.split(/\r?\n/).filter((x) => x.trim()); $('#todoList').innerHTML = lines.length ? lines.map((line, i) => { const done = /^\[x\]\s*/i.test(line); return `<div class="todo-item ${done ? 'done' : ''}" data-todo="${i}"><span class="todo-check"></span><span class="todo-text">${esc(line.replace(/^\[x\]\s*/i,''))}</span></div>`; }).join('') : '<div class="folder-empty">在桌面组件中添加待办，每行一项</div>';
}
function renderFolder(items) { $('#folderList').innerHTML = items.length ? items.map((item) => `<button class="folder-item" data-folder="${esc(item.path)}" title="${esc(item.path)}">${item.isDir ? '文件夹 · ' : ''}${esc(item.name)}</button>`).join('') : '<div class="folder-empty">文件夹为空，或尚未设置有效路径</div>'; }
function parseLrc(text) { const out = []; (text || '').split(/\r?\n/).forEach((raw) => { const m = raw.match(/\[(\d{1,2}):(\d{1,2})(?:[.:](\d{1,3}))?\]\s*(.*)/); if (m && m[4].trim()) out.push({ t: +m[1]*60 + +m[2] + (m[3] ? +('0.'+m[3]) : 0), text: m[4].trim() }); }); return out.sort((a,b) => a.t-b.t); }
function applyAudio() {
  const m = S.cfg.music; $('#muTitle').textContent = m.title || (m.track ? m.track.replace(/\.[^.]+$/, '') : '未选择音乐'); S.lyrics = parseLrc(S.state.lyricsText); S.lyricIndex = -1;
  if (S.state.musicUrl && S.musicTrack !== S.state.musicUrl) { S.musicTrack = S.state.musicUrl; player.src = S.state.musicUrl; player.volume = .9; player.play().catch(() => {}); }
  else if (!S.state.musicUrl) { S.musicTrack = ''; player.removeAttribute('src'); player.pause(); }
  $('#muLyric').textContent = S.lyrics.length ? '歌词已载入' : (m.track ? '暂无歌词' : '在桌面组件中添加音乐与歌词');
}
$('#muPlay').addEventListener('click', (e) => { e.stopPropagation(); if (player.paused) player.play().catch(() => {}); else player.pause(); });
setInterval(() => {
  $('#muPlay').textContent = player.paused ? '播放' : '暂停'; if (player.duration > 0) $('#muProgress').style.width = player.currentTime / player.duration * 100 + '%';
  let idx = -1; for (let i = 0; i < S.lyrics.length; i++) { if (S.lyrics[i].t <= player.currentTime + .15) idx = i; else break; }
  if (idx !== S.lyricIndex && idx >= 0) { S.lyricIndex = idx; $('#muLyric').textContent = S.lyrics[idx].text; }
}, 300);

function playTone(freq, duration = .55, type = 'sine') {
  try {
    const AC = window.AudioContext || window.webkitAudioContext; if (!S.soundCtx) S.soundCtx = new AC(); const ctx = S.soundCtx, osc = ctx.createOscillator(), gain = ctx.createGain();
    osc.type = type; osc.frequency.value = freq; gain.gain.setValueAtTime(.0001, ctx.currentTime); gain.gain.exponentialRampToValueAtTime(.16, ctx.currentTime + .015); gain.gain.exponentialRampToValueAtTime(.0001, ctx.currentTime + duration); osc.connect(gain).connect(ctx.destination); osc.start(); osc.stop(ctx.currentTime + duration + .03);
  } catch (_) {}
}
function notice(text) { const el = $('#deskNotice'); el.textContent = text; el.classList.add('show'); clearTimeout(S.noticeTimer); S.noticeTimer = setTimeout(() => el.classList.remove('show'), 2400); }
function interactionDown(x, y) {
  if (has('tree') && Math.abs(x - S.tree.x) < 190 && y > S.tree.y - 300 && y < S.tree.y + 40) { S.treeDrag = { dx: x - S.tree.x, dy: y - S.tree.y, startX: x, startY: y, moved: false }; return; }
  if (has('piano')) { const r = pianoRect(); if (x >= r.x && x <= r.x + r.w && y >= r.y && y <= r.y + r.h) { const i = Math.floor((x-r.x)/(r.w/14)); S.keyFlash['p'+i] = performance.now()/1000; playTone(261.63 * Math.pow(2,i/12), .65, 'triangle'); return; } }
  if (has('guzheng')) { const r = guzhengRect(); if (x >= r.x && x <= r.x+r.w && y >= r.y && y <= r.y+r.h) { const i = Math.max(0,Math.min(12,Math.floor((y-r.y-8)/7.4))); playTone(220 * Math.pow(2,[0,2,4,7,9,12,14,16,19,21,24,26,28][i]/12), 1.2, 'sine'); return; } }
  if (has('music_box') && Math.hypot(x-W/2,y-H*.7) < 110) { const notes=[523.25,659.25,783.99,659.25,587.33,698.46]; notes.forEach((n,i)=>setTimeout(()=>playTone(n,.8,'sine'),i*170)); return; }
  if (has('koi') && y > H*.55) { S.food.push({x,y,life:8}); notice('已投食，锦鲤正在聚来'); }
  if (has('fishing') && y > H*.58) { S.cast={x,y}; const w=(S.state.weather||{}).condition||'', h=new Date().getHours(); const bonus=/雨|雪/.test(w)?.12:0, night=h>=18||h<6?.08:0; notice('浮漂已入水，等待鱼儿上钩'); setTimeout(()=>{ if(Math.random()<.62+bonus+night) notice(['钓到一尾小锦鲤','钓到一条银色小鱼','钓到一尾金色鲤鱼'][Math.floor(Math.random()*3)]); else notice('鱼儿游走了，再试一次'); S.cast=null; },1800+Math.random()*2200); }
  if (has('water_ripple')) S.ripples.push({x,y,life:0,max:1});
}
let cardDrag = null;
document.addEventListener('pointerdown', (e) => {
  if (e.button !== 0) return;
  const widget = e.target.closest('.widget');
  if (widget) {
    if (e.target.closest('textarea,input,button,.todo-item,.folder-item')) return;
    const r = widget.getBoundingClientRect(); cardDrag = { el: widget, id: widget.dataset.card, dx: e.clientX-r.left, dy: e.clientY-r.top, scale: S.cfg.cards.scale||1, left: r.left, top: r.top };
    widget.setPointerCapture(e.pointerId); return;
  }
  interactionDown(e.clientX,e.clientY);
}, true);
document.addEventListener('pointermove', (e) => {
  S.mouse={x:e.clientX,y:e.clientY};
  if (cardDrag) { const d=cardDrag; d.left=Math.max(0,Math.min(W-80,e.clientX-d.dx)); d.top=Math.max(0,Math.min(H-40,e.clientY-d.dy)); d.el.style.left=d.left+'px'; d.el.style.top=d.top+'px'; d.el.style.right='auto'; d.el.style.bottom='auto'; d.el.style.translate='none'; }
  if (S.treeDrag) { const d=S.treeDrag; S.tree.x=e.clientX-d.dx; S.tree.y=e.clientY-d.dy; if(Math.hypot(e.clientX-d.startX,e.clientY-d.startY)>5)d.moved=true; }
  if (S.cfg && has('light_paint')) { S.trail.push({x:e.clientX,y:e.clientY,life:1}); if(S.trail.length>90)S.trail.shift(); }
  eraseMist(e.clientX,e.clientY);
});
document.addEventListener('pointerup', () => {
  if(cardDrag){send('card_move',{card:cardDrag.id,x:cardDrag.left/W*100,y:cardDrag.top/H*100});cardDrag=null;}
  if(S.treeDrag){if(!S.treeDrag.moved)S.tree.exploded=!S.tree.exploded;S.treeDrag=null;}
});
document.addEventListener('click', (e) => {
  const todo=e.target.closest('[data-todo]'); if(todo){const lines=(S.cfg.cards.todo_text||'').split(/\r?\n/).filter(x=>x.trim()),i=Number(todo.dataset.todo); if(/^\[x\]/i.test(lines[i]))lines[i]=lines[i].replace(/^\[x\]\s*/i,'');else lines[i]='[x] '+lines[i];send('set',{path:'cards.todo_text',value:lines.join('\n')});return;}
  const folder=e.target.closest('[data-folder]');if(folder)send('folder_launch',{path:folder.dataset.folder});
});
document.addEventListener('change',(e)=>{if(e.target.dataset.field)send('set',{path:e.target.dataset.field,value:e.target.value});});
document.addEventListener('keydown',(e)=>{if(e.key==='Escape')$('#ctx').classList.add('hidden');if(!S.cfg||e.target.matches('textarea,input'))return;if(has('piano')&&/^[0-9]$/.test(e.key)){const i=(Number(e.key)+9)%10;S.keyFlash['p'+i]=performance.now()/1000;playTone(261.63*Math.pow(2,i/12),.6,'triangle');}});
const ctx=$('#ctx');
addEventListener('contextmenu',(e)=>{if(e.target.matches('textarea,input'))return;e.preventDefault();ctx.classList.remove('hidden');ctx.style.left=Math.min(e.clientX,W-205)+'px';ctx.style.top=Math.min(e.clientY,H-230)+'px';});
addEventListener('click',(e)=>{if(!e.target.closest('#ctx'))ctx.classList.add('hidden');});
ctx.addEventListener('click',(e)=>{const item=e.target.closest('.ctx-item');if(!item)return;const cmd=item.dataset.cmd;ctx.classList.add('hidden');if(cmd==='refresh')send('layer_context',{value:'refresh'});else if(cmd==='open')send('open_main');else if(cmd==='wallpaper')send('open_main',{page:'wallpaper'});else if(cmd==='weather'){send('weather_refresh');notice('正在更新真实天气');}else if(cmd==='quit')send('layer_context',{value:'quit'});});
const HEAVY_EFFECTS = ['music_aurora', 'tree', 'piano', 'guzheng', 'music_box', 'rhythm', 'light_paint', 'kite', 'koi', 'fishing', 'water_ripple', 'vortex', 'mist', 'dust', 'thunder'];
const INTERACTIVE_EFFECTS = ['tree', 'piano', 'guzheng', 'music_box', 'rhythm', 'light_paint', 'kite', 'koi', 'fishing', 'water_ripple', 'vortex', 'mist', 'thunder'];
const AMBIENT_EFFECTS = ['cloud', 'fog', 'frost'];
function canvasMode() {
  if (!S.cfg) return 0;
  if (S.particles.length || S.ripples.length || S.customFns.length || S.cfg.effects.audio || audioLayer() || S.active.some((id) => HEAVY_EFFECTS.includes(id))) return 2;
  if (S.active.some((id) => AMBIENT_EFFECTS.includes(id))) return 1;
  return 0;
}
// 壁纸动态背景改用 10 FPS 的变量驱动，避免全屏 CSS 动画在软件合成环境下每帧占用大量 CPU/GPU
function animateWall(now) {
  const w = S.cfg.wallpaper, kind = w.kind === 'anim' ? w.value : '';
  if (!kind) return;
  const speed = Math.max(.1, w.speed || 1), t = now / 1000, st = document.body.style;
  if (kind === 'aurora' || kind === 'sakura') {
    const beforePeriod = kind === 'sakura' ? 28 : 22;
    const p = .5 - .5 * Math.cos(t / (beforePeriod / speed) * Math.PI);
    st.setProperty('--aur-x', (-2 + 5 * p).toFixed(2) + '%');
    st.setProperty('--aur-y', (-1 + 3 * p).toFixed(2) + '%');
    st.setProperty('--aur-s', (1 + .08 * p).toFixed(3));
    const q = .5 - .5 * Math.cos(t / (28 / speed) * Math.PI);
    st.setProperty('--aur2-x', (2 - 5 * q).toFixed(2) + '%');
    st.setProperty('--aur2-y', (2 - 4 * q).toFixed(2) + '%');
    st.setProperty('--aur2-s', (1.04 - .04 * q).toFixed(3));
  } else if (kind === 'starfield') {
    const f = ((t * speed / 90) % 1) * 520;
    st.setProperty('--star-pos', `0 ${f.toFixed(1)}px,0 ${(f * 430 / 520).toFixed(1)}px,0 ${(f * 600 / 520).toFixed(1)}px,0 ${(f * 380 / 520).toFixed(1)}px,0 ${(f * 700 / 520).toFixed(1)}px`);
  } else if (kind === 'flow') {
    const p = .5 - .5 * Math.cos((t * speed / 24) % 1 * Math.PI * 2);
    st.setProperty('--flow-pos', (p * 100).toFixed(2) + '% 50%');
  }
}
let lastDraw = 0, wallAnimLast = 0, canvasesHidden = false, fpsFrames = 0, fpsSentAt = performance.now(), loopTimer = 0;
function scheduleLoop(delay) {
  clearTimeout(loopTimer);
  loopTimer = setTimeout(() => loop(performance.now()), delay);
}
function wakeLoop() {
  if (!loopTimer) return;
  scheduleLoop(0);
}
function loop(now) {
  loopTimer = 0;
  if (!S.cfg) { scheduleLoop(150); return; }
  if (now - wallAnimLast >= 100) { wallAnimLast = now; animateWall(now); }
  if (S.paused) {
    if (now - fpsSentAt >= 2000) { send('layer_fps', { value: 0 }); fpsFrames = 0; fpsSentAt = now; }
    scheduleLoop(400);
    return;
  }
  const mode = canvasMode();
  const interactive = !!(S.customFns.length || S.cfg.effects.audio || audioLayer() || S.active.some((id) => INTERACTIVE_EFFECTS.includes(id)));
  // 交互动画 25 FPS / 0.75x 画布；氛围粒子 20 FPS / 0.5x；云雾霜 15 FPS / 0.5x；空闲 10 FPS 仅更新壁纸并隐藏全屏画布
  const interval = mode === 2 ? (interactive ? 40 : 50) : mode === 1 ? 66 : 100;
  const elapsed = now - lastDraw;
  if (elapsed < interval - 4) { scheduleLoop(interval - elapsed); return; }
  const dt = Math.min(.1, elapsed / 1000 || .016);
  lastDraw = now;
  if (mode === 0) {
    if (!canvasesHidden) {
      fxc.clearRect(0, 0, W, H); mctx.clearRect(0, 0, W, H);
      fx.style.display = 'none'; mist.style.display = 'none';
      canvasesHidden = true;
    }
    drawAudio();
    if (now - fpsSentAt >= 2000) { send('layer_fps', { value: 2 }); fpsFrames = 0; fpsSentAt = now; }
    scheduleLoop(100);
    return;
  }
  setCanvasScale(interactive ? .75 : .5);
  if (canvasesHidden) { fx.style.display = ''; mist.style.display = ''; canvasesHidden = false; }
  const seconds = now / 1000;
  fxc.clearRect(0, 0, W, H); drawBackAtmosphere(seconds); updateParticles(dt); drawParticles(); drawFrontAtmosphere(seconds, dt);
  if (has('music_aurora')) drawMusicAurora(seconds);
  if (has('tree')) drawTree(seconds, dt);
  if (has('piano')) drawPiano(seconds);
  if (has('guzheng')) drawGuzheng();
  if (has('music_box')) drawMusicBox(seconds);
  if (has('rhythm')) drawRhythm(seconds);
  if (has('light_paint')) drawTrail(dt);
  if (has('kite')) drawKite(dt);
  if (has('koi')) drawKoi(dt, seconds);
  if (has('fishing')) drawFishing(seconds);
  updateRippleLayers(seconds); drawRipples(dt); updateMist(); drawAudio();
  for (let ci = S.customFns.length - 1; ci >= 0; ci--) {
    try { S.customFns[ci].fn(fxc, W, H, seconds, dt, audioLevel(), S.audio, S.mouse, { cfg: S.cfg, active: S.active }); }
    catch (err) { console.warn('自定义特效运行失败', S.customFns[ci].name, err); S.customFns.splice(ci, 1); }
  }
  fpsFrames++;
  if (now - fpsSentAt >= 2000) { send('layer_fps', { value: Math.round(fpsFrames * 1000 / (now - fpsSentAt)) }); fpsFrames = 0; fpsSentAt = now; }
  scheduleLoop(mode === 2 ? (interactive ? 40 : 50) : 66);
}
resize();setInterval(()=>{updateClock();updateCountdown();},1000);scheduleLoop(0);send('ready');
