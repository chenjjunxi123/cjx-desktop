/* CJX desktop 桌面层 */
const S = {
  cfg: null,
  state: null,
  particles: [],
  fxKind: '',
  audio: new Array(32).fill(0),
  currentLyrics: [],
  lyricIndex: -1,
  musicTrack: '',
  audioCtxReady: false,
};

const $ = (s) => document.querySelector(s);
const fx = $('#fx');
const fxc = fx.getContext('2d');
const audioCanvas = $('#audio');
const actx = audioCanvas.getContext('2d');
let W = innerWidth, H = innerHeight;

function resize() {
  W = innerWidth; H = innerHeight;
  const dpr = Math.min(2, devicePixelRatio || 1);
  fx.width = W * dpr; fx.height = H * dpr;
  fx.style.width = W + 'px'; fx.style.height = H + 'px';
  fxc.setTransform(dpr, 0, 0, dpr, 0, 0);
  audioCanvas.width = audioCanvas.clientWidth * dpr;
  audioCanvas.height = audioCanvas.clientHeight * dpr;
  actx.setTransform(dpr, 0, 0, dpr, 0, 0);
}
addEventListener('resize', resize);

function send(action, extra) {
  try { window.ipc.postMessage(JSON.stringify(Object.assign({ action }, extra || {}))); } catch (e) {}
}

const EFFECT_DEFS = {
  snow: { count: 140, speed: 1, size: 1, color: '#ffffff' },
  rain: { count: 180, speed: 1.5, size: 1, color: '#a8d8ff' },
  star: { count: 100, speed: 0.5, size: 1, color: '#ffe9a8' },
  sakura: { count: 60, speed: 0.8, size: 1, color: '#ffb7d5' },
  firefly: { count: 50, speed: 0.7, size: 1, color: '#c8ff8a' },
};

window.CJX = window.CJX || {};
CJX.onState = function (state) {
  S.state = state;
  S.cfg = state.config;
  applyWallpaper();
  applyEffects();
  applyCards();
  applyAudio();
  document.getElementById('music').classList.toggle('hidden', !(S.cfg.cards.music && S.cfg.music.track));
  if (!S.cfg.cards.music) {
    const p = document.getElementById('player');
    p.pause();
  }
};

CJX.onAudio = function (bands) {
  S.audio = bands;
  audioCanvas.classList.add('show');
};

CJX.toast = function () {};

/* ---------- 壁纸 ---------- */
function applyWallpaper() {
  const wp = S.cfg.wallpaper;
  const root = $('#wallpaper');
  document.body.dataset.wall = wp.kind === 'anim' ? wp.value : '';
  root.querySelectorAll('video').forEach((v) => { v.pause(); v.remove(); });
  const img = root.querySelector('.wp-img');
  img.style.backgroundImage = '';
  img.classList.remove('show');
  if (wp.kind === 'image' && S.state.wallpaperUrl) {
    img.style.backgroundImage = `url('${S.state.wallpaperUrl}')`;
    requestAnimationFrame(() => img.classList.add('show'));
  } else if (wp.kind === 'video' && S.state.wallpaperUrl) {
    const video = document.createElement('video');
    video.src = S.state.wallpaperUrl;
    video.muted = true;
    video.loop = true;
    video.autoplay = true;
    video.playsInline = true;
    video.oncanplay = () => { video.classList.add('show'); video.play().catch(() => {}); };
    root.appendChild(video);
  }
}

/* ---------- 特效粒子 ---------- */
function opt(effect) {
  const base = EFFECT_DEFS[effect] || { count: 100, speed: 1, size: 1, color: '#fff' };
  return Object.assign({}, base, (S.cfg.effects.opts || {})[effect] || {});
}

function applyEffects() {
  const active = (S.cfg.effects.active || []).slice().sort();
  const key = active.join(',');
  if (key !== S.fxKind) {
    S.fxKind = key;
    S.particles = [];
    active.forEach((kind) => {
      const o = opt(kind);
      for (let i = 0; i < o.count; i++) S.particles.push(makeParticle(kind, o, true));
    });
  }
  // 参数变化时同步速度 / 颜色 / 尺寸
  S.particles.forEach((p) => {
    const o = opt(p.kind);
    p.color = o.color;
    p.sizeScale = o.size;
    p.speedScale = o.speed;
  });
}

