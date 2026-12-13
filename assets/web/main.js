/* CJX desktop 主界面逻辑 */
const CJX = {
  state: null,
  page: 'effects',
  effectSel: 'snow',
  history: { cpu: [], ram: [], gpu: [], fps: [] },
  cursorHotspot: { x: 0.12, y: 0.12 },
  schemePreviews: [],
};

const NAV = [
  { id: 'effects', name: '特效', icon: '<path d="M12 3v3M12 18v3M3 12h3M18 12h3M5.6 5.6l2.1 2.1M16.3 16.3l2.1 2.1M18.4 5.6l-2.1 2.1M7.7 16.3l-2.1 2.1"/><circle cx="12" cy="12" r="3.2"/>' },
  { id: 'workshop', name: '创意工坊', icon: '<path d="M4 20h16"/><path d="M6 20V9l6-4 6 4v11"/><path d="M10 20v-5h4v5"/>' },
  { id: 'wallpaper', name: '壁纸', icon: '<rect x="3" y="4" width="18" height="16" rx="3"/><circle cx="8.5" cy="9.5" r="1.6"/><path d="m5 18 5-5 3.5 3.5L17 13l3 3"/>' },
  { id: 'cursor', name: '指针', icon: '<path d="M5 3l14 9-6.2 1.4 3.2 6.6-3 1.4-3.2-6.7L5 21z"/>' },
  { id: 'dock', name: 'Dock 栏', icon: '<rect x="3" y="14" width="18" height="7" rx="2"/><rect x="6" y="6" width="4" height="4" rx="1"/><rect x="12" y="3" width="4" height="4" rx="1"/><rect x="17" y="6" width="4" height="4" rx="1"/>' },
  { id: 'appearance', name: '系统外观', icon: '<circle cx="12" cy="12" r="4"/><path d="M12 2v3M12 19v3M2 12h3M19 12h3M4.9 4.9l2.1 2.1M17 17l2.1 2.1M19.1 4.9 17 7M7 17l-2.1 2.1"/>' },
];

const NAV_FOOT = [
  { id: 'progress', name: '进度', icon: '<circle cx="12" cy="12" r="8.5"/><path d="M12 7.5V12l3 2"/>' },
  { id: 'settings', name: '设置', icon: '<circle cx="12" cy="12" r="3"/><path d="M19 12a7 7 0 0 0-.1-1.2l2-1.5-2-3.4-2.3 1a7 7 0 0 0-2-1.2L14.2 3h-4l-.4 2.6a7 7 0 0 0-2 1.2l-2.3-1-2 3.4 2 1.5A7 7 0 0 0 5 12c0 .4 0 .8.1 1.2l-2 1.5 2 3.4 2.3-1a7 7 0 0 0 2 1.2l.4 2.6h4l.4-2.6a7 7 0 0 0 2-1.2l2.3 1 2-3.4-2-1.5c.1-.4.1-.8.1-1.2z"/>' },
];

const PAGE_META = {
  effects: { title: '特效', desc: '雪花、雨夜、星尘、樱花、萤火与音频律动，可任意叠加，实时同步到桌面层。' },
  workshop: { title: '创意工坊', desc: '精选的桌面主题组合，一键套用壁纸、特效与卡片配色。' },
  wallpaper: { title: '壁纸', desc: '内置动态壁纸与静态壁纸，也支持导入本地图片与视频，一键切换。' },
  cursor: { title: '指针', desc: '内置指针方案，也可以用自己的图片生成指针，随时恢复系统默认。' },
  dock: { title: 'Dock 栏', desc: '把常用应用放进 Dock，支持位置、图标大小、放大倍率与自动隐藏。' },
  appearance: { title: '系统外观', desc: '深色模式、透明效果、桌面图标与任务栏设置，一键同步到系统。' },
  progress: { title: '进度', desc: '桌面美化完成度、资源占用与运行状态，全部集中在这里。' },
  settings: { title: '设置', desc: '开机自启、主题包导入导出、恢复默认与关于信息。' },
};

const EFFECTS = [
  { id: 'snow', name: '雪花飘落', icon: '❄', desc: '轻盈雪花随微风缓缓落下', def: { count: 140, speed: 1, size: 1, color: '#ffffff' }, tags: ['冬季', '轻量'] },
  { id: 'rain', name: '雨夜', icon: '🌧', desc: '斜风雨丝，适合深色壁纸', def: { count: 180, speed: 1.5, size: 1, color: '#a8d8ff' }, tags: ['氛围', '动态'] },
  { id: 'star', name: '星尘闪烁', icon: '✨', desc: '缓慢漂浮的微光星尘', def: { count: 100, speed: 0.5, size: 1, color: '#ffe9a8' }, tags: ['静谧', 'GPU'] },
  { id: 'sakura', name: '樱花飘落', icon: '🌸', desc: '花瓣旋转飘落，柔和浪漫', def: { count: 60, speed: 0.8, size: 1, color: '#ffb7d5' }, tags: ['唯美', '动态'] },
  { id: 'firefly', name: '萤火流光', icon: '🪄', desc: '缓慢游走的荧光光点', def: { count: 50, speed: 0.7, size: 1, color: '#c8ff8a' }, tags: ['梦幻', '轻量'] },
];

const ANIM_WALLPAPERS = [
  { id: 'aurora', name: '极光流', cls: 'anim-aurora-bg', desc: '流动的极光渐变' },
  { id: 'starfield', name: '星空', cls: 'anim-stars-bg', desc: '深空星点闪烁' },
  { id: 'flow', name: '流光', cls: 'anim-flow-bg', desc: '缓慢流动的渐变' },
  { id: 'sakura', name: '樱花夜', cls: 'anim-sakura-bg', desc: '夜色与花影' },
];

const CURSOR_SCHEMES = [
  { id: 'cjx-neon', name: 'CJX 霓虹', desc: '粉紫描边 · 自带辉光', theme: { fill: '#ffffff', stroke: '#2a0f2e', accent: '#ff3d71', glow: true } },
  { id: 'cjx-minimal', name: 'CJX 极简', desc: '纯白填充 · 深色描边', theme: { fill: '#ffffff', stroke: '#111111', accent: '#ffffff', glow: false } },
  { id: 'cjx-glass', name: 'CJX 玻璃', desc: '冰蓝半透明质感', theme: { fill: '#dff1ff', stroke: '#0c2b4a', accent: '#7fd4ff', glow: true } },
];

const CURSOR_KINDS = ['Arrow', 'Help', 'AppStarting', 'Wait', 'Crosshair', 'IBeam', 'NWPen', 'No', 'SizeNS', 'SizeWE', 'SizeNWSE', 'SizeNESW', 'SizeAll', 'UpArrow', 'Hand', 'Pin', 'Person'];
const CURSOR_HOTSPOTS = {
  Arrow: [8, 4], Help: [8, 4], AppStarting: [8, 4], Wait: [32, 32], Crosshair: [32, 32],
  IBeam: [32, 32], NWPen: [12, 52], No: [32, 32], SizeNS: [32, 32], SizeWE: [32, 32],
  SizeNWSE: [32, 32], SizeNESW: [32, 32], SizeAll: [32, 32], UpArrow: [32, 8],
  Hand: [30, 18], Pin: [32, 56], Person: [32, 12],
};

const WALL_LABELS = {
  'builtin-aurora.jpg': '极光', 'builtin-rose.jpg': '玫瑰雾', 'builtin-ocean.jpg': '深海',
  'builtin-dusk.jpg': '暮色山峦', 'builtin-neon.jpg': '霓虹网格', 'builtin-dawn.jpg': '晨雾',
};
const ANIM_LABELS = { aurora: '极光流', starfield: '星空', flow: '流光', sakura: '樱花夜' };