function makeParticle(kind, o, spreadY) {
  const p = {
    kind, color: o.color, sizeScale: o.size, speedScale: o.speed,
    x: Math.random() * W, y: spreadY ? Math.random() * H : -20,
    r: 1, vx: 0, vy: 0, rot: Math.random() * Math.PI * 2, vr: 0, phase: Math.random() * Math.PI * 2,
    alpha: 1,
  };
  if (kind === 'snow') {
    p.r = (1.4 + Math.random() * 2.6) * o.size;
    p.vy = (14 + Math.random() * 26) * o.speed;
    p.vx = (Math.random() - 0.5) * 16 * o.speed;
  } else if (kind === 'rain') {
    p.r = 0.8 + Math.random() * 1.2;
    p.vy = (320 + Math.random() * 260) * o.speed;
    p.vx = -70 * o.speed;
    p.len = (10 + Math.random() * 16) * o.size;
  } else if (kind === 'star') {
    p.r = (0.6 + Math.random() * 1.8) * o.size;
    p.vx = (Math.random() - 0.5) * 4 * o.speed;
    p.vy = -2 * o.speed;
  } else if (kind === 'sakura') {
    p.r = (3 + Math.random() * 3.5) * o.size;
    p.vy = (18 + Math.random() * 22) * o.speed;
    p.vx = (Math.random() - 0.5) * 30 * o.speed;
    p.vr = (Math.random() - 0.5) * 2.4;
  } else if (kind === 'firefly') {
    p.r = (1.2 + Math.random() * 2) * o.size;
    p.vx = (Math.random() - 0.5) * 22 * o.speed;
    p.vy = (Math.random() - 0.5) * 16 * o.speed;
    p.alpha = 0.2 + Math.random() * 0.6;
  }
  return p;
}

function updateParticles(dt) {
  const rain = [];
  for (const p of S.particles) {
    p.phase += dt * 1.4;
    if (p.kind === 'snow') {
      p.x += (p.vx + Math.sin(p.phase * 0.8) * 12) * dt;
      p.y += p.vy * dt;
      if (p.y > H + 10) { p.y = -10; p.x = Math.random() * W; }
      if (p.x < -10) p.x = W + 10; if (p.x > W + 10) p.x = -10;
    } else if (p.kind === 'rain') {
      p.x += p.vx * dt; p.y += p.vy * dt;
      if (p.y > H + 20 || p.x < -20) { p.y = -20 - Math.random() * 100; p.x = Math.random() * (W + 100); }
    } else if (p.kind === 'star') {
      p.x += p.vx * dt; p.y += p.vy * dt;
      if (p.y < -10) { p.y = H + 10; p.x = Math.random() * W; }
      if (p.x < -10) p.x = W + 10; if (p.x > W + 10) p.x = -10;
    } else if (p.kind === 'sakura') {
      p.x += (p.vx + Math.sin(p.phase) * 22) * dt;
      p.y += p.vy * dt;
      p.rot += p.vr * dt;
      if (p.y > H + 20) { p.y = -20; p.x = Math.random() * W; }
      if (p.x < -20) p.x = W + 20; if (p.x > W + 20) p.x = -20;
    } else if (p.kind === 'firefly') {
      p.x += (p.vx + Math.sin(p.phase * 0.7) * 8) * dt;
      p.y += (p.vy + Math.cos(p.phase * 0.5) * 8) * dt;
      if (p.x < -20) p.x = W + 20; if (p.x > W + 20) p.x = -20;
      if (p.y < -20) p.y = H + 20; if (p.y > H + 20) p.y = -20;
      p.alpha = 0.25 + Math.abs(Math.sin(p.phase * 0.8)) * 0.6;
    }
  }
  // 音频律动粒子：音频开启时让雪花/星尘随节拍呼吸
  if (S.cfg.effects.audio && S.audio.length) {
    const level = S.audio.reduce((a, b) => a + b, 0) / S.audio.length;
    rain.push(level);
  }
  return rain[0] || 0;
}