const $ = (sel) => document.querySelector(sel);
const esc = (s) => String(s == null ? '' : s).replace(/[&<>"']/g, (c) => ({ '&': '&amp;', '<': '&lt;', '>': '&gt;', '"': '&quot;', "'": '&#39;' }[c]));
const pct = (v) => Math.round(v);

CJX.send = function (action, extra) {
  const msg = Object.assign({ action }, extra || {});
  try { window.ipc.postMessage(JSON.stringify(msg)); } catch (e) { console.warn(e); }
};

CJX.onState = function (state) {
  const first = !CJX.state;
  CJX.state = state;
  if (!state) return;
  if (first) {
    renderNav();
    CJX.page = 'effects';
  }
  if (!PAGE_META[CJX.page]) CJX.page = 'effects';
  updateSidebar();
  renderPage();
  const layerStatus = document.getElementById('layerStatus');
  if (layerStatus) {
    layerStatus.textContent = state.layerSupported ? '桌面层运行中 · ' + (state.layerFps || 0) + ' FPS' : '当前系统不支持动态桌面层';
  }
  const version = document.getElementById('version');
  if (version) version.textContent = 'v' + state.version;
};

CJX.onStats = function (stats) {
  if (!CJX.state) return;
  CJX.state.stats = stats;
  const h = CJX.history;
  h.cpu.push(stats.cpu); h.ram.push(stats.ram); h.gpu.push(stats.gpu); h.fps.push(stats.fps);
  Object.keys(h).forEach((k) => { if (h[k].length > 60) h[k].shift(); });
  if (CJX.page === 'progress') updateStats();
  const layerStatus = document.getElementById('layerStatus');
  if (layerStatus && CJX.state.layerSupported) layerStatus.textContent = '桌面层运行中 · ' + (stats.fps || 0) + ' FPS';
};

CJX.onAudio = function () {};

CJX.toast = function (msg) {
  const el = $('#toast');
  if (!el) return;
  el.textContent = msg;
  el.classList.add('show');
  clearTimeout(CJX._toastTimer);
  CJX._toastTimer = setTimeout(() => el.classList.remove('show'), 2200);
};

CJX.goto = function (page) {
  if (!PAGE_META[page]) return;
  CJX.page = page;
  updateSidebar();
  renderPage();
  document.querySelector('.content').scrollTop = 0;
};

function navHtml(list) {
  return list.map((n) => `
    <div class="nav-item" data-act="goto" data-page="${n.id}">
      <svg viewBox="0 0 24 24">${n.icon}</svg>
      <span>${n.name}</span>
    </div>`).join('');
}

function renderNav() {
  const nav = $('#nav');
  if (nav) nav.innerHTML = navHtml(NAV);
  const foot = $('#navFoot');
  if (foot) foot.innerHTML = navHtml(NAV_FOOT);
}

function updateSidebar() {
  document.querySelectorAll('.nav-item').forEach((el) => {
    el.classList.toggle('active', el.dataset.page === CJX.page);
  });
  const meta = PAGE_META[CJX.page] || { title: '', desc: '' };
  const title = $('#pageTitle');
  const desc = $('#pageDesc');
  const top = $('#topTitle');
  if (title) title.textContent = meta.title;
  if (desc) desc.textContent = meta.desc;
  if (top) top.textContent = meta.title;
}

function renderPage() {
  const fn = {
    effects: pageEffects, workshop: pageWorkshop, wallpaper: pageWallpaper, cursor: pageCursor,
    dock: pageDock, appearance: pageAppearance, progress: pageProgress, settings: pageSettings,
  }[CJX.page];
  $('#headActions').innerHTML = (headActions()[CJX.page] || '');
  const pageEl = $('#page');
  pageEl.classList.remove('page-enter');
  void pageEl.offsetWidth;
  pageEl.classList.add('page-enter');
  pageEl.innerHTML = fn ? fn() : '';
  afterRender();
}

const headActions = () => ({
  wallpaper: `
    <button class="btn" data-act="pick-wall" data-kind="image"><svg viewBox="0 0 24 24"><path d="M12 5v14M5 12h14"/></svg>导入图片</button>
    <button class="btn" data-act="pick-wall" data-kind="video"><svg viewBox="0 0 24 24"><path d="M12 5v14M5 12h14"/></svg>导入视频</button>`,
  effects: `<button class="btn" data-act="save-preset"><svg viewBox="0 0 24 24"><path d="M5 4h11l3 3v13H5z"/><path d="M8 4v6h8V4M8 20v-6h8v6"/></svg>保存组合</button>`,
  dock: `<button class="btn primary" data-act="dock-add"><svg viewBox="0 0 24 24"><path d="M12 5v14M5 12h14"/></svg>添加应用</button>`,
  cursor: `<button class="btn" data-act="cursor-restore">恢复系统默认</button>`,
  settings: `<button class="btn danger" data-act="quit">退出 CJX desktop</button>`,
  workshop: `<button class="btn ghost" data-act="goto" data-page="effects">自定义特效</button>`,
});

function afterRender() {
  if (CJX.page === 'cursor') {
    document.querySelectorAll('canvas[data-cursor-kind]').forEach((cv) => {
      const scheme = CURSOR_SCHEMES.find((s) => s.id === cv.dataset.scheme) || CURSOR_SCHEMES[0];
      drawCursorPreview(cv, cv.dataset.cursorKind, scheme.theme);
    });
    paintCustomHotspot();
  }
  if (CJX.page === 'progress') updateStats();
  if (CJX.page === 'effects') {
    document.querySelectorAll('.effect-editor').forEach((box) => {
      if (box.dataset.effect !== CJX.effectSel) box.style.display = 'none';
    });
  }
}

/* ---------------- 概览 ---------------- */
function currentWallpaperLabel() {
  const w = CJX.state.config.wallpaper;
  if (w.kind === 'anim') return ANIM_LABELS[w.value] || '动态壁纸';
  if (w.kind === 'video') return '视频壁纸';
  return WALL_LABELS[w.value] || '自定义图片';
}

function cursorSchemeName() {
  const id = CJX.state.config.cursor.scheme;
  if (id === 'custom') return '自定义图片';
  const s = CURSOR_SCHEMES.find((x) => x.id === id);
  return s ? s.name : '系统默认';
}

function pageOverview() {
  const c = CJX.state.config;
  const effectCount = c.effects.active.length + (c.effects.audio ? 1 : 0);
  return `
  <div class="hero">
    <div class="hero-left">
      <div class="hero-badge">★ 完全免费 · 无广告 · 本地运行</div>
      <h2>让桌面<span>焕然一新</span>，<br>只需一个 CJX desktop。</h2>
      <p>动态壁纸、桌面特效、指针美化、Dock 栏，把桌面美化工具的常用能力集中在一起。所有效果都在桌面图标下方运行，不遮挡、不打扰。</p>
      <div class="hero-actions">
        <button class="btn primary" data-act="preset" data-id="neon">一键霓虹夜</button>
        <button class="btn" data-act="preset" data-id="aurora">极光氛围</button>
        <button class="btn ghost" data-act="preset" data-id="minimal">极简桌面</button>
      </div>
    </div>
    <div class="hero-right">
      <div class="hero-orb"><span class="ring"></span><span class="mark">CJX</span></div>
    </div>
  </div>

  <div class="status-grid">
    <div class="status-card"><div class="glow"></div>
      <div class="st-head"><span class="st-name">当前壁纸</span><span class="mini-tag">${c.wallpaper.kind === 'anim' ? '动态' : c.wallpaper.kind === 'video' ? '视频' : '图片'}</span></div>
      <div class="st-val">${esc(currentWallpaperLabel())}</div>
      <div class="st-sub">${CJX.state.layerSupported ? '桌面层渲染中' : '仅静态壁纸'}</div>
    </div>
    <div class="status-card"><div class="glow"></div>
      <div class="st-head"><span class="st-name">桌面特效</span>
        <label class="switch"><input type="checkbox" data-act="effects-master" ${effectCount > 0 ? 'checked' : ''}><span></span></label></div>
      <div class="st-val">${effectCount} 个已启用</div>
      <div class="st-sub">${c.effects.active.map((e) => (EFFECTS.find((x) => x.id === e) || {}).name || e).join(' · ') || '未启用'}</div>
    </div>
    <div class="status-card"><div class="glow"></div>
      <div class="st-head"><span class="st-name">Dock 栏</span>
        <label class="switch"><input type="checkbox" data-act="toggle-dock" ${c.dock.enabled ? 'checked' : ''}><span></span></label></div>
      <div class="st-val">${c.dock.enabled ? '已开启' : '已关闭'}</div>
      <div class="st-sub">${c.dock.apps.length} 个应用 · ${({ bottom: '底部', top: '顶部', left: '左侧', right: '右侧' })[c.dock.position] || '底部'}</div>
    </div>
    <div class="status-card"><div class="glow"></div>
      <div class="st-head"><span class="st-name">指针方案</span><span class="mini-tag">可恢复</span></div>
      <div class="st-val">${esc(cursorSchemeName())}</div>
      <div class="st-sub"><button class="btn small ghost" data-act="goto" data-page="cursor">更换指针</button></div>
    </div>
  </div>

  <div class="section" style="margin-top:20px">
    <div class="section-head"><div><div class="section-title"><span class="dot"></span>快速上手</div>
      <div class="section-sub">三步就能得到视频里的桌面效果</div></div></div>
    <div class="tips">
      <div class="tip-card"><div class="tip-icon"><svg viewBox="0 0 24 24"><path d="M12 3v3M12 18v3M3 12h3M18 12h3"/><circle cx="12" cy="12" r="4"/></svg></div>
        <div><div class="tip-title">1. 选择壁纸</div><div class="tip-desc">在「壁纸」中挑一张动态或静态壁纸，动态壁纸会显示在桌面图标下方。</div></div></div>
      <div class="tip-card"><div class="tip-icon"><svg viewBox="0 0 24 24"><path d="M12 3v18M5 8l7-5 7 5M5 16l7 5 7-5"/></svg></div>
        <div><div class="tip-title">2. 叠加特效</div><div class="tip-desc">在「桌面特效」中开启雪花、星尘等效果，还能开启音频律动跟随系统声音。</div></div></div>
      <div class="tip-card"><div class="tip-icon"><svg viewBox="0 0 24 24"><rect x="3" y="13" width="18" height="8" rx="2"/><path d="M7 13V7a2 2 0 0 1 2-2h6a2 2 0 0 1 2 2v6"/></svg></div>
        <div><div class="tip-title">3. 整理 Dock</div><div class="tip-desc">把常用应用拖进「Dock 栏」，调整大小与位置，随时一键启动。</div></div></div>
      <div class="tip-card"><div class="tip-icon"><svg viewBox="0 0 24 24"><path d="M5 3l14 9-6.2 1.4 3.2 6.6-3 1.4-3.2-6.7L5 21z"/></svg></div>
        <div><div class="tip-title">4. 换上指针</div><div class="tip-desc">「指针」里提供三套方案，也可以导入图片生成专属光标，随时恢复默认。</div></div></div>
    </div>
  </div>`;
}

/* ---------------- 壁纸 ---------------- */
function pageWallpaper() {
  const c = CJX.state.config;
  const wp = c.wallpaper;
  const animCards = ANIM_WALLPAPERS.map((a) => {
    const active = wp.kind === 'anim' && wp.value === a.id;
    return `<div class="wall-card">
      <div class="wall-thumb anim-thumb ${a.cls}">${active ? '<span class="active-tag">使用中</span>' : ''}<span class="tag">动态</span></div>
      <div class="wall-body"><div class="wall-name">${a.name}<span class="kind">${a.desc}</span></div>
        <div class="wall-actions"><button class="btn small primary" data-act="apply-wall" data-kind="anim" data-value="${a.id}">设为动态壁纸</button></div>
      </div></div>`;
  }).join('');

  const list = CJX.state.wallpapers || [];
  const imported = list.map((w) => {
    const active = wp.kind === w.kind && wp.value === w.file;
    const isVideo = w.kind === 'video';
    return `<div class="wall-card">
      <div class="wall-thumb" style="${isVideo ? 'background:linear-gradient(135deg,#241b34,#120d1c);display:flex;align-items:center;justify-content:center;font-size:26px' : `background-image:url('${w.url}')`}">
        ${isVideo ? '🎬' : ''}
        ${active ? '<span class="active-tag">使用中</span>' : ''}
        <span class="tag">${isVideo ? '视频' : w.builtin ? '内置' : '导入'}</span>
      </div>
      <div class="wall-body"><div class="wall-name">${esc(w.name)}<span class="kind">${isVideo ? '视频壁纸' : '图片壁纸'}</span></div>
        <div class="wall-actions">
          <button class="btn small" data-act="apply-wall" data-kind="${w.kind}" data-value="${esc(w.file)}">设为动态壁纸</button>
          ${isVideo ? '' : `<button class="btn small ghost" data-act="sys-wall" data-file="${esc(w.file)}">设为系统壁纸</button>`}
          ${w.builtin ? '' : `<button class="btn small ghost" data-act="del-wall" data-file="${esc(w.file)}">删除</button>`}
        </div>
      </div></div>`;
  }).join('');

  return `
  <div class="section">
    <div class="section-head"><div><div class="section-title"><span class="dot"></span>动态壁纸</div>
      <div class="section-sub">由 CJX 桌面层实时渲染，不占用任务栏、不影响图标点击</div></div>
      <button class="btn small" data-act="pick-wall" data-kind="video">导入视频壁纸</button></div>
    <div class="wall-grid">${animCards}</div>
  </div>
  <div class="section">
    <div class="section-head"><div><div class="section-title"><span class="dot"></span>图片 / 视频壁纸</div>
      <div class="section-sub">内置 ${list.filter((w) => w.builtin).length} 张壁纸，支持导入自己的图片与视频</div></div>
      <button class="btn small" data-act="pick-wall" data-kind="image">导入图片</button></div>
    <div class="wall-grid">${imported || '<div class="empty-state">还没有壁纸，点击右上角导入图片或视频</div>'}</div>
  </div>
  <div class="hint" style="margin-top:6px">提示：动态壁纸会接管桌面背景层，退出 CJX desktop 后自动恢复系统原本的壁纸；「设为系统壁纸」会把图片直接写入 Windows 壁纸设置。</div>`;
}

/* ---------------- 创意工坊 ---------------- */
const WORKSHOP = [
  {
    id: 'aurora-night', name: '极光夜', mark: '推荐',
    desc: '冷调极光流动壁纸，配一点点星尘，安静耐看。',
    tags: ['冷色', '静谧', '低占用'],
    glow: 'linear-gradient(135deg,#0f2438,#2b6f8a 45%,#7b3fa0 78%,#221a33)',
    wall: 'aurora', effects: ['star'], audio: false,
    sets: [{ path: 'cards.clock', value: true }, { path: 'cards.calendar', value: true }],
  },
  {
    id: 'sakura-dusk', name: '樱花黄昏', mark: '',
    desc: '樱花与花瓣一起落下，适合浅色桌面的柔和氛围。',
    tags: ['柔和', '花瓣', '浪漫'],
    glow: 'linear-gradient(140deg,#2a1526,#6b2f4d 50%,#c26a86 88%)',
    wall: 'sakura', effects: ['sakura', 'star'], audio: false,
    sets: [{ path: 'cards.clock', value: true }, { path: 'cards.music', value: true }],
  },
  {
    id: 'rain-neon', name: '雨夜霓虹', mark: '',
    desc: '深空背景加斜风雨丝，夜里最出效果的一套。',
    tags: ['暗色', '雨丝', '氛围'],
    glow: 'linear-gradient(150deg,#0b1020,#1d2a4a 45%,#4a2c66 82%)',
    wall: 'starfield', effects: ['rain'], audio: true,
    sets: [{ path: 'cards.clock', value: true }, { path: 'cards.clock24', value: true }],
  },
  {
    id: 'firefly-forest', name: '萤火森林', mark: '',
    desc: '流光底色加萤火漂浮，适合长时间做背景。',
    tags: ['暖色', '流光', '动态'],
    glow: 'linear-gradient(130deg,#241634,#5c2b56 40%,#8a4a5a 70%,#33203f)',
    wall: 'flow', effects: ['firefly'], audio: false,
    sets: [{ path: 'cards.clock', value: true }, { path: 'cards.calendar', value: false }],
  },
  {
    id: 'snow-quiet', name: '冬日雪夜', mark: '',
    desc: '深空底配细雪，干净克制，桌面图标一眼可见。',
    tags: ['冬季', '极简', '轻量'],
    glow: 'linear-gradient(160deg,#0d1220,#243247 55%,#3a4a60)',
    wall: 'starfield', effects: ['snow'], audio: false,
    sets: [{ path: 'cards.clock', value: true }, { path: 'cards.calendar', value: true }],
  },
  {
    id: 'pure-dark', name: '极简纯色', mark: '',
    desc: '不加载任何特效，只保留时钟，几乎零额外开销。',
    tags: ['零特效', '最低开销'],
    glow: 'linear-gradient(150deg,#141418,#232329 60%,#2d2d34)',
    wall: 'flow', effects: [], audio: false,
    sets: [{ path: 'cards.clock', value: true }, { path: 'cards.calendar', value: false },
           { path: 'cards.music', value: false }],
  },
];

function applyWorkshop(id) {
  const w = WORKSHOP.find((x) => x.id === id);
  if (!w || !CJX.state) return;
  const c = CJX.state.config;
  CJX.send('apply_wallpaper', { kind: 'anim', value: w.wall });
  const has = new Set(c.effects.active || []);
  const want = new Set(w.effects);
  Array.from(has).filter((e) => !want.has(e)).forEach((e) => CJX.send('effect_toggle', { effect: e }));
  Array.from(want).filter((e) => !has.has(e)).forEach((e) => CJX.send('effect_toggle', { effect: e }));
  (w.sets || []).forEach((s) => CJX.send('set', { path: s.path, value: s.value }));
  CJX.send('set', { path: 'effects.audio', value: !!w.audio });
  CJX.toast('已应用主题：' + w.name);
}

function pageWorkshop() {
  const cards = WORKSHOP.map((w) => `
    <div class="shop-card">
      <div class="shop-thumb" style="background:${w.glow}"><div class="glow"></div></div>
      <div class="shop-body">
        <div class="shop-name">${w.name}${w.mark ? `<span class="mark">${w.mark}</span>` : ''}</div>
        <div class="shop-desc">${w.desc}</div>
        <div class="shop-tags">${w.tags.map((t) => `<span class="mini-tag">${t}</span>`).join('')}</div>
        <button class="btn primary" style="width:100%;justify-content:center" data-act="shop-apply" data-id="${w.id}">一键应用</button>
      </div>
    </div>`).join('');

  return `
  <div class="section">
    <div class="section-head"><div>
      <div class="section-title"><span class="dot"></span>主题组合</div>
      <div class="section-sub">一键套用壁纸、特效与桌面卡片，应用后仍可在「特效」「壁纸」里继续微调</div>
    </div></div>
    <div class="shop-grid">${cards}</div>
  </div>
  <div class="hint">主题只修改壁纸、特效开关与卡片显示，不会改动指针、Dock 与系统外观设置。</div>`;
}

/* ---------------- 特效 ---------------- */
function pageEffects() {
  const c = CJX.state.config;
  const opts = (id) => Object.assign({}, (EFFECTS.find((e) => e.id === id) || {}).def, c.effects.opts[id] || {});
  const cards = EFFECTS.map((e) => {
    const on = c.effects.active.includes(e.id);
    return `<div class="effect-card ${on ? 'on' : ''}">
      <div class="effect-ico">${e.icon}</div>
      <div class="effect-info">
        <div class="effect-name">${e.name}
          <label class="switch" style="margin-left:auto"><input type="checkbox" data-act="effect-toggle" data-effect="${e.id}" ${on ? 'checked' : ''}><span></span></label>
        </div>
        <div class="effect-desc">${e.desc}</div>
        <div class="effect-meta">${e.tags.map((t) => `<span class="mini-tag">${t}</span>`).join('')}
          <span class="mini-tag" style="cursor:pointer" data-act="effect-select" data-effect="${e.id}">调整参数</span></div>
      </div></div>`;
  }).join('');

  const audioCard = `<div class="effect-card ${c.effects.audio ? 'on' : ''}">
    <div class="effect-ico">🎵</div>
    <div class="effect-info"><div class="effect-name">音频律动
      <label class="switch" style="margin-left:auto"><input type="checkbox" data-act="audio-toggle" ${c.effects.audio ? 'checked' : ''}><span></span></label></div>
      <div class="effect-desc">捕获系统正在播放的声音，在桌面底部显示律动频谱</div>
      <div class="effect-meta"><span class="mini-tag">系统声音</span><span class="mini-tag">WASAPI 回环</span></div>
    </div></div>`;

  const editorOpt = opts(CJX.effectSel);
  const editor = `<div class="card" style="padding:6px 18px">
    <div class="editor-row">
      <div class="editor-label">正在编辑<span>选择上方「调整参数」切换特效</span></div>
      <div class="chip-row">${EFFECTS.map((e) => `<span class="chip ${e.id === CJX.effectSel ? 'on' : ''}" data-act="effect-select" data-effect="${e.id}">${e.name}</span>`).join('')}</div>
    </div>
    <div class="editor-row"><div class="editor-label">数量<span>粒子密度</span></div>
      <input type="range" min="10" max="320" step="5" value="${editorOpt.count}" data-act="effect-opt" data-effect="${CJX.effectSel}" data-key="count">
      <div class="editor-val">${editorOpt.count}</div></div>
    <div class="editor-row"><div class="editor-label">速度<span>运动快慢</span></div>
      <input type="range" min="0.2" max="3" step="0.1" value="${editorOpt.speed}" data-act="effect-opt" data-effect="${CJX.effectSel}" data-key="speed">
      <div class="editor-val">${editorOpt.speed.toFixed(1)}x</div></div>
    <div class="editor-row"><div class="editor-label">尺寸<span>粒子大小</span></div>
      <input type="range" min="0.4" max="3" step="0.1" value="${editorOpt.size}" data-act="effect-opt" data-effect="${CJX.effectSel}" data-key="size">
      <div class="editor-val">${editorOpt.size.toFixed(1)}x</div></div>
    <div class="editor-row"><div class="editor-label">颜色<span>粒子主色</span></div>
      <input type="color" value="${editorOpt.color}" data-act="effect-opt-color" data-effect="${CJX.effectSel}" data-key="color">
      <div class="editor-val" style="width:80px">${editorOpt.color}</div></div>
  </div>`;

  const cardSwitch = (key, label, desc, value) => `<div class="setting-card">
    <div class="sc-ico"><svg viewBox="0 0 24 24"><rect x="3" y="4" width="18" height="16" rx="3"/><path d="M3 9h18"/></svg></div>
    <div><div class="sc-title">${label}</div><div class="sc-desc">${desc}</div></div>
    <label class="switch"><input type="checkbox" data-act="set" data-path="${key}" ${value ? 'checked' : ''}><span></span></label>
  </div>`;

  const music = c.music;
  const presets = (c.presets || []).map((p, i) => `<div class="row">
    <div style="flex:1"><div class="row-title">${esc(p.name)}</div>
      <div class="row-sub">${(p.active || []).map((id) => (EFFECTS.find((e) => e.id === id) || {}).name || id).join(' · ') || '空组合'}${p.audio ? ' · 音频律动' : ''}</div></div>
    <div class="row-actions">
      <button class="btn small" data-act="preset-apply" data-index="${i}">应用</button>
      <button class="btn small ghost danger" data-act="preset-del" data-index="${i}">删除</button>
    </div></div>`).join('') || '<div class="empty-state" style="border:0">暂无保存的特效组合</div>';

  const now = new Date();
  const clockText = String(now.getHours()).padStart(2, '0') + ':' + String(now.getMinutes()).padStart(2, '0');
  const activeChips = (c.effects.active || [])
    .map((id) => (EFFECTS.find((e) => e.id === id) || {}).name)
    .filter(Boolean)
    .map((n) => `<span class="chip">${n}</span>`).join('') +
    (c.effects.audio ? '<span class="chip">音频律动</span>' : '');

  return `
  <div class="section">
    <div class="section-head"><div>
      <div class="section-title"><span class="dot"></span>桌面预览</div>
      <div class="section-sub">当前壁纸：${currentWallpaperLabel()} · 已开启 ${(c.effects.active || []).length + (c.effects.audio ? 1 : 0)} 个特效</div>
    </div>
    <button class="btn small" data-act="goto" data-page="workshop">去创意工坊</button></div>
    <div class="preview-box">
      <div class="preview-grid"></div>
      <div class="preview-clock">
        <div class="t">${clockText}</div>
        <div class="d">CJX desktop · 桌面层实时渲染</div>
      </div>
      <div class="preview-tip">所有效果绘制在桌面图标下方</div>
      <div class="preview-chips">${activeChips || '<span class="chip">暂无特效</span>'}</div>
    </div>
  </div>

  <div class="section">
    <div class="section-head"><div><div class="section-title"><span class="dot"></span>特效库</div>
      <div class="section-sub">可以同时开启多个效果，所有特效都在桌面层绘制</div></div></div>
    <div class="effect-grid">${cards}${audioCard}</div>
  </div>

  <div class="section">
    <div class="section-head"><div><div class="section-title"><span class="dot"></span>特效参数</div>
      <div class="section-sub">调整后会实时同步到桌面</div></div></div>
    ${editor}
  </div>

  <div class="section">
    <div class="section-head"><div><div class="section-title"><span class="dot"></span>桌面卡片</div>
      <div class="section-sub">时钟、日历与音乐歌词卡片，显示在桌面层</div></div></div>
    <div class="appearance-grid">
      ${cardSwitch('cards.clock', '时钟卡片', '在桌面右上角显示大号时间与日期', c.cards.clock)}
      ${cardSwitch('cards.clock24', '24 小时制', '关闭后使用 12 小时制显示', c.cards.clock24)}
      ${cardSwitch('cards.calendar', '日历卡片', '在桌面左上角显示当月日历，高亮今天', c.cards.calendar)}
      ${cardSwitch('cards.music', '音乐歌词卡片', '在桌面左下角显示本地音乐与 LRC 歌词', c.cards.music)}
    </div>
    <div class="settings-block" style="margin-top:12px">
      <div class="row">
        <div style="flex:1"><div class="row-title">音乐文件</div>
          <div class="row-sub">${music.track ? esc(music.title || '已选择音乐') + ' · ' + esc(music.track) : '尚未选择音乐'}</div></div>
        <div class="row-actions">
          <button class="btn small" data-act="pick-music">选择音乐</button>
          <button class="btn small ghost" data-act="pick-lyrics">选择歌词</button>
          <button class="btn small ghost danger" data-act="clear-music">清除</button>
        </div>
      </div>
      <div class="row"><div style="flex:1"><div class="row-title">歌词文件</div>
        <div class="row-sub">${music.lyrics ? esc(music.lyrics) : '未导入歌词（支持 .lrc 格式）'}</div></div></div>
    </div>
  </div>

  <div class="section">
    <div class="section-head"><div><div class="section-title"><span class="dot"></span>我的特效组合</div>
      <div class="section-sub">保存当前特效、参数与音频律动开关</div></div>
      <button class="btn small" data-act="save-preset">保存当前组合</button></div>
    <div class="settings-block">${presets}</div>
  </div>`;
}

/* ---------------- 指针 ---------------- */
function pageCursor() {
  const active = CJX.state.config.cursor.scheme;
  const cards = CURSOR_SCHEMES.map((s) => `
    <div class="cursor-card ${active === s.id ? 'on' : ''}">
      <div class="cursor-preview"><canvas width="64" height="64" data-cursor-kind="Arrow" data-scheme="${s.id}"></canvas></div>
      <div class="cursor-name">${s.name}</div>
      <div class="cursor-desc">${s.desc}</div>
      <div style="margin-top:12px"><button class="btn small ${active === s.id ? 'ghost' : 'primary'}" data-act="cursor-scheme" data-scheme="${s.id}">${active === s.id ? '已应用' : '应用方案'}</button></div>
    </div>`).join('');

  const img = CJX.state.cursorImage;
  const src = CJX.state.cursorImagePath;
  return `
  <div class="section">
    <div class="section-head"><div><div class="section-title"><span class="dot"></span>内置指针方案</div>
      <div class="section-sub">应用到当前 Windows 用户，随时可以一键恢复系统默认</div></div></div>
    <div class="cursor-grid">${cards}</div>
  </div>

  <div class="section">
    <div class="section-head"><div><div class="section-title"><span class="dot"></span>从图片生成指针</div>
      <div class="section-sub">支持 PNG / JPG，点击预览图设置指针热点，再应用</div></div></div>
    <div class="card" style="padding:18px">
      <div class="custom-cursor">
        <div class="custom-preview" id="customPreview">
          ${img ? `<img src="${img}" alt="custom cursor"><span class="hotspot" id="hotspotDot"></span>` : '<div class="empty">选择一张图片<br>建议使用透明背景的 PNG</div>'}
        </div>
        <div style="flex:1">
          <div class="hint" style="margin-bottom:12px">热点是光标真正“点”到的位置，通常位于箭头的左上角或图片中心。${src ? '<br>已载入：<b>' + esc(src.split('\\').pop()) + '</b>' : ''}</div>
          <div style="display:flex;gap:8px;flex-wrap:wrap">
            <button class="btn primary" data-act="cursor-pick">选择图片</button>
            <button class="btn" data-act="cursor-apply-custom" ${img ? '' : 'disabled style="opacity:.45"'}>生成并应用</button>
            <button class="btn ghost" data-act="cursor-restore">恢复默认</button>
          </div>
          <div class="hint" style="margin-top:14px">说明：图片方案会替换「正常选择」与「链接选择」两种指针；生成的文件保存在数据目录的 cursors 文件夹中。</div>
        </div>
      </div>
    </div>
  </div>`;
}

/* ---------------- Dock ---------------- */
function pageDock() {
  const d = CJX.state.config.dock;
  const previewIcons = d.apps.length ? d.apps.map((a) => `<div class="dp-icon" title="${esc(a.name)}">${a.icon ? `<img src="/icons/${a.icon}">` : esc(a.name.slice(0, 1))}</div>`).join('') : '<div class="dp-icon">＋</div><div class="dp-icon">＋</div><div class="dp-icon">＋</div>';
  const rows = d.apps.map((a, i) => `<div class="row">
    <div class="dp-icon" style="width:34px;height:34px;border-radius:9px;font-size:13px">${a.icon ? `<img src="/icons/${a.icon}">` : esc(a.name.slice(0, 1))}</div>
    <div style="flex:1;min-width:0"><div class="row-title">${esc(a.name)}</div><div class="row-sub">${esc(a.path)}</div></div>
    <div class="row-actions">
      <button class="btn small ghost" data-act="dock-move" data-from="${i}" data-to="${i - 1}" ${i === 0 ? 'disabled style="opacity:.35"' : ''}>↑</button>
      <button class="btn small ghost" data-act="dock-move" data-from="${i}" data-to="${i + 1}" ${i === d.apps.length - 1 ? 'disabled style="opacity:.35"' : ''}>↓</button>
      <button class="btn small" data-act="dock-launch" data-index="${i}">打开</button>
      <button class="btn small ghost danger" data-act="dock-remove" data-index="${i}">移除</button>
    </div></div>`).join('') || '<div class="empty-state" style="border:0">Dock 中还没有应用，点击右上角「添加应用」</div>';

  return `
  <div class="dock-preview"><div class="dp-bar">${previewIcons}</div></div>

  <div class="section">
    <div class="section-head"><div><div class="section-title"><span class="dot"></span>Dock 设置</div>
      <div class="section-sub">修改后立即应用，窗口会自动贴边</div></div></div>
    <div class="card" style="padding:4px 18px">
      <div class="editor-row"><div class="editor-label">显示 Dock</div>
        <label class="switch"><input type="checkbox" data-act="set" data-path="dock.enabled" ${d.enabled ? 'checked' : ''}><span></span></label>
        <div style="flex:1"></div>
        <div style="font-size:11px;color:var(--muted)">关闭后窗口会移除，但应用列表保留</div></div>
      <div class="editor-row"><div class="editor-label">位置</div>
        <select data-act="set" data-path="dock.position">
          <option value="bottom" ${d.position === 'bottom' ? 'selected' : ''}>屏幕底部</option>
          <option value="top" ${d.position === 'top' ? 'selected' : ''}>屏幕顶部</option>
          <option value="left" ${d.position === 'left' ? 'selected' : ''}>屏幕左侧</option>
          <option value="right" ${d.position === 'right' ? 'selected' : ''}>屏幕右侧</option>
        </select>
        <div style="flex:1"></div></div>
      <div class="editor-row"><div class="editor-label">图标大小<span>32 - 64 px</span></div>
        <input type="range" min="32" max="64" step="2" value="${d.icon_size}" data-act="set" data-path="dock.icon_size" data-number="1">
        <div class="editor-val">${d.icon_size}px</div></div>
      <div class="editor-row"><div class="editor-label">放大倍率<span>悬停时</span></div>
        <input type="range" min="1" max="2" step="0.05" value="${d.magnify}" data-act="set" data-path="dock.magnify" data-number="1" data-decimal="1">
        <div class="editor-val">${Number(d.magnify).toFixed(2)}x</div></div>
      <div class="editor-row"><div class="editor-label">背景不透明度</div>
        <input type="range" min="0.3" max="1" step="0.05" value="${d.opacity}" data-act="set" data-path="dock.opacity" data-number="1" data-decimal="1">
        <div class="editor-val">${Math.round(d.opacity * 100)}%</div></div>
      <div class="editor-row"><div class="editor-label">自动隐藏<span>鼠标离开后收起</span></div>
        <label class="switch"><input type="checkbox" data-act="set" data-path="dock.autohide" ${d.autohide ? 'checked' : ''}><span></span></label>
        <div style="flex:1"></div></div>
    </div>
  </div>

  <div class="section">
    <div class="section-head"><div><div class="section-title"><span class="dot"></span>应用列表</div>
      <div class="section-sub">${d.apps.length} 个应用，支持 .exe / .lnk 快捷方式</div></div>
      <button class="btn small primary" data-act="dock-add">添加应用</button></div>
    <div class="settings-block">${rows}</div>
  </div>`;
}

/* ---------------- 外观 ---------------- */
function pageAppearance() {
  const a = CJX.state.config.appearance;
  const card = (path, title, desc, checked, icon, warn) => `<div class="setting-card">
    <div class="sc-ico"><svg viewBox="0 0 24 24">${icon}</svg></div>
    <div style="flex:1"><div class="sc-title">${title}${warn ? ' <span class="mini-tag" style="color:#ffbe55">实验性</span>' : ''}</div>
      <div class="sc-desc">${desc}</div></div>
    <label class="switch"><input type="checkbox" data-act="set" data-path="${path}" ${checked ? 'checked' : ''}><span></span></label>
  </div>`;
  return `
  <div class="appearance-grid">
    ${card('appearance.dark', '深色模式', '切换 Windows 应用与系统界面的深色主题', a.dark, '<path d="M21 12.8A8.5 8.5 0 1 1 11.2 3a6.5 6.5 0 0 0 9.8 9.8z"/>')}
    ${card('appearance.transparency', '透明效果', '开启 Windows 亚克力与透明效果', a.transparency, '<circle cx="12" cy="12" r="8"/><path d="M4 12h16"/>')}
    ${card('appearance.desktop_icons', '显示桌面图标', '显示或隐藏桌面上的图标', a.desktop_icons, '<rect x="3" y="3" width="7" height="7" rx="1.5"/><rect x="14" y="3" width="7" height="7" rx="1.5"/><rect x="3" y="14" width="7" height="7" rx="1.5"/><rect x="14" y="14" width="7" height="7" rx="1.5"/>')}
    ${card('appearance.taskbar_autohide', '任务栏自动隐藏', '鼠标离开后自动收起 Windows 任务栏', a.taskbar_autohide, '<rect x="3" y="17" width="18" height="4" rx="1.5"/><path d="M12 3v8M9 8l3 3 3-3"/>')}
    ${card('appearance.taskbar_transparent', '任务栏透明', '把任务栏切换为透明模糊效果（Windows 11 部分版本可能不生效）', a.taskbar_transparent, '<rect x="3" y="15" width="18" height="6" rx="2"/><path d="M3 9h18"/>', true)}
  </div>
  <div class="hint" style="margin-top:14px">这些开关直接作用于当前 Windows 用户；如果修改后没有立即变化，属于系统限制，可在 Windows 设置中确认。</div>`;
}

/* ---------------- 进度 ---------------- */
function ringCard(title, value, sub, pct, color) {
  const r = 24;
  const c = 2 * Math.PI * r;
  const off = c * (1 - Math.max(0, Math.min(1, pct)));
  return `<div class="ring">
    <svg viewBox="0 0 60 60">
      <circle class="ring-bg" cx="30" cy="30" r="${r}"></circle>
      <circle class="ring-fg" cx="30" cy="30" r="${r}"
        stroke="${color || 'var(--accent)'}"
        stroke-dasharray="${c.toFixed(1)}" stroke-dashoffset="${off.toFixed(1)}"></circle>
    </svg>
    <div>
      <div class="ring-title">${title}</div>
      <div class="ring-val">${value}</div>
      <div class="ring-sub">${sub}</div>
    </div>
  </div>`;
}

function pageProgress() {
  const s = CJX.state.stats || { cpu: 0, ram: 0, gpu: 0, fps: 0, ram_total: 0 };
  const c = CJX.state.config;
  const effectsOn = (c.effects.active || []).length + (c.effects.audio ? 1 : 0);
  const dockCount = (c.dock.apps || []).length;
  const cardsOn = ['clock', 'clock24', 'calendar', 'music'].filter((k) => c.cards[k]).length;
  const cursorDone = c.cursor.scheme && c.cursor.scheme !== 'system';
  const score = Math.round(
    Math.min(1, effectsOn / 2) * 30 +
    (c.wallpaper.kind === 'anim' ? 16 : 25) +
    Math.min(1, dockCount / 5) * 20 +
    (cursorDone ? 15 : 0) +
    (cardsOn / 4) * 10
  );

  const statCard = (id, label, value, unit) => `<div class="stat-card">
    <div class="stat-top"><span>${label}</span><span class="mini-tag">实时</span></div>
    <div class="stat-value"><span id="${id}">${value}</span><small>${unit}</small></div>
    <canvas class="spark" id="${id}Spark" width="300" height="42"></canvas>
  </div>`;

  return `
  <div class="ring-row">
    ${ringCard('美化完成度', score + '%', '综合壁纸、特效、Dock 与指针', score / 100)}
    ${ringCard('已开启特效', effectsOn + ' / 6', '可在「特效」里继续叠加', effectsOn / 6, '#b06bff')}
    ${ringCard('Dock 应用', dockCount + ' 个', dockCount ? '已放置常用应用' : '还没有添加应用', Math.min(1, dockCount / 8), '#45c98a')}
  </div>

  <div class="section">
    <div class="section-head"><div>
      <div class="section-title"><span class="dot"></span>资源占用</div>
      <div class="section-sub">CJX desktop 进程本身的开销，每 1.5 秒刷新一次</div>
    </div></div>
    <div class="stat-grid">
      ${statCard('stCpu', 'CPU 占用', s.cpu.toFixed(1), '%')}
      ${statCard('stRam', '内存占用', s.ram.toFixed(0), 'MB')}
      ${statCard('stGpu', 'GPU 占用', s.gpu < 0 ? '--' : s.gpu.toFixed(1), '%')}
      ${statCard('stFps', '桌面层帧率', String(s.fps || 0), 'FPS')}
    </div>
  </div>

  <div class="section">
    <div class="section-head"><div>
      <div class="section-title"><span class="dot"></span>当前配置</div>
      <div class="section-sub">一眼看清现在都在跑什么</div>
    </div></div>
    <div class="settings-block">
      <div class="row"><div style="flex:1"><div class="row-title">壁纸</div>
        <div class="row-sub">${currentWallpaperLabel()}</div></div>
        <button class="btn small ghost" data-act="goto" data-page="wallpaper">更换</button></div>
      <div class="row"><div style="flex:1"><div class="row-title">指针方案</div>
        <div class="row-sub">${cursorSchemeName()}</div></div>
        <button class="btn small ghost" data-act="goto" data-page="cursor">更换</button></div>
      <div class="row"><div style="flex:1"><div class="row-title">桌面卡片</div>
        <div class="row-sub">已开启 ${cardsOn} 项：${['clock', 'clock24', 'calendar', 'music'].filter((k) => c.cards[k]).map((k) => ({ clock: '时钟', clock24: '24 小时制', calendar: '日历', music: '音乐歌词' })[k]).join('、') || '无'}</div></div>
        <button class="btn small ghost" data-act="goto" data-page="effects">调整</button></div>
      <div class="row"><div style="flex:1"><div class="row-title">Dock 栏</div>
        <div class="row-sub">${c.dock.enabled ? '运行中' : '已关闭'} · ${dockCount} 个应用</div></div>
        <button class="btn small ghost" data-act="goto" data-page="dock">管理</button></div>
    </div>
  </div>

  <div class="perf-note">
    <div class="note-card"><div class="note-title">硬件加速渲染</div>
      <div class="note-desc">桌面层与 Dock 均使用 WebView2 的 GPU 合成，动画由显卡绘制，CPU 占用低。</div></div>
    <div class="note-card"><div class="note-title">按需绘制</div>
      <div class="note-desc">只有开启的特效才会占用资源；关闭全部特效后，桌面层几乎没有额外开销。</div></div>
    <div class="note-card"><div class="note-title">数据说明</div>
      <div class="note-desc">CPU / 内存为 CJX desktop 进程本身占用；GPU 来自系统性能计数器，部分设备可能显示 --。</div></div>
  </div>`;
}

function updateStats() {
  const s = CJX.state.stats || {};
  const set = (id, v, suffix) => { const el = document.getElementById(id); if (el) el.textContent = v; };
  set('stCpu', Number(s.cpu || 0).toFixed(1));
  set('stRam', Number(s.ram || 0).toFixed(0));
  set('stGpu', s.gpu < 0 ? '--' : Number(s.gpu || 0).toFixed(1));
  set('stFps', String(s.fps || 0));
  drawSpark('stCpuSpark', CJX.history.cpu, '#ff3d71', 100);
  drawSpark('stRamSpark', CJX.history.ram, '#a020f0', Math.max(80, Math.max(...CJX.history.ram, 1) * 1.3));
  drawSpark('stGpuSpark', CJX.history.gpu.filter((v) => v >= 0), '#40d99a', 100);
  drawSpark('stFpsSpark', CJX.history.fps, '#ffbe55', 120);
}

function drawSpark(id, data, color, max) {
  const cv = document.getElementById(id);
  if (!cv) return;
  const ctx = cv.getContext('2d');
  const w = cv.width, h = cv.height;
  ctx.clearRect(0, 0, w, h);
  if (!data || data.length < 2) return;
  const step = w / (data.length - 1);
  ctx.beginPath();
  data.forEach((v, i) => {
    const y = h - Math.min(h, (v / max) * h * 0.9);
    if (i === 0) ctx.moveTo(0, y); else ctx.lineTo(i * step, y);
  });
  ctx.strokeStyle = color;
  ctx.lineWidth = 2;
  ctx.lineJoin = 'round';
  ctx.stroke();
  ctx.lineTo(w, h);
  ctx.lineTo(0, h);
  ctx.closePath();
  const grad = ctx.createLinearGradient(0, 0, 0, h);
  grad.addColorStop(0, color + '44');
  grad.addColorStop(1, color + '00');
  ctx.fillStyle = grad;
  ctx.fill();
}

/* ---------------- 设置 ---------------- */
function pageSettings() {
  const st = CJX.state;
  return `
  <div class="settings-block">
    <div class="row">
      <div style="flex:1"><div class="row-title">开机自动启动</div>
        <div class="row-sub">登录 Windows 后自动在后台运行，保持壁纸与 Dock</div></div>
      <label class="switch"><input type="checkbox" data-act="set" data-path="general.autostart" ${st.config.general.autostart || st.isAutostart ? 'checked' : ''}><span></span></label>
    </div>
    <div class="row">
      <div style="flex:1"><div class="row-title">数据目录</div>
        <div class="row-sub">${esc(st.dataDir)}</div></div>
      <div class="row-actions"><button class="btn small" data-act="open-data">打开文件夹</button></div>
    </div>
  </div>

  <div class="section">
    <div class="section-head"><div><div class="section-title"><span class="dot"></span>主题包</div>
      <div class="section-sub">把壁纸、特效、指针、Dock 配置打包分享给朋友</div></div></div>
    <div class="settings-block">
      <div class="row"><div style="flex:1"><div class="row-title">导出 / 导入</div>
        <div class="row-sub">主题包格式为 .cjxtheme（JSON），仅包含配置，不包含图片与音乐文件</div></div>
        <div class="row-actions">
          <button class="btn small" data-act="theme-export">导出主题包</button>
          <button class="btn small ghost" data-act="theme-import">导入主题包</button>
        </div></div>
      <div class="row"><div style="flex:1"><div class="row-title">恢复默认设置</div>
        <div class="row-sub">保留开机自启设置，其余配置恢复初始状态</div></div>
        <div class="row-actions"><button class="btn small ghost danger" data-act="reset">恢复默认</button></div></div>
    </div>
  </div>

  <div class="section">
    <div class="section-head"><div><div class="section-title"><span class="dot"></span>关于</div>
      <div class="section-sub">CJX desktop 是完全免费的本地桌面美化工具</div></div></div>
    <div class="card about-card">
      <div class="about-logo">CJX</div>
      <div style="flex:1">
        <div class="about-name">CJX desktop <span class="mini-tag">v${st.version}</span> <span class="mini-tag" style="color:#40d99a">免费</span></div>
        <div class="about-desc">把动态壁纸、桌面特效、指针美化与 Dock 栏整合在一起。所有数据保存在本机，不联网、不收集信息。<br>如果遇到问题，可以在数据目录的 app.log 中查看运行日志。</div>
      </div>
      <div style="display:flex;flex-direction:column;gap:8px">
        <button class="btn small" data-act="show-license">用户协议</button>
        <button class="btn small ghost" data-act="quit">退出应用</button>
      </div>
    </div>
  </div>`;
}

/* ---------------- 指针绘制 ---------------- */
function drawCursorPreview(canvas, kind, theme) {
  const ctx = canvas.getContext('2d');
  const s = canvas.width / 64;
  ctx.clearRect(0, 0, canvas.width, canvas.height);
  ctx.save();
  ctx.scale(s, s);
  ctx.lineJoin = 'round';
  ctx.lineCap = 'round';
  if (theme.glow) {
    ctx.shadowColor = theme.accent;
    ctx.shadowBlur = 6;
  }
  ctx.fillStyle = theme.fill;
  ctx.strokeStyle = theme.stroke;
  ctx.lineWidth = 2.4;
  const path = new Path2D();

  if (kind === 'Arrow' || kind === 'Help' || kind === 'AppStarting') {
    path.moveTo(8, 4); path.lineTo(8, 46); path.lineTo(18, 36); path.lineTo(25, 52);
    path.lineTo(32, 49); path.lineTo(25, 33); path.lineTo(42, 32); path.closePath();
    ctx.fill(path); ctx.stroke(path);
    if (kind === 'Help') {
      ctx.beginPath(); ctx.arc(44, 44, 10, 0, Math.PI * 2); ctx.fillStyle = theme.accent; ctx.fill();
      ctx.fillStyle = '#fff'; ctx.font = 'bold 13px Segoe UI'; ctx.textAlign = 'center'; ctx.textBaseline = 'middle';
      ctx.fillText('?', 44, 44.5);
    }
    if (kind === 'AppStarting') {
      ctx.beginPath(); ctx.arc(44, 44, 9, 0.4, Math.PI * 1.6); ctx.strokeStyle = theme.accent; ctx.lineWidth = 4; ctx.stroke();
    }
  } else if (kind === 'Wait') {
    path.moveTo(18, 12); path.lineTo(46, 12); path.lineTo(34, 32); path.lineTo(46, 52); path.lineTo(18, 52); path.lineTo(30, 32); path.closePath();
    ctx.fill(path); ctx.stroke(path);
  } else if (kind === 'Crosshair') {
    ctx.lineWidth = 3.4;
    ctx.beginPath(); ctx.moveTo(32, 8); ctx.lineTo(32, 24); ctx.moveTo(32, 40); ctx.lineTo(32, 56);
    ctx.moveTo(8, 32); ctx.lineTo(24, 32); ctx.moveTo(40, 32); ctx.lineTo(56, 32); ctx.stroke();
    ctx.beginPath(); ctx.arc(32, 32, 3, 0, Math.PI * 2); ctx.fill();
  } else if (kind === 'IBeam') {
    path.moveTo(22, 10); path.lineTo(42, 10); path.lineTo(42, 15); path.lineTo(35, 15);
    path.lineTo(35, 49); path.lineTo(42, 49); path.lineTo(42, 54); path.lineTo(22, 54);
    path.lineTo(22, 49); path.lineTo(29, 49); path.lineTo(29, 15); path.lineTo(22, 15); path.closePath();
    ctx.fill(path); ctx.stroke(path);
  } else if (kind === 'NWPen') {
    path.moveTo(12, 52); path.lineTo(16, 38); path.lineTo(44, 12); path.lineTo(52, 20); path.lineTo(26, 46); ctx.closePath();
    ctx.fill(path); ctx.stroke(path);
    ctx.beginPath(); ctx.moveTo(16, 38); ctx.lineTo(26, 46); ctx.stroke();
  } else if (kind === 'No') {
    ctx.beginPath(); ctx.arc(32, 32, 21, 0, Math.PI * 2); ctx.fill(); ctx.stroke();
    ctx.beginPath(); ctx.moveTo(17, 47); ctx.lineTo(47, 17); ctx.strokeStyle = theme.accent; ctx.lineWidth = 5; ctx.stroke();
  } else if (kind === 'UpArrow') {
    path.moveTo(32, 8); path.lineTo(48, 30); path.lineTo(38, 30); path.lineTo(38, 52); path.lineTo(26, 52);
    path.lineTo(26, 30); path.lineTo(16, 30); ctx.closePath(); ctx.fill(path); ctx.stroke(path);
  } else if (kind === 'SizeNS' || kind === 'SizeWE' || kind === 'SizeNWSE' || kind === 'SizeNESW' || kind === 'SizeAll') {
    const drawArrow = (x1, y1, x2, y2) => {
      const p = new Path2D();
      const ang = Math.atan2(y2 - y1, x2 - x1);
      const head = 9;
      p.moveTo(x2, y2);
      p.lineTo(x2 - head * Math.cos(ang - 0.5), y2 - head * Math.sin(ang - 0.5));
      p.lineTo(x2 - head * Math.cos(ang + 0.5), y2 - head * Math.sin(ang + 0.5));
      p.closePath();
      p.moveTo(x1, y1); p.lineTo(x2, y2);
      return p;
    };
    ctx.lineWidth = 4; ctx.strokeStyle = theme.fill; if (theme.glow) { ctx.shadowColor = theme.accent; ctx.shadowBlur = 8; }
    const seg = (x1, y1, x2, y2) => {
      const p = drawArrow(x1, y1, x2, y2);
      ctx.stroke(p);
      const ang = Math.atan2(y2 - y1, x2 - x1);
      ctx.fillStyle = theme.fill;
      ctx.beginPath();
      ctx.moveTo(x2, y2);
      ctx.lineTo(x2 - 10 * Math.cos(ang - 0.55), y2 - 10 * Math.sin(ang - 0.55));
      ctx.lineTo(x2 - 10 * Math.cos(ang + 0.55), y2 - 10 * Math.sin(ang + 0.55));
      ctx.closePath(); ctx.fill();
    };
    if (kind === 'SizeNS' || kind === 'SizeAll') { seg(32, 32, 32, 8); seg(32, 32, 32, 56); }
    if (kind === 'SizeWE' || kind === 'SizeAll') { seg(32, 32, 8, 32); seg(32, 32, 56, 32); }
    if (kind === 'SizeNWSE' || kind === 'SizeAll') { seg(32, 32, 10, 10); seg(32, 32, 54, 54); }
    if (kind === 'SizeNESW' || kind === 'SizeAll') { seg(32, 32, 54, 10); seg(32, 32, 10, 54); }
  } else if (kind === 'Hand') {
    path.moveTo(20, 54); path.lineTo(20, 28);
    path.bezierCurveTo(20, 23, 27, 23, 27, 28);
    path.lineTo(27, 20); path.bezierCurveTo(27, 15, 34, 15, 34, 20);
    path.lineTo(34, 18); path.bezierCurveTo(34, 13, 41, 13, 41, 18);
    path.lineTo(41, 30);
    path.bezierCurveTo(41, 26, 48, 26, 48, 32);
    path.lineTo(48, 40); path.bezierCurveTo(48, 51, 41, 54, 34, 54);
    path.closePath(); ctx.fill(path); ctx.stroke(path);
  } else if (kind === 'Pin') {
    path.moveTo(32, 56); path.lineTo(20, 34); path.bezierCurveTo(12, 20, 24, 8, 32, 8);
    path.bezierCurveTo(40, 8, 52, 20, 44, 34); path.closePath();
    ctx.fill(path); ctx.stroke(path);
    ctx.beginPath(); ctx.arc(32, 24, 6, 0, Math.PI * 2); ctx.strokeStyle = theme.accent; ctx.lineWidth = 3; ctx.stroke();
  } else if (kind === 'Person') {
    ctx.beginPath(); ctx.arc(32, 21, 9, 0, Math.PI * 2); ctx.fill(); ctx.stroke();
    ctx.beginPath(); ctx.moveTo(14, 55); ctx.bezierCurveTo(14, 38, 50, 38, 50, 55); ctx.closePath();
    ctx.fill(); ctx.stroke();
  }
  ctx.restore();
}

function paintCustomHotspot() {
  const dot = document.getElementById('hotspotDot');
  if (!dot) return;
  dot.style.left = (CJX.cursorHotspot.x * 100) + '%';
  dot.style.top = (CJX.cursorHotspot.y * 100) + '%';
}

function collectSchemeImages(schemeId) {
  const scheme = CURSOR_SCHEMES.find((s) => s.id === schemeId);
  if (!scheme) return null;
  const images = {};
  const canvas = document.createElement('canvas');
  canvas.width = 64; canvas.height = 64;
  CURSOR_KINDS.forEach((kind) => {
    drawCursorPreview(canvas, kind, scheme.theme);
    images[kind] = canvas.toDataURL('image/png');
  });
  return images;
}

function collectSchemeData(schemeId) {
  const images = collectSchemeImages(schemeId);
  if (!images) return null;
  const hotspots = {};
  CURSOR_KINDS.forEach((k) => { hotspots[k] = CURSOR_HOTSPOTS[k] || [0, 0]; });
  return { images, hotspots };
}

/* ---------------- 事件 ---------------- */
function findAction(el) {
  while (el && el !== document.body) {
    if (el.dataset && el.dataset.act) return el;
    el = el.parentElement;
  }
  return null;
}

document.addEventListener('click', (e) => {
  const el = findAction(e.target);
  if (!el) return;
  const act = el.dataset.act;
  if (act === 'goto') { CJX.goto(el.dataset.page); return; }

  switch (act) {
    case 'apply-wall':
      CJX.send('apply_wallpaper', { kind: el.dataset.kind, value: el.dataset.value });
      break;
    case 'sys-wall':
      CJX.send('set_system_wallpaper', { file: el.dataset.file });
      break;
    case 'del-wall':
      if (confirm('确定删除这张壁纸吗？')) CJX.send('delete_wallpaper', { file: el.dataset.file });
      break;
    case 'pick-wall':
      CJX.send('pick_wallpaper', { kind: el.dataset.kind });
      break;
    case 'effect-select':
      CJX.effectSel = el.dataset.effect;
      renderPage();
      break;
    case 'preset':
      applyThemePreset(el.dataset.id);
      break;
    case 'save-preset':
      askText('保存特效组合', '给这个组合起个名字', '我的特效组合', (name) => {
        CJX.send('preset_save', { name });
      });
      break;
    case 'preset-apply':
      CJX.send('preset_apply', { index: Number(el.dataset.index) });
      break;
    case 'shop-apply':
      applyWorkshop(el.dataset.id);
      break;
    case 'preset-del':
      CJX.send('preset_delete', { index: Number(el.dataset.index) });
      break;
    case 'dock-add':
      CJX.send('dock_add');
      break;
    case 'dock-remove':
      CJX.send('dock_remove', { index: Number(el.dataset.index) });
      break;
    case 'dock-move':
      CJX.send('dock_move', { from: Number(el.dataset.from), to: Number(el.dataset.to) });
      break;
    case 'dock-launch':
      CJX.send('dock_launch', { index: Number(el.dataset.index) });
      break;
    case 'cursor-scheme': {
      const data = collectSchemeData(el.dataset.scheme);
      if (data) CJX.send('cursor_apply', { scheme: el.dataset.scheme, images: data.images, hotspots: data.hotspots });
      break;
    }
    case 'cursor-pick':
      CJX.send('cursor_pick_image');
      break;
    case 'cursor-apply-custom':
      CJX.send('cursor_apply_custom', { x: CJX.cursorHotspot.x, y: CJX.cursorHotspot.y });
      break;
    case 'cursor-restore':
      CJX.send('cursor_restore');
      break;
    case 'pick-music':
      CJX.send('pick_music');
      break;
    case 'pick-lyrics':
      CJX.send('pick_lyrics');
      break;
    case 'clear-music':
      CJX.send('clear_music');
      break;
    case 'theme-export':
      CJX.send('theme_export');
      break;
    case 'theme-import':
      CJX.send('theme_import');
      break;
    case 'reset':
      if (confirm('确定恢复默认设置吗？壁纸与特效配置会被重置。')) CJX.send('reset_defaults');
      break;
    case 'quit':
      if (confirm('退出后桌面效果会一并关闭，确定退出 CJX desktop 吗？')) CJX.send('quit');
      break;
    case 'open-data':
      CJX.send('open_data_dir');
      break;
    case 'show-license':
      showLicense();
      break;
    case 'toggle-dock':
      break;
    default:
      break;
  }
});

document.addEventListener('change', (e) => {
  const el = e.target;
  const act = el.dataset.act;
  if (act === 'set' && el.dataset.path) {
    let value;
    if (el.type === 'checkbox') value = el.checked;
    else if (el.dataset.number) value = parseFloat(el.value);
    else value = el.value;
    CJX.send('set', { path: el.dataset.path, value });
    return;
  }
  if (act === 'effect-toggle') {
    CJX.send('effect_toggle', { effect: el.dataset.effect });
    return;
  }
  if (act === 'audio-toggle') {
    CJX.send('set', { path: 'effects.audio', value: el.checked });
    return;
  }
  if (act === 'effects-master') {
    LJX_master(el.checked);
    return;
  }
  if (act === 'toggle-dock') {
    CJX.send('set', { path: 'dock.enabled', value: el.checked });
    return;
  }
  if (act === 'effect-opt' || act === 'effect-opt-color') {
    const key = el.dataset.key;
    let value = parseFloat(el.value);
    if (key === 'color') value = el.value;
    CJX.send('effect_opt', { effect: el.dataset.effect, key, value });
    return;
  }
});

document.addEventListener('input', (e) => {
  const el = e.target;
  if (el.dataset && el.dataset.act === 'effect-opt' && el.type === 'range') {
    const label = el.parentElement.querySelector('.editor-val');
    if (label) label.textContent = el.dataset.key === 'count' ? el.value : Number(el.value).toFixed(1) + (el.dataset.key === 'speed' ? 'x' : 'x');
  }
  if (el.dataset && el.dataset.act === 'set' && el.type === 'range') {
    const label = el.parentElement.querySelector('.editor-val');
    if (label) {
      const path = el.dataset.path;
      if (path === 'dock.icon_size') label.textContent = el.value + 'px';
      else if (path === 'dock.magnify') label.textContent = Number(el.value).toFixed(2) + 'x';
      else if (path === 'dock.opacity') label.textContent = Math.round(el.value * 100) + '%';
    }
  }
});

document.addEventListener('mousedown', (e) => {
  const preview = e.target.closest('#customPreview');
  if (preview && CJX.state && CJX.state.cursorImage) {
    const rect = preview.getBoundingClientRect();
    CJX.cursorHotspot = {
      x: Math.min(1, Math.max(0, (e.clientX - rect.left) / rect.width)),
      y: Math.min(1, Math.max(0, (e.clientY - rect.top) / rect.height)),
    };
    paintCustomHotspot();
  }
});

function LJX_master(on) {
  const active = CJX.state.config.effects.active;
  if (on && active.length === 0) {
    CJX.send('batch_set', { items: [
      { path: 'effects.active', value: ['snow'] },
    ] });
  } else if (!on && active.length > 0) {
    CJX.send('batch_set', { items: [
      { path: 'effects.active', value: [] },
      { path: 'effects.audio', value: false },
    ] });
  }
}

function applyThemePreset(id) {
  const presets = {
    neon: {
      items: [
        { path: 'wallpaper.kind', value: 'anim' }, { path: 'wallpaper.value', value: 'aurora' },
        { path: 'effects.active', value: ['snow', 'firefly'] }, { path: 'effects.audio', value: true },
        { path: 'cards.clock', value: true }, { path: 'cards.clock24', value: true }, { path: 'cards.calendar', value: false },
        { path: 'dock.enabled', value: true }, { path: 'dock.position', value: 'bottom' },
        { path: 'dock.icon_size', value: 46 }, { path: 'dock.magnify', value: 1.6 }, { path: 'dock.opacity', value: 0.82 },
        { path: 'dock.autohide', value: false },
      ],
      cursor: 'cjx-neon',
    },
    aurora: {
      items: [
        { path: 'wallpaper.kind', value: 'anim' }, { path: 'wallpaper.value', value: 'flow' },
        { path: 'effects.active', value: ['star'] }, { path: 'effects.audio', value: false },
        { path: 'cards.clock', value: true }, { path: 'cards.calendar', value: true },
        { path: 'dock.enabled', value: true }, { path: 'dock.position', value: 'bottom' },
        { path: 'dock.icon_size', value: 44 }, { path: 'dock.magnify', value: 1.5 }, { path: 'dock.opacity', value: 0.78 },
      ],
      cursor: 'cjx-glass',
    },
    minimal: {
      items: [
        { path: 'wallpaper.kind', value: 'image' }, { path: 'wallpaper.value', value: 'builtin-dawn.jpg' },
        { path: 'effects.active', value: [] }, { path: 'effects.audio', value: false },
        { path: 'cards.clock', value: true }, { path: 'cards.calendar', value: false },
        { path: 'dock.enabled', value: true }, { path: 'dock.position', value: 'bottom' },
        { path: 'dock.icon_size', value: 40 }, { path: 'dock.magnify', value: 1.25 }, { path: 'dock.opacity', value: 0.92 },
      ],
      cursor: 'cjx-minimal',
    },
  };
  const p = presets[id];
  if (!p) return;
  CJX.send('batch_set', { items: p.items });
  const data = collectSchemeData(p.cursor);
  if (data) setTimeout(() => CJX.send('cursor_apply', { scheme: p.cursor, images: data.images, hotspots: data.hotspots }), 450);
  CJX.toast('已应用主题：' + ({ neon: '霓虹夜', aurora: '极光氛围', minimal: '极简桌面' })[id]);
}

/* ---------------- 弹窗 ---------------- */
function askText(title, desc, value, cb) {
  const modal = $('#modal');
  $('#modalTitle').textContent = title;
  $('#modalBody').innerHTML = `<p>${desc}</p><input type="text" id="modalInput" value="${esc(value)}">`;
  modal.classList.remove('hidden');
  const input = $('#modalInput');
  input.focus(); input.select();
  const close = () => {
    modal.classList.add('hidden');
    $('#modalOk').onclick = null;
    $('#modalCancel').onclick = null;
  };
  $('#modalOk').onclick = () => { const v = input.value.trim(); close(); if (v) cb(v); };
  $('#modalCancel').onclick = close;
}

function showLicense() {
  const modal = $('#modal');
  $('#modalTitle').textContent = 'CJX desktop 用户协议';
  $('#modalBody').innerHTML = `<div style="max-height:340px;overflow:auto;font-size:12px;line-height:1.9;color:#b6aec7">
    <p><b>1. 免费使用</b><br>CJX desktop 是免费软件，你可以免费下载、安装与使用，包括个人与商业环境。</p>
    <p style="margin-top:10px"><b>2. 本地运行</b><br>软件所有功能均在本机完成，不上传壁纸、图片、音乐或任何个人数据。</p>
    <p style="margin-top:10px"><b>3. 系统修改</b><br>指针、深色模式、透明效果、桌面图标与任务栏设置会修改当前 Windows 用户的配置；可随时在软件内或 Windows 设置中恢复。</p>
    <p style="margin-top:10px"><b>4. 风险提示</b><br>第三方主题、壁纸与指针素材请确保来源合法。因使用非官方素材产生的版权问题由使用者自行承担。</p>
    <p style="margin-top:10px"><b>5. 免责声明</b><br>软件按“现状”提供。若因系统版本差异导致个别效果无法生效，属于系统限制，我们会持续适配更新。</p>
  </div>`;
  $('#modalCancel').style.display = 'none';
  $('#modalOk').textContent = '我知道了';
  modal.classList.remove('hidden');
  $('#modalOk').onclick = () => { modal.classList.add('hidden'); $('#modalCancel').style.display = ''; $('#modalOk').textContent = '确定'; };
}

/* ---------------- 启动 ---------------- */
window.addEventListener('DOMContentLoaded', () => {
  renderNav();
  CJX.send('ready');
});

window.CJX = CJX;