function drawParticles(level) {
  fxc.clearRect(0, 0, W, H);
  for (const p of S.particles) {
    fxc.save();
    if (p.kind === 'snow') {
      fxc.globalAlpha = 0.72;
      fxc.fillStyle = p.color;
      fxc.beginPath();
      fxc.arc(p.x, p.y, p.r * (1 + level * 0.7), 0, Math.PI * 2);
      fxc.fill();
    } else if (p.kind === 'rain') {
      fxc.globalAlpha = 0.42;
      fxc.strokeStyle = p.color;
      fxc.lineWidth = p.r;
      fxc.beginPath();
      fxc.moveTo(p.x, p.y);
      fxc.lineTo(p.x - p.len * 0.28, p.y + p.len);
      fxc.stroke();
    } else if (p.kind === 'star') {
      fxc.globalAlpha = 0.35 + Math.abs(Math.sin(p.phase)) * 0.65;
      fxc.fillStyle = p.color;
      fxc.shadowColor = p.color;
      fxc.shadowBlur = 8;
      fxc.beginPath();
      fxc.arc(p.x, p.y, p.r * (1 + level), 0, Math.PI * 2);
      fxc.fill();
    } else if (p.kind === 'sakura') {
      fxc.translate(p.x, p.y);
      fxc.rotate(p.rot);
      fxc.globalAlpha = 0.8;
      fxc.fillStyle = p.color;
      fxc.beginPath();
      fxc.ellipse(0, 0, p.r, p.r * 0.62, 0, 0, Math.PI * 2);
      fxc.fill();
    } else if (p.kind === 'firefly') {
      fxc.globalAlpha = p.alpha;
      fxc.fillStyle = p.color;
      fxc.shadowColor = p.color;
      fxc.shadowBlur = 16;
      fxc.beginPath();
      fxc.arc(p.x, p.y, p.r, 0, Math.PI * 2);
      fxc.fill();
    }
    fxc.restore();
  }
}

function drawAudio() {
  const w = audioCanvas.clientWidth, h = audioCanvas.clientHeight;
  actx.clearRect(0, 0, w, h);
  if (!S.cfg.effects.audio) {
    audioCanvas.classList.remove('show');
    return;
  }
  audioCanvas.classList.add('show');
  const n = 32, gap = 4, bw = Math.max(2, (w - gap * (n - 1)) / n);
  for (let i = 0; i < n; i++) {
    const v = Math.max(0.02, S.audio[i] || 0);
    const bh = Math.pow(v, 1.35) * (h - 6);
    const x = i * (bw + gap);
    const grad = actx.createLinearGradient(0, h - bh, 0, h);
    grad.addColorStop(0, 'rgba(255,122,158,.95)');
    grad.addColorStop(0.55, 'rgba(199,125,255,.75)');
    grad.addColorStop(1, 'rgba(120,80,220,.18)');
    actx.fillStyle = grad;
    actx.beginPath();
    actx.roundRect(x, h - bh, bw, bh, 3);
    actx.fill();
  }
  // 缓慢回落
  for (let i = 0; i < S.audio.length; i++) S.audio[i] *= 0.92;
}

/* ---------- 卡片 ---------- */
function pad(n) { return String(n).padStart(2, '0'); }
function updateClock() {
  if (!S.cfg || !S.cfg.cards.clock) return;
  const now = new Date();
  let h = now.getHours();
  const m = now.getMinutes();
  let suffix = '';
  if (!S.cfg.cards.clock24) {
    suffix = h < 12 ? ' AM' : ' PM';
    h = h % 12 || 12;
  }
  $('#clockTime').textContent = pad(h) + ':' + pad(m) + suffix;
  const week = ['星期日', '星期一', '星期二', '星期三', '星期四', '星期五', '星期六'][now.getDay()];
  $('#clockDate').textContent = `${now.getFullYear()} 年 ${now.getMonth() + 1} 月 ${now.getDate()} 日 · ${week}`;
}

function buildCalendar() {
  const el = $('#calendar');
  if (!S.cfg || !S.cfg.cards.calendar) { el.classList.add('hidden'); return; }
  el.classList.remove('hidden');
  const now = new Date();
  const year = now.getFullYear(), month = now.getMonth();
  $('#calMonth').textContent = `${year} 年 ${month + 1} 月`;
  const first = new Date(year, month, 1);
  const start = (first.getDay() + 6) % 7; // 周一为一周开始
  const days = new Date(year, month + 1, 0).getDate();
  const prevDays = new Date(year, month, 0).getDate();
  const cells = [];
  for (let i = start - 1; i >= 0; i--) cells.push(`<div class="cal-day dim">${prevDays - i}</div>`);
  for (let d = 1; d <= days; d++) {
    const today = d === now.getDate();
    cells.push(`<div class="cal-day ${today ? 'today' : ''}">${d}</div>`);
  }
  let next = 1;
  while (cells.length % 7 !== 0 || cells.length < 35) cells.push(`<div class="cal-day dim">${next++}</div>`);
  $('#calGrid').innerHTML = cells.join('');
}

function applyCards() {
  const c = S.cfg.cards;
  $('#clock').classList.toggle('hidden', !c.clock);
  buildCalendar();
  updateClock();
}

/* ---------- 音乐 ---------- */
function parseLrc(text) {
  const lines = [];
  text.split(/\r?\n/).forEach((raw) => {
    const m = raw.match(/\[(\d{1,2}):(\d{1,2})(?:[.:](\d{1,3}))?\]\s*(.*)/);
    if (m) {
      const t = Number(m[1]) * 60 + Number(m[2]) + (m[3] ? Number('0.' + m[3]) : 0);
      if (m[4].trim()) lines.push({ t, text: m[4].trim() });
    }
  });
  return lines.sort((a, b) => a.t - b.t);
}

function applyAudio() {
  const p = $('#player');
  const m = S.cfg.music;
  const title = m.title || (m.track ? m.track.replace(/\.[^.]+$/, '') : '未选择音乐');
  $('#muTitle').textContent = title;
  S.currentLyrics = S.state.lyricsText ? parseLrc(S.state.lyricsText) : [];
  S.lyricIndex = -1;
  if (S.state.musicUrl) {
    if (S.musicTrack !== S.state.musicUrl) {
      S.musicTrack = S.state.musicUrl;
      p.src = S.state.musicUrl;
      p.volume = 0.9;
      p.play().catch(() => {});
    }
  } else {
    S.musicTrack = '';
    p.removeAttribute('src');
    p.pause();
  }
  $('#muLyric').textContent = S.currentLyrics.length ? '♪ 歌词已载入' : (m.track ? '暂无歌词' : '在「桌面特效」中添加音乐与歌词');
}

$('#muPlay').addEventListener('click', (e) => {
  e.stopPropagation();
  const p = $('#player');
  if (p.paused) p.play().catch(() => {}); else p.pause();
});

setInterval(() => {
  const p = $('#player');
  $('#muPlay').textContent = p.paused ? '▶' : '❚❚';
  if (p.duration > 0) {
    $('#muProgress').style.width = (p.currentTime / p.duration * 100) + '%';
  }
  if (S.currentLyrics.length) {
    let idx = -1;
    for (let i = 0; i < S.currentLyrics.length; i++) {
      if (S.currentLyrics[i].t <= p.currentTime + 0.15) idx = i; else break;
    }
    if (idx !== S.lyricIndex && idx >= 0) {
      S.lyricIndex = idx;
      $('#muLyric').textContent = S.currentLyrics[idx].text;
    }
  }
}, 300);

/* ---------- 右键菜单 ---------- */
const ctx = $('#ctx');
addEventListener('contextmenu', (e) => {
  e.preventDefault();
  ctx.classList.remove('hidden');
  const w = 200, h = 200;
  ctx.style.left = Math.min(e.clientX, W - w) + 'px';
  ctx.style.top = Math.min(e.clientY, H - h) + 'px';
});
addEventListener('click', () => ctx.classList.add('hidden'));
$('#ctx').addEventListener('click', (e) => {
  const item = e.target.closest('.ctx-item');
  if (!item) return;
  const cmd = item.dataset.cmd;
  ctx.classList.add('hidden');
  if (cmd === 'refresh') send('layer_context', { value: 'refresh' });
  else if (cmd === 'open') send('open_main');
  else if (cmd === 'wallpaper') send('open_main', { page: 'wallpaper' });
  else if (cmd === 'quit') send('layer_context', { value: 'quit' });
});
addEventListener('keydown', (e) => { if (e.key === 'Escape') ctx.classList.add('hidden'); });

/* ---------- 主循环 / FPS ---------- */
let last = performance.now();
let frames = 0, fpsTime = 0;

function loop(now) {
  const dt = Math.min(0.05, (now - last) / 1000);
  last = now;
  if (S.cfg) {
    const level = updateParticles(dt);
    drawParticles(level);
    drawAudio();
    frames++;
    fpsTime += dt;
    if (fpsTime >= 2) {
      send('layer_fps', { value: Math.round(frames / fpsTime) });
      frames = 0; fpsTime = 0;
    }
  }
  requestAnimationFrame(loop);
}

resize();
setInterval(updateClock, 1000);
buildCalendar();
requestAnimationFrame(loop);
send('ready');
