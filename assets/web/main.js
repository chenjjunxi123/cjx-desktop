const CJX = {
  state: null,
  page: 'wallpaper',
  effectSel: 'snow',
  history: { cpu: [], ram: [], gpu: [], fps: [] },
  cursorHotspot: { x: 0.12, y: 0.12 },
  places: [],
  searching: false,
  searchError: '',
};

const ICONS = {
  wallpaper: '<rect x="3" y="4" width="18" height="16" rx="3"/><circle cx="8" cy="9" r="1.5"/><path d="m4 18 5-5 4 4 4-5 4 4"/>',
  scene: '<path d="M4 5h16v14H4z"/><path d="M4 15l4-4 3 3 3-4 6 6"/><path d="M8 9h.01"/><path d="M17 3v3M15.5 4.5h3"/>',
  widgets: '<rect x="3" y="3" width="7" height="7" rx="2"/><rect x="14" y="3" width="7" height="7" rx="2"/><rect x="3" y="14" width="7" height="7" rx="2"/><rect x="14" y="14" width="7" height="7" rx="2"/>',
  interact: '<path d="M12 3v3M12 18v3M3 12h3M18 12h3M5.6 5.6l2.1 2.1M16.3 16.3l2.1 2.1M18.4 5.6l-2.1 2.1M7.7 16.3l-2.1 2.1"/><circle cx="12" cy="12" r="3"/>',
  dock: '<rect x="3" y="14" width="18" height="7" rx="3"/><path d="M7 10V7h3v3M14 10V4h3v6"/>',
  weather: '<path d="M7 18h10a4 4 0 0 0 .5-8 6 6 0 0 0-11-2A5 5 0 0 0 7 18z"/><path d="M8 21h8"/>',
  mods: '<path d="M4 7h10M18 7h2M4 17h3M11 17h9M4 12h6M14 12h6"/><circle cx="16" cy="7" r="2"/><circle cx="9" cy="17" r="2"/><circle cx="12" cy="12" r="2"/>',
  cursor: '<path d="M5 3l14 9-6.2 1.4 3.2 6.6-3 1.4-3.2-6.7L5 21z"/>',
  monitor: '<path d="M3 12h4l2-6 4 12 2-6h6"/><rect x="2" y="3" width="20" height="18" rx="3"/>',
  settings: '<circle cx="12" cy="12" r="3"/><path d="M19 12a7 7 0 0 0-.1-1.2l2-1.5-2-3.4-2.3 1a7 7 0 0 0-2-1.2L14.2 3h-4l-.4 2.6a7 7 0 0 0-2 1.2l-2.3-1-2 3.4 2 1.5A7 7 0 0 0 5 12c0 .4 0 .8.1 1.2l-2 1.5 2 3.4 2.3-1a7 7 0 0 0 2 1.2l.4 2.6h4l.4-2.6a7 7 0 0 0 2-1.2l2.3 1 2-3.4-2-1.5c.1-.4.1-.8.1-1.2z"/>',
};

const NAV = [
  ['wallpaper', '动态壁纸'], ['scene', '场景工坊'], ['widgets', '桌面组件'], ['interact', '桌面互动'], ['dock', 'Dock 栏'],
  ['weather', '真实天气'], ['mods', '系统模组'], ['cursor', '鼠标指针'], ['monitor', '资源监控'],
];
const META = {
  wallpaper: ['动态壁纸', '图片、视频与程序动画壁纸，支持画面调整、播放速度和智能暂停。'],
  scene: ['场景工坊', '叠加图片、视频、粒子、波纹与音频响应图层，设置蒙版，编写自定义特效并保存或导出整套场景。'],
  widgets: ['桌面组件', '时钟、农历日历、天气、倒计时、便签、待办、系统状态、音乐与应用文件夹。'],
  interact: ['桌面互动', '天气粒子、乐器、星尘圣诞树、锦鲤、光绘、水雾、涟漪与音频互动。'],
  dock: ['Dock 栏', '应用启动、运行指示、回收站、位置、放大、材质与自动隐藏。'],
  weather: ['真实天气', '自动定位或搜索城市，让桌面天气与窗外实时天气保持一致。'],
  mods: ['系统模组', '安全、可恢复的当前用户系统设置，不注入或修改第三方进程。'],
  cursor: ['鼠标指针', '应用完整指针方案，导入 CUR / ANI 文件，或从图片生成专属指针。'],
  monitor: ['资源监控', '查看程序自身的 CPU、内存、GPU 与桌面层帧率。'],
  settings: ['设置', '开机启动、主题包、数据目录、用户协议与关于信息。'],
};
const EFFECTS = [
  { id: 'snow', name: '雪花', mark: '雪', desc: '随风飘落的柔和雪花', particle: 1, def: [140, 1, 1, '#ffffff'] },
  { id: 'rain', name: '雨幕', mark: '雨', desc: '斜风雨丝与落地涟漪', particle: 1, def: [180, 1.5, 1, '#a8d8ff'] },
  { id: 'star', name: '星尘', mark: '星', desc: '缓慢漂浮并闪烁的微光', particle: 1, def: [100, .5, 1, '#ffe9a8'] },
  { id: 'sakura', name: '樱花', mark: '樱', desc: '旋转飘落的花瓣', particle: 1, def: [60, .8, 1, '#ffb7d5'] },
  { id: 'firefly', name: '萤火', mark: '萤', desc: '游走呼吸的荧光点', particle: 1, def: [50, .7, 1, '#c8ff8a'] },
  { id: 'fog', name: '大雾', mark: '雾', desc: '流动雾气遮蔽远景', particle: 0 },
  { id: 'frost', name: '结霜', mark: '霜', desc: '温度越低，边缘冰霜越厚', particle: 0 },
  { id: 'thunder', name: '雷电', mark: '雷', desc: '闪电照亮桌面并伴随闪光', particle: 0 },
  { id: 'hail', name: '冰雹', mark: '雹', desc: '冰粒快速坠落撞击玻璃', particle: 1, def: [55, 1.8, 1, '#d9f3ff'] },
  { id: 'dust', name: '沙尘', mark: '沙', desc: '黄色尘粒横向掠过屏幕', particle: 1, def: [170, 1, 1, '#d7b778'] },
  { id: 'cloud', name: '阴云', mark: '云', desc: '柔和云层阴影缓慢移动', particle: 0 },
  { id: 'tree', name: '星尘圣诞树', mark: '树', desc: '自转、拖动，点击散开或聚合', particle: 0 },
  { id: 'piano', name: '桌面钢琴', mark: '琴', desc: '点击琴键演奏音符', particle: 0 },
  { id: 'guzheng', name: '桌面古筝', mark: '筝', desc: '点击琴弦拨奏五声音阶', particle: 0 },
  { id: 'music_box', name: '音乐盒', mark: '盒', desc: '点击音筒演奏清脆音符', particle: 0 },
  { id: 'rhythm', name: '节奏光点', mark: '律', desc: '光点随系统声音节拍跳动', particle: 0 },
  { id: 'light_paint', name: '鼠标光绘', mark: '绘', desc: '鼠标移动留下渐变光轨', particle: 0 },
  { id: 'kite', name: '风筝', mark: '筝', desc: '风筝与长线跟随鼠标舞动', particle: 0 },
  { id: 'fishing', name: '桌面钓鱼', mark: '钓', desc: '点击水面下竿，天气和时间影响收获', particle: 0 },
  { id: 'koi', name: '锦鲤池', mark: '鲤', desc: '点击投食，锦鲤会聚向食物', particle: 0 },
  { id: 'music_aurora', name: '音乐极光', mark: '光', desc: '极光波纹跟随音频频谱起伏', particle: 0 },
  { id: 'reflection', name: '水面倒影', mark: '影', desc: '桌面底部出现柔波倒影', particle: 0 },
  { id: 'vortex', name: '全屏旋焦', mark: '旋', desc: '中心清晰，四周旋转拖影', particle: 0 },
  { id: 'mist', name: '玻璃水雾', mark: '雾', desc: '移动鼠标擦清玻璃上的水雾', particle: 0 },
  { id: 'water_ripple', name: '水幕涟漪', mark: '涟', desc: '点击桌面荡开水波', particle: 0 },
  { id: 'daynight', name: '昼夜光影', mark: '昼', desc: '根据真实昼夜或本地时间改变色温', particle: 0 },
];
const ANIMS = [
  ['aurora', '极光流', 'anim-aurora-bg', '流动的极光渐变'], ['starfield', '星空', 'anim-stars-bg', '深空星点闪烁'],
  ['flow', '流光', 'anim-flow-bg', '缓慢流动的渐变'], ['sakura', '樱花夜', 'anim-sakura-bg', '夜色与花影'],
];
const WALL_LABELS = { 'builtin-aurora.jpg': '极光', 'builtin-rose.jpg': '玫瑰雾', 'builtin-ocean.jpg': '深海', 'builtin-dusk.jpg': '暮色山峦', 'builtin-neon.jpg': '霓虹网格', 'builtin-dawn.jpg': '晨雾' };
const BLEND_MODES = [['normal', '正常'], ['screen', '滤色'], ['overlay', '叠加'], ['multiply', '正片叠底'], ['lighten', '变亮'], ['soft-light', '柔光']];
const LAYER_MASKS = [['none', '无'], ['circle', '圆形'], ['rounded', '圆角'], ['linear', '线性渐变']];
const LAYER_KINDS = [['image', '图片'], ['video', '视频'], ['particle', '粒子'], ['ripple', '波纹'], ['audio', '音频响应']];
const DOCK_JS_EXAMPLE = `// Dock 自定义动画示例：呼吸光晕 + 底部装饰点
api.frame((t, dt) => {
  const glow = 16 + Math.sin(t * 2) * 8;
  bar.style.boxShadow = '0 12px 30px rgba(0,0,0,.38), 0 0 ' + glow + 'px rgba(112,165,255,.38)';
});
if (deco) {
  const dot = document.createElement('div');
  dot.style.cssText = 'position:absolute;left:50%;bottom:2px;width:6px;height:6px;margin-left:-3px;border-radius:50%;background:#70a5ff;box-shadow:0 0 12px #70a5ff;';
  deco.appendChild(dot);
}`;
const CURSORS = [
  { id: 'cjx-neon', name: '霓虹', desc: '粉紫描边与辉光', theme: { fill: '#fff', stroke: '#2a0f2e', accent: '#ff5d8f', glow: true } },
  { id: 'cjx-minimal', name: '极简', desc: '纯白填充与深色描边', theme: { fill: '#fff', stroke: '#111', accent: '#fff', glow: false } },
  { id: 'cjx-glass', name: '冰蓝玻璃', desc: '冰蓝半透明质感', theme: { fill: '#dff1ff', stroke: '#0c2b4a', accent: '#7fd4ff', glow: true } },
];
const CURSOR_KINDS = ['Arrow', 'Help', 'AppStarting', 'Wait', 'Crosshair', 'IBeam', 'NWPen', 'No', 'SizeNS', 'SizeWE', 'SizeNWSE', 'SizeNESW', 'SizeAll', 'UpArrow', 'Hand', 'Pin', 'Person'];
const CURSOR_HOTSPOTS = { Arrow: [8, 4], Help: [8, 4], AppStarting: [8, 4], Wait: [32, 32], Crosshair: [32, 32], IBeam: [32, 32], NWPen: [12, 52], No: [32, 32], SizeNS: [32, 32], SizeWE: [32, 32], SizeNWSE: [32, 32], SizeNESW: [32, 32], SizeAll: [32, 32], UpArrow: [32, 8], Hand: [30, 18], Pin: [32, 56], Person: [32, 12] };
const $ = (s) => document.querySelector(s);
const esc = (s) => String(s == null ? '' : s).replace(/[&<>"']/g, (c) => ({ '&': '&amp;', '<': '&lt;', '>': '&gt;', '"': '&quot;', "'": '&#39;' }[c]));
const cfg = () => CJX.state.config;
const effectDef = (id) => EFFECTS.find((e) => e.id === id);
const effectName = (id) => (effectDef(id) || {}).name || id;
const icon = (name) => `<svg viewBox="0 0 24 24">${ICONS[name] || ICONS.widgets}</svg>`;

CJX.send = (action, extra) => { try { window.ipc.postMessage(JSON.stringify(Object.assign({ action }, extra || {}))); } catch (_) {} };
CJX.onState = (state) => {
  const first = !CJX.state;
  CJX.state = state;
  if (first) { renderNav(); CJX.page = 'wallpaper'; }
  if (!META[CJX.page]) CJX.page = 'wallpaper';
  updateShell();
  renderPage();
  $('#version').textContent = 'v' + state.version;
  $('#layerStatus').textContent = state.layerSupported ? `桌面层运行中 · ${state.layerFps || 0} FPS` : '当前系统不支持动态桌面层';
};
CJX.onStats = (stats) => {
  if (!CJX.state) return;
  CJX.state.stats = stats;
  const h = CJX.history;
  ['cpu', 'ram', 'gpu', 'fps'].forEach((k) => { h[k].push(stats[k] || 0); if (h[k].length > 60) h[k].shift(); });
  if (CJX.page === 'monitor') updateStats();
  if (CJX.state.layerSupported) $('#layerStatus').textContent = `桌面层运行中 · ${stats.fps || 0} FPS`;
};
CJX.onDockRunning = () => {};
CJX.onWeatherSearch = (payload) => {
  CJX.searching = false;
  CJX.places = payload.results || [];
  CJX.searchError = payload.error || '';
  if (CJX.page === 'weather') renderPage();
};
CJX.toast = (msg) => {
  const el = $('#toast');
  el.textContent = msg;
  el.classList.add('show');
  clearTimeout(CJX.toastTimer);
  CJX.toastTimer = setTimeout(() => el.classList.remove('show'), 2400);
};
CJX.goto = (page) => {
  if (!META[page]) return;
  CJX.page = page;
  updateShell();
  renderPage();
  $('.content').scrollTop = 0;
};

function renderNav() {
  const html = NAV.map(([id, name]) => `<div class="nav-item" data-act="goto" data-page="${id}">${icon(id)}<span>${name}</span></div>`).join('');
  $('#nav').innerHTML = html;
  $('#navFoot').innerHTML = `<div class="nav-item" data-act="goto" data-page="settings">${icon('settings')}<span>设置</span></div><div class="author">作者：陈俊熹</div>`;
}
function updateShell() {
  document.querySelectorAll('.nav-item').forEach((el) => el.classList.toggle('active', el.dataset.page === CJX.page));
  const meta = META[CJX.page];
  $('#pageTitle').textContent = meta[0];
  $('#pageDesc').textContent = meta[1];
  $('#topTitle').textContent = meta[0];
}
function renderPage() {
  const fn = { wallpaper: pageWallpaper, scene: pageScene, widgets: pageWidgets, interact: pageInteract, dock: pageDock, weather: pageWeather, mods: pageMods, cursor: pageCursor, monitor: pageMonitor, settings: pageSettings }[CJX.page];
  $('#headActions').innerHTML = headActions()[CJX.page] || '';
  $('#page').innerHTML = fn ? fn() : '';
  $('#page').classList.remove('page-enter');
  void $('#page').offsetWidth;
  $('#page').classList.add('page-enter');
  afterRender();
}
function headActions() {
  return {
    wallpaper: '<button class="btn" data-act="pick-wall" data-kind="image">导入图片</button><button class="btn primary" data-act="pick-wall" data-kind="video">导入视频</button>',
    scene: '<button class="btn primary" data-act="scene-save">保存场景</button><button class="btn" data-act="scene-export">导出</button><button class="btn" data-act="scene-import">导入</button>',
    interact: '<button class="btn" data-act="save-preset">保存当前组合</button>',
    dock: '<button class="btn primary" data-act="dock-add">添加应用</button>',
    weather: '<button class="btn primary" data-act="weather-refresh">立即刷新</button>',
    mods: '<button class="btn" data-act="mods-restore">恢复默认</button><button class="btn danger" data-act="restart-explorer">重启资源管理器</button>',
    cursor: '<button class="btn" data-act="cursor-import">导入 CUR / ANI</button><button class="btn" data-act="cursor-export-pack">导出光标包</button><button class="btn ghost" data-act="cursor-restore">恢复系统默认</button>',
    settings: '<button class="btn danger" data-act="quit">退出 CJX desktop</button>',
  };
}
function section(title, sub, body, action = '') {
  return `<section class="section"><div class="section-head"><div><div class="section-title">${title}</div><div class="section-sub">${sub}</div></div>${action}</div>${body}</section>`;
}
function switchRow(path, title, desc, checked) {
  return `<div class="row"><div class="row-main"><div class="row-title">${title}</div><div class="row-sub">${desc}</div></div><label class="switch"><input type="checkbox" data-act="set" data-path="${path}" ${checked ? 'checked' : ''}><span></span></label></div>`;
}
function settingCard(path, title, desc, checked) {
  return `<div class="setting-card"><div><div class="sc-title">${title}</div><div class="sc-desc">${desc}</div></div><label class="switch"><input type="checkbox" data-act="set" data-path="${path}" ${checked ? 'checked' : ''}><span></span></label></div>`;
}
function rangeRow(path, title, min, max, step, value, unit = '', multiplier = 1) {
  const shown = Number(value) * multiplier;
  return `<div class="editor-row"><div class="editor-label">${title}</div><input type="range" min="${min}" max="${max}" step="${step}" value="${value}" data-act="set" data-path="${path}" data-number="1" data-unit="${unit}" data-multiplier="${multiplier}"><div class="editor-val">${Math.round(shown * 100) / 100}${unit}</div></div>`;
}
function selectRow(path, title, value, options) {
  return `<div class="editor-row"><div class="editor-label">${title}</div><select data-act="set" data-path="${path}">${options.map(([v, n]) => `<option value="${v}" ${value === v ? 'selected' : ''}>${n}</option>`).join('')}</select><div class="flex-space"></div></div>`;
}
function colorRow(path, title, value) {
  return `<div class="editor-row"><div class="editor-label">${title}</div><input type="color" data-act="set" data-path="${path}" value="${esc(value)}"><div class="flex-space"></div></div>`;
}
function layerNum(index, key, label, value, min, max, step) {
  return `<label class="prop-field">${label}<input class="text-input tiny" type="number" min="${min}" max="${max}" step="${step}" data-act="scene-layer" data-index="${index}" data-key="${key}" data-number="1" value="${Number(value ?? 0)}"></label>`;
}
function currentWallpaper() {
  const w = cfg().wallpaper;
  if (w.kind === 'anim') return (ANIMS.find((a) => a[0] === w.value) || [, '动态壁纸'])[1];
  if (w.kind === 'video') return '视频壁纸';
  return WALL_LABELS[w.value] || '自定义图片';
}

function pageWallpaper() {
  const w = cfg().wallpaper;
  const anim = ANIMS.map((a) => `<div class="wall-card"><div class="wall-thumb anim-thumb ${a[2]}"><span class="tag">程序动画</span>${w.kind === 'anim' && w.value === a[0] ? '<span class="active-tag">使用中</span>' : ''}</div><div class="wall-body"><div class="wall-name">${a[1]}<span class="kind">${a[3]}</span></div><button class="btn small primary" data-act="apply-wall" data-kind="anim" data-value="${a[0]}">应用壁纸</button></div></div>`).join('');
  const files = (CJX.state.wallpapers || []).map((f) => {
    const video = f.kind === 'video';
    return `<div class="wall-card"><div class="wall-thumb" style="${video ? '' : `background-image:url('${f.url}')`}">${video ? '<span class="video-mark">VIDEO</span>' : ''}<span class="tag">${video ? '视频' : f.builtin ? '内置图片' : '导入图片'}</span>${w.kind === f.kind && w.value === f.file ? '<span class="active-tag">使用中</span>' : ''}</div><div class="wall-body"><div class="wall-name">${esc(f.name)}<span class="kind">${video ? '循环播放，可调节速度与音量' : '桌面背景层实时显示'}</span></div><div class="wall-actions"><button class="btn small primary" data-act="apply-wall" data-kind="${f.kind}" data-value="${esc(f.file)}">应用</button>${video ? '' : `<button class="btn small" data-act="sys-wall" data-file="${esc(f.file)}">设为系统壁纸</button>`}${f.builtin ? '' : `<button class="btn small ghost" data-act="del-wall" data-file="${esc(f.file)}">删除</button>`}</div></div></div>`;
  }).join('');
  const controls = `<div class="settings-block">${selectRow('wallpaper.fit', '画面适配', w.fit, [['cover', '填充屏幕'], ['contain', '完整显示'], ['stretch', '拉伸'], ['center', '居中']])}${rangeRow('wallpaper.speed', '动画 / 视频速度', .2, 3, .1, w.speed, 'x')}${rangeRow('wallpaper.volume', '视频音量', 0, 1, .05, w.volume, '%', 100)}${switchRow('wallpaper.muted', '视频静音', '关闭静音后播放壁纸视频原声', w.muted)}${rangeRow('wallpaper.brightness', '亮度', 20, 180, 1, w.brightness, '%')}${rangeRow('wallpaper.contrast', '对比度', 20, 180, 1, w.contrast, '%')}${rangeRow('wallpaper.saturation', '饱和度', 0, 200, 1, w.saturation, '%')}${rangeRow('wallpaper.hue', '色相', -180, 180, 1, w.hue, '°')}${rangeRow('wallpaper.gamma', '伽马', 30, 220, 1, w.gamma, '%')}${switchRow('wallpaper.pause_fullscreen', '全屏应用时暂停', '检测到全屏前台应用时暂停视频和互动绘制', w.pause_fullscreen)}${switchRow('wallpaper.pause_battery', '使用电池时暂停', '断开电源后暂停动态壁纸以节省电量', w.pause_battery)}</div>`;
  return section('程序动画', '无需外部壁纸文件，实时渲染', `<div class="wall-grid">${anim}</div>`) + section('图片与视频', '支持 JPG、PNG、WebP、BMP、MP4 与 WebM', `<div class="wall-grid">${files}</div>`) + section('播放与画面', '所有修改立即同步到桌面', controls);
}

function pageScene() {
  const st = CJX.state, scene = cfg().scene || {}, mask = scene.mask || {};
  const wps = st.wallpapers || [];
  const scenes = st.scenes || [];
  const sceneList = scenes.length ? scenes.map((s) => `<div class="row"><div class="row-main"><div class="row-title">${esc(s.name)}</div><div class="row-sub">${esc(s.file)}</div></div><button class="btn small primary" data-act="scene-load" data-file="${esc(s.file)}">载入</button><button class="btn small ghost" data-act="scene-del" data-file="${esc(s.file)}">删除</button></div>`).join('') : '<div class="empty-state">还没有保存的场景。场景会保存壁纸、图层、蒙版、特效代码、Dock 与桌面组件等整套美化工程。</div>';
  const layerCards = (scene.layers || []).map((l, i) => {
    const isMedia = l.kind === 'image' || l.kind === 'video';
    let valueField = '';
    if (isMedia) {
      const opts = wps.filter((f) => (l.kind === 'video') === (f.kind === 'video')).map((f) => `<option value="${esc(f.file)}" ${f.file === l.value ? 'selected' : ''}>${esc(f.name)}</option>`).join('');
      valueField = `<div class="editor-row"><div class="editor-label">素材文件</div><select data-act="scene-layer" data-index="${i}" data-key="value">${l.value ? '' : '<option value="">未选择</option>'}${opts}</select><button class="btn small" data-act="scene-layer-pick" data-index="${i}">选择文件</button><div class="flex-space"></div></div>`;
    } else if (l.kind === 'particle') {
      const opts = EFFECTS.filter((e) => e.particle).map((e) => `<option value="${e.id}" ${e.id === l.value ? 'selected' : ''}>${e.name}</option>`).join('');
      valueField = `<div class="editor-row"><div class="editor-label">粒子效果</div><select data-act="scene-layer" data-index="${i}" data-key="value">${opts}</select><div class="flex-space"></div></div>`;
    }
    let props = '';
    if (isMedia) {
      props = `<div class="layer-props">
        ${layerNum(i, 'x', '左侧 %', l.x, 0, 100, 1)}${layerNum(i, 'y', '顶部 %', l.y, 0, 100, 1)}
        ${layerNum(i, 'w', '宽度 %', l.w, 1, 200, 1)}${layerNum(i, 'h', '高度 %', l.h, 1, 200, 1)}
        ${layerNum(i, 'opacity', '不透明度', l.opacity, 0, 1, 0.05)}${layerNum(i, 'rotation', '旋转 °', l.rotation, -180, 180, 1)}
        <label class="prop-field">混合模式<select data-act="scene-layer" data-index="${i}" data-key="blend">${BLEND_MODES.map(([v, n]) => `<option value="${v}" ${v === (l.blend || 'normal') ? 'selected' : ''}>${n}</option>`).join('')}</select></label>
        <label class="prop-field">图层蒙版<select data-act="scene-layer" data-index="${i}" data-key="mask">${LAYER_MASKS.map(([v, n]) => `<option value="${v}" ${v === (l.mask || 'none') ? 'selected' : ''}>${n}</option>`).join('')}</select></label>
      </div>`;
    } else if (l.kind === 'particle') {
      props = `<div class="layer-props">
        ${layerNum(i, 'count', '数量', l.count, 10, 320, 5)}${layerNum(i, 'speed', '速度', l.speed, 0.2, 3, 0.1)}
        ${layerNum(i, 'size', '尺寸', l.size, 0.4, 3, 0.1)}
        <label class="prop-field">颜色<input type="color" data-act="scene-layer" data-index="${i}" data-key="color" value="${esc(l.color || '#ffffff')}"></label>
      </div>`;
    } else if (l.kind === 'ripple') {
      props = `<div class="layer-props">
        ${layerNum(i, 'x', '中心 X %', l.x, 0, 100, 1)}${layerNum(i, 'y', '中心 Y %', l.y, 0, 100, 1)}
        ${layerNum(i, 'count', '波纹强度', l.count, 1, 10, 1)}${layerNum(i, 'speed', '频率', l.speed, 0.2, 4, 0.1)}
        ${layerNum(i, 'size', '持续时间', l.size, 0.5, 3, 0.1)}
        <label class="prop-field">颜色<input type="color" data-act="scene-layer" data-index="${i}" data-key="color" value="${esc(l.color || '#a8d8ff')}"></label>
      </div>`;
    } else if (l.kind === 'audio') {
      props = `<div class="layer-props">
        ${layerNum(i, 'x', '中心 X %', l.x, 0, 100, 1)}${layerNum(i, 'y', '中心 Y %', l.y, 0, 100, 1)}
        ${layerNum(i, 'w', '宽度 %', l.w, 5, 100, 1)}${layerNum(i, 'h', '高度 %', l.h, 3, 60, 1)}
        ${layerNum(i, 'opacity', '不透明度', l.opacity, 0, 1, 0.05)}
      </div>`;
    }
    return `<div class="layer-card">
      <div class="layer-head">
        <input class="text-input short" type="text" data-act="scene-layer" data-index="${i}" data-key="name" value="${esc(l.name)}">
        <select data-act="scene-layer" data-index="${i}" data-key="kind">${LAYER_KINDS.map(([v, n]) => `<option value="${v}" ${v === l.kind ? 'selected' : ''}>${n}</option>`).join('')}</select>
        <label class="mini-check"><input type="checkbox" data-act="scene-layer" data-index="${i}" data-key="visible" ${l.visible ? 'checked' : ''}>显示</label>
        <div class="flex-space"></div>
        <button class="btn small ghost" data-act="scene-layer-move" data-index="${i}" data-dir="-1" ${i === 0 ? 'disabled' : ''}>上移</button>
        <button class="btn small ghost" data-act="scene-layer-move" data-index="${i}" data-dir="1" ${i === (scene.layers || []).length - 1 ? 'disabled' : ''}>下移</button>
        <button class="btn small ghost" data-act="scene-layer-remove" data-index="${i}">删除</button>
      </div>
      ${valueField}${props}
    </div>`;
  }).join('') || '<div class="empty-state">还没有叠加图层。点击右上角按钮添加图片、视频、粒子、波纹或音频响应图层。</div>';
  const effects = (scene.custom_effects || []).map((e, i) => `<div class="effect-editor">
      <div class="layer-head">
        <span class="lang-badge">${esc((e.lang || 'js').toUpperCase())}</span>
        <input class="text-input short" type="text" id="ceName${i}" value="${esc(e.name || '')}">
        <select id="ceLang${i}">${[['js', 'JS 实时渲染'], ['hlsl', 'HLSL 像素着色器'], ['cpp', 'C++ 特效']].map(([v, n]) => `<option value="${v}" ${v === (e.lang || 'js') ? 'selected' : ''}>${n}</option>`).join('')}</select>
        <label class="switch"><input type="checkbox" data-act="custom-effect-toggle" data-index="${i}" ${e.enabled ? 'checked' : ''}><span></span></label>
        <div class="flex-space"></div>
        <button class="btn small primary" data-act="custom-effect-save" data-index="${i}">保存</button>
        <button class="btn small" data-act="custom-effect-check" data-index="${i}">检查 / 编译</button>
        <button class="btn small ghost" data-act="custom-effect-del" data-index="${i}">删除</button>
      </div>
      <textarea class="code-editor" id="ceCode${i}" spellcheck="false">${esc(e.code || '')}</textarea>
      ${e.check ? `<div class="check-line">${esc(e.check)}</div>` : ''}
    </div>`).join('') || '<div class="empty-state">还没有自定义特效。可新增 JS、HLSL 或 C++ 特效。</div>';
  const sceneSection = section('场景文件', '保存、导出或再次导入整套美化工程（.cjxscene）', `<div class="settings-block">${sceneList}</div>`);
  const layerSection = section('图层叠加', '在壁纸之上叠加图片、视频、粒子、波纹与音频响应特效', layerCards, '<div class="chip-row"><button class="btn small" data-act="scene-layer-add" data-kind="image">+ 图片</button><button class="btn small" data-act="scene-layer-add" data-kind="video">+ 视频</button><button class="btn small" data-act="scene-layer-add" data-kind="particle">+ 粒子</button><button class="btn small" data-act="scene-layer-add" data-kind="ripple">+ 波纹</button><button class="btn small" data-act="scene-layer-add" data-kind="audio">+ 音频响应</button></div>');
  const maskSection = section('蒙版', '对壁纸与叠加图层整体应用蒙版', `<div class="settings-block">${selectRow('scene.mask.kind', '蒙版类型', mask.kind || 'none', [['none', '无'], ['vignette', '暗角'], ['circle', '圆形聚焦'], ['linear', '线性渐变'], ['rounded', '圆角窗口']])}${rangeRow('scene.mask.feather', '羽化程度', 0, 100, 1, mask.feather ?? 45, '%')}${rangeRow('scene.mask.angle', '线性角度', 0, 360, 1, mask.angle ?? 180, '°')}${rangeRow('scene.mask.radius', '圆角半径', 0, 50, 1, mask.radius ?? 18, '')}</div>`);
  const effectSection = section('自定义特效编辑器', 'JS 特效在桌面层实时绘制；HLSL 调用系统 D3DCompile 检查语法，C++ 调用本机 MSVC 编译器检查语法；源码随场景保存与导出', effects, '<div class="chip-row"><button class="btn small" data-act="custom-effect-add" data-lang="js">+ JS</button><button class="btn small" data-act="custom-effect-add" data-lang="hlsl">+ HLSL</button><button class="btn small" data-act="custom-effect-add" data-lang="cpp">+ C++</button></div>');
  return sceneSection + layerSection + maskSection + effectSection + '<div class="notice">提示：JS 自定义特效可访问 ctx、W、H、now、dt、level、audio、mouse、api，每帧执行并自动隔离错误。HLSL / C++ 源码会完整保存到场景文件中，便于继续开发或随场景导出。</div>';
}

function pageWidgets() {
  const c = cfg().cards;
  const cards = [
    ['clock', '时钟', '大号时间与日期'], ['calendar', '农历日历', '公历、农历与常见节日'], ['weather', '天气', '真实温度、地点与气象数据'],
    ['monitor', '系统状态', 'CPU、内存、GPU 与帧率'], ['countdown', '倒计时', '目标日期与剩余时间'], ['notes', '便签', '在桌面记录文字'],
    ['todo', '待办清单', '每行一项，点击切换完成'], ['app_folder', '应用文件夹', '显示所选文件夹中的应用与快捷方式'], ['music', '正在播放', '本地音乐、进度与 LRC 歌词'], ['dynamic_island', '顶部灵动岛', '音乐与系统状态聚合显示'],
  ];
  const grid = cards.map(([k, n, d]) => settingCard(`cards.${k}`, n, d, c[k])).join('');
  const music = cfg().music;
  const content = `<div class="settings-block"><div class="row"><div class="row-main"><div class="row-title">倒计时名称与目标时间</div><div class="row-sub">目标时间使用本机时区</div></div><input class="text-input short" type="text" data-act="set" data-path="cards.countdown_title" value="${esc(c.countdown_title)}"><input class="text-input" type="datetime-local" data-act="set" data-path="cards.countdown_target" value="${esc(c.countdown_target)}"></div><div class="row column"><div class="row-title">便签内容</div><textarea data-act="set" data-path="cards.notes_text" placeholder="记录一些内容">${esc(c.notes_text)}</textarea></div><div class="row column"><div class="row-title">待办事项</div><textarea data-act="set" data-path="cards.todo_text" placeholder="每行一项">${esc(c.todo_text)}</textarea></div><div class="row"><div class="row-main"><div class="row-title">应用文件夹路径</div><div class="row-sub">显示文件夹、EXE、LNK、URL、BAT 与 CMD 项目</div></div><input class="text-input path" type="text" data-act="set" data-path="cards.folder_path" value="${esc(c.folder_path)}" placeholder="例如 D:\\Apps"><button class="btn small" data-act="open-folder">打开</button></div><div class="row"><div class="row-main"><div class="row-title">音乐与歌词</div><div class="row-sub">${music.track ? esc(music.title || music.track) : '尚未选择音乐'}${music.lyrics ? ' · 已载入歌词' : ''}</div></div><button class="btn small" data-act="pick-music">选择音乐</button><button class="btn small" data-act="pick-lyrics">选择歌词</button><button class="btn small ghost" data-act="clear-music">清除</button></div></div>`;
  return section('组件材质与布局', '组件可直接在桌面拖动，位置会自动保存', `<div class="settings-block">${selectRow('cards.material', '默认材质', c.material, [['glass', '液态玻璃'], ['dark', '深色'], ['light', '白色']])}${rangeRow('cards.scale', '组件缩放', .7, 1.5, .05, c.scale, 'x')}${switchRow('cards.clock24', '24 小时制', '关闭后使用 12 小时制', c.clock24)}</div>`) + section('显示组件', '按需开启，所有组件共享所选材质', `<div class="settings-grid">${grid}</div>`) + section('组件内容', '文本在失去焦点或按回车后保存', content);
}

function pageInteract() {
  const c = cfg().effects;
  const cards = EFFECTS.map((e) => {
    const on = c.active.includes(e.id);
    return `<div class="effect-card ${on ? 'on' : ''}"><div class="effect-mark">${e.mark}</div><div class="effect-info"><div class="effect-name">${e.name}<label class="switch"><input type="checkbox" data-act="effect-toggle" data-effect="${e.id}" ${on ? 'checked' : ''}><span></span></label></div><div class="effect-desc">${e.desc}</div>${e.particle ? `<button class="link-btn" data-act="effect-select" data-effect="${e.id}">调整粒子参数</button>` : ''}</div></div>`;
  }).join('');
  const selected = effectDef(CJX.effectSel) || EFFECTS[0];
  const saved = CJX.state.config.effects.opts[selected.id] || {};
  const d = selected.def || [100, 1, 1, '#ffffff'];
  const o = { count: saved.count ?? d[0], speed: saved.speed ?? d[1], size: saved.size ?? d[2], color: saved.color ?? d[3] };
  const chips = EFFECTS.filter((e) => e.particle).map((e) => `<button class="chip ${e.id === selected.id ? 'on' : ''}" data-act="effect-select" data-effect="${e.id}">${e.name}</button>`).join('');
  const editor = `<div class="settings-block"><div class="editor-row"><div class="editor-label">粒子类型</div><div class="chip-row">${chips}</div></div><div class="editor-row"><div class="editor-label">数量</div><input type="range" min="10" max="320" step="5" value="${o.count}" data-act="effect-opt" data-effect="${selected.id}" data-key="count" data-unit=""><div class="editor-val">${o.count}</div></div><div class="editor-row"><div class="editor-label">速度</div><input type="range" min=".2" max="3" step=".1" value="${o.speed}" data-act="effect-opt" data-effect="${selected.id}" data-key="speed" data-unit="x"><div class="editor-val">${o.speed}x</div></div><div class="editor-row"><div class="editor-label">尺寸</div><input type="range" min=".4" max="3" step=".1" value="${o.size}" data-act="effect-opt" data-effect="${selected.id}" data-key="size" data-unit="x"><div class="editor-val">${o.size}x</div></div><div class="editor-row"><div class="editor-label">颜色</div><input type="color" value="${o.color}" data-act="effect-opt" data-effect="${selected.id}" data-key="color"><div class="editor-val">${o.color}</div></div></div>`;
  const presets = (CJX.state.config.presets || []).map((p, i) => `<div class="row"><div class="row-main"><div class="row-title">${esc(p.name)}</div><div class="row-sub">${(p.active || []).map(effectName).join(' · ') || '空组合'}</div></div><button class="btn small" data-act="preset-apply" data-index="${i}">应用</button><button class="btn small ghost" data-act="preset-del" data-index="${i}">删除</button></div>`).join('') || '<div class="empty-state">暂无保存的组合</div>';
  return section('互动与氛围效果', '可叠加开启；天气联动开启时，天气类效果由实时气象接管', `<div class="effect-grid">${cards}</div>`) + section('音频与粒子参数', '音频律动使用 WASAPI 捕获系统播放声音，不保存音频数据', switchRow('effects.audio', '系统音频律动', '为节奏光点、音乐极光和星尘圣诞树提供实时频谱', c.audio) + editor) + section('我的组合', '保存当前效果、粒子参数和音频开关', `<div class="settings-block">${presets}</div>`);
}

function pageDock() {
  const d = cfg().dock;
  const icons = d.apps.map((a) => `<div class="dp-icon" title="${esc(a.name)}">${a.icon ? `<img src="/icons/${a.icon}">` : esc(a.name.slice(0, 1))}</div>`).join('') + (d.recycle_bin ? '<div class="dp-icon recycle">回</div>' : '');
  const rows = d.apps.map((a, i) => `<div class="row"><div class="dp-icon small-icon">${a.icon ? `<img src="/icons/${a.icon}">` : esc(a.name.slice(0, 1))}</div><div class="row-main"><div class="row-title">${esc(a.name)}</div><div class="row-sub">${esc(a.path)}</div></div><button class="btn small ghost" data-act="dock-move" data-from="${i}" data-to="${i - 1}" ${i === 0 ? 'disabled' : ''}>上移</button><button class="btn small ghost" data-act="dock-move" data-from="${i}" data-to="${i + 1}" ${i === d.apps.length - 1 ? 'disabled' : ''}>下移</button><button class="btn small" data-act="dock-launch" data-index="${i}">打开</button><button class="btn small ghost" data-act="dock-remove" data-index="${i}">移除</button></div>`).join('') || '<div class="empty-state">点击右上角添加 EXE 或快捷方式</div>';
  const settings = `<div class="settings-block">${switchRow('dock.enabled', '显示 Dock', '关闭后保留应用列表', d.enabled)}${selectRow('dock.position', '屏幕位置', d.position, [['bottom', '底部'], ['top', '顶部'], ['left', '左侧'], ['right', '右侧']])}${selectRow('dock.theme', 'Dock 材质', d.theme, [['glass', '液态玻璃'], ['dark', '深色'], ['light', '白色']])}${rangeRow('dock.icon_size', '图标大小', 32, 64, 2, d.icon_size, 'px')}${rangeRow('dock.spacing', '图标间距', 0, 28, 1, d.spacing ?? 9, 'px')}${rangeRow('dock.magnify', '悬停放大', 1, 2, .05, d.magnify, 'x')}${rangeRow('dock.opacity', '背景不透明度', .3, 1, .05, d.opacity, '%', 100)}${selectRow('dock.hover_anim', '悬停动画', d.hover_anim || 'magnify', [['magnify', '鱼眼放大'], ['bounce', '上浮弹跳'], ['glow', '发光'], ['none', '无']])}${selectRow('dock.click_anim', '点击动画', d.click_anim || 'bounce', [['bounce', '弹跳'], ['pulse', '脉冲'], ['ring', '光环'], ['none', '无']])}${switchRow('dock.idle_anim', '闲置呼吸动画', 'Dock 静止时轻微浮动，保持桌面灵动感', d.idle_anim)}${switchRow('dock.autohide', '自动隐藏', '鼠标离开后收起，靠近后展开', d.autohide)}${switchRow('dock.show_labels', '始终显示名称', '在图标旁显示应用名称', d.show_labels)}${switchRow('dock.running_indicator', '运行指示器', '根据 Windows 进程列表标记正在运行的应用', d.running_indicator)}${switchRow('dock.recycle_bin', '显示回收站', '在 Dock 末尾添加系统回收站入口', d.recycle_bin)}</div>`;
  const jsBlock = `<div class="settings-block"><div class="row column"><div class="row-title">Dock 自定义 JS 动画与装饰</div><div class="row-sub">代码在 Dock 页面中运行，可操作 bar 与 deco 元素，或通过 api.frame((time, dt) =&gt; {...}) 注册逐帧动画。保存后立即生效。</div><textarea id="dockJs" class="code-editor" spellcheck="false" placeholder="// 例如：api.frame((t) => { bar.style.filter = 'hue-rotate(' + (t * 30) + 'deg)'; });">${esc(d.custom_js || '')}</textarea><div class="button-row"><button class="btn small primary" data-act="dock-js-save">保存并运行</button><button class="btn small" data-act="dock-js-example">填入示例</button><button class="btn small ghost" data-act="dock-js-clear">清空</button></div></div></div>`;
  return `<div class="dock-preview"><div class="dp-bar ${esc(d.theme)}">${icons || '<div class="dp-icon">+</div>'}</div></div>` + section('外观与行为', '修改后立即贴边并更新 Dock 窗口', settings) + section('自定义 JS 动画', '使用 JavaScript 为 Dock 编写动画和装饰效果', jsBlock) + section('应用列表', `${d.apps.length} 个应用，可排序、打开或移除`, `<div class="settings-block">${rows}</div>`);
}

function pageWeather() {
  const w = CJX.state.weather || {};
  const c = cfg().weather;
  const place = [w.city, w.region, w.country].filter(Boolean).filter((v, i, a) => a.indexOf(v) === i).join(' · ') || '尚未定位';
  const updated = w.updated ? new Date(w.updated * 1000).toLocaleString('zh-CN', { hour12: false }) : '尚未更新';
  const current = `<div class="weather-hero ${w.is_day ? 'day' : 'night'}"><div><div class="weather-place">${esc(place)}</div><div class="weather-temp">${w.ok ? Math.round(w.temperature) + '°' : '--'}</div><div class="weather-condition">${esc(w.condition || '等待天气数据')}</div>${w.loading ? '<div class="weather-loading">正在更新天气...</div>' : ''}</div><div class="weather-details"><div>体感温度<b>${w.ok ? Math.round(w.apparent) + '°C' : '--'}</b></div><div>相对湿度<b>${w.ok ? w.humidity + '%' : '--'}</b></div><div>风速<b>${w.ok ? w.wind_speed + ' km/h' : '--'}</b></div><div>最低 / 最高<b>${w.ok ? Math.round(w.temp_min) + '° / ' + Math.round(w.temp_max) + '°' : '--'}</b></div></div></div>${w.error ? `<div class="error-box">${esc(w.error)}</div>` : ''}<div class="hint">数据来源：${esc(w.source || 'Open-Meteo')} · 自动定位：ipwho.is（备用 ipapi.co） · 更新时间：${updated}</div>`;
  const results = CJX.searching ? '<div class="empty-state">正在搜索城市...</div>' : CJX.searchError ? `<div class="error-box">${esc(CJX.searchError)}</div>` : CJX.places.length ? CJX.places.map((p, i) => `<button class="place-row" data-act="weather-city" data-index="${i}"><span>${esc(p.name)}</span><small>${esc([p.admin, p.country].filter(Boolean).join(' · '))} · ${p.latitude.toFixed(2)}, ${p.longitude.toFixed(2)}</small></button>`).join('') : '<div class="empty-state">输入城市名称后搜索，例如“北京”或“Shanghai”</div>';
  const controls = `<div class="settings-block">${switchRow('weather.enabled', '启用真实天气', '后台定时联网更新，主窗口隐藏后仍然运行', c.enabled)}${switchRow('weather.sync_effects', '天气联动桌面', '自动切换雨雪、雷电、雾、冰雹、沙尘、结霜与晴夜星尘', c.sync_effects)}${switchRow('weather.auto_location', '自动定位', '通过 IP 获取大致城市；关闭后可手动选择城市', c.auto_location)}${selectRow('weather.refresh_minutes', '自动刷新间隔', String(c.refresh_minutes), [['5', '每 5 分钟'], ['15', '每 15 分钟'], ['30', '每 30 分钟'], ['60', '每 60 分钟']])}</div>`;
  const search = `<div class="search-row"><input class="text-input" id="weatherQuery" type="text" placeholder="输入城市名称" value="${esc(!c.auto_location ? c.city : '')}"><button class="btn primary" data-act="weather-search">搜索城市</button></div><div class="place-list">${results}</div>`;
  return current + section('实时联动', '开启联动后，天气效果会替代手动天气效果，其他互动效果保持不变', controls) + section('搜索城市', '选择结果后会关闭自动定位并立即更新天气', search) + '<div class="notice">天气功能仅在启用时发送定位与气象请求，不上传壁纸、音乐、便签或其他本地文件。IP 定位属于大致位置，城市搜索可获得更准确结果。</div>';
}

function pageMods() {
  const a = cfg().appearance, m = cfg().mods;
  const sysInfo = CJX.state.system || {};
  const win11 = !!sysInfo.win11 || (sysInfo.build || 0) >= 22000;
  const versionText = `${sysInfo.name || 'Windows'} ${sysInfo.display || ''} (Build ${sysInfo.build || '--'})`.trim();
  const appearance = [
    ['appearance.dark', '深色模式', 'Windows 应用与系统界面深色主题', a.dark], ['appearance.transparency', '透明效果', 'Windows 亚克力与透明效果', a.transparency],
    ['appearance.desktop_icons', '显示桌面图标', '显示或隐藏桌面图标', a.desktop_icons], ['appearance.taskbar_autohide', '任务栏自动隐藏', '鼠标离开后自动收起任务栏', a.taskbar_autohide],
    ['appearance.taskbar_transparent', '任务栏透明', '透明模糊任务栏，部分系统版本可能不支持', a.taskbar_transparent],
  ].map((x) => settingCard(...x)).join('');
  const tint = `<div class="settings-block">
    ${switchRow('appearance.taskbar_tint', '任务栏底色与透明度', '为任务栏应用自定义底色和透明度（Windows 10 / 11 可用）', a.taskbar_tint)}
    ${colorRow('appearance.taskbar_color', '任务栏底色', a.taskbar_color)}
    ${rangeRow('appearance.taskbar_opacity', '任务栏不透明度', 0, 100, 1, a.taskbar_opacity ?? 60, '%')}
    ${win11 ? switchRow('appearance.start_tint', '开始菜单底色', '为开始菜单应用自定义底色（Windows 11 选项）', a.start_tint) + colorRow('appearance.start_color', '开始菜单底色', a.start_color) + rangeRow('appearance.start_opacity', '开始菜单不透明度', 0, 100, 1, a.start_opacity ?? 70, '%') + switchRow('appearance.notify_tint', '通知中心底色', '为通知中心 / 控制中心应用自定义底色（Windows 11 选项）', a.notify_tint) + colorRow('appearance.notify_color', '通知中心底色', a.notify_color) + rangeRow('appearance.notify_opacity', '通知中心不透明度', 0, 100, 1, a.notify_opacity ?? 70, '%') : `<div class="row"><div class="row-main"><div class="row-title">开始菜单与通知中心着色</div><div class="row-sub">当前系统为 ${esc(versionText)}，开始菜单 / 通知中心着色选项仅在 Windows 11 下提供；任务栏底色与透明效果仍可使用。</div></div></div>`}
  </div>`;
  const modList = [
    ['mods.file_extensions', '显示文件扩展名', '在资源管理器中显示完整文件名', m.file_extensions], ['mods.hidden_files', '显示隐藏文件', '显示当前用户可见的隐藏项目，不显示受保护系统文件', m.hidden_files],
    ...(win11 ? [
      ['mods.classic_menu', 'Windows 11 经典右键菜单', '恢复完整右键菜单；关闭后删除对应注册表项', m.classic_menu], ['mods.taskbar_left', '任务栏靠左对齐', 'Windows 11 任务栏图标左对齐；关闭后居中', m.taskbar_left],
      ['mods.disable_widgets', '隐藏任务栏小组件', '关闭任务栏小组件按钮', m.disable_widgets],
    ] : []),
    ['mods.disable_search', '关闭搜索框联网建议', '写入当前用户搜索建议策略，减少联网内容', m.disable_search],
    ['mods.fast_menu', '加快菜单显示', '将菜单等待时间设为 80ms；默认恢复 400ms', m.fast_menu], ['mods.snap_assist', '窗口贴靠与 Snap 辅助', '保留 Windows 窗口贴靠功能，关闭可禁用', m.snap_assist],
  ];
  const mods = modList.map((x) => settingCard(...x)).join('');
  return section('系统外观', `直接同步到当前 Windows 用户 · 当前系统：${versionText}`, `<div class="settings-grid">${appearance}</div>` + tint) + section('系统增强模组', '所有项目均可恢复，不需要管理员权限，不进行进程注入；可用选项随 Windows 版本变化', `<div class="settings-grid">${mods}</div>`) + '<div class="notice">开始菜单与通知中心底色通过系统窗口合成与强调色尽力实现，部分 Windows 版本可能仅对任务栏生效；修改后若未立即变化，可点击右上角“重启资源管理器”或重新登录。重启资源管理器会关闭并重新打开 Explorer 窗口，请先保存正在进行的文件操作。</div>';
}

function pageCursor() {
  const c = cfg().cursor;
  const cards = CURSORS.map((s) => `<div class="cursor-card ${c.scheme === s.id ? 'on' : ''}"><div class="cursor-preview"><canvas width="64" height="64" data-cursor-kind="Arrow" data-scheme="${s.id}"></canvas></div><div class="cursor-name">${s.name}</div><div class="cursor-desc">${s.desc}</div><button class="btn small ${c.scheme === s.id ? 'ghost' : 'primary'}" data-act="cursor-scheme" data-scheme="${s.id}">${c.scheme === s.id ? '已应用' : '应用完整方案'}</button></div>`).join('');
  const img = CJX.state.cursorImage;
  const custom = `<div class="custom-cursor"><div class="custom-preview" id="customPreview">${img ? `<img src="${img}"><span class="hotspot" id="hotspotDot"></span>` : '<div class="empty">选择透明 PNG 图片<br>点击图片设置热点</div>'}</div><div class="custom-copy"><div class="hint">热点是光标实际点击的位置。图片方案会替换“正常选择”和“链接选择”，原始指针设置会保存并可恢复。</div><div class="button-row"><button class="btn primary" data-act="cursor-pick">选择图片</button><button class="btn" data-act="cursor-apply-custom" ${img ? '' : 'disabled'}>生成并应用</button></div></div></div>`;
  const videoUrl = CJX.state.cursorVideoUrl;
  const video = `<div class="custom-cursor"><div class="custom-preview video-preview" id="videoPreview">${videoUrl ? `<video src="${videoUrl}" muted playsinline preload="auto"></video><span class="hotspot" id="hotspotDotVideo"></span>` : '<div class="empty">选择 MP4 / WebM 视频<br>点击预览设置热点</div>'}</div><div class="custom-copy"><div class="hint">从视频中提取多帧并合成为 Windows 动画光标（.ani）。${CJX.state.cursorVideoName ? `当前素材：${esc(CJX.state.cursorVideoName)}` : '支持 MP4、WebM、MOV 等常见格式。'}</div><div class="button-row"><button class="btn primary" data-act="cursor-pick-video">选择视频</button><button class="btn" id="videoApplyBtn" data-act="cursor-video-apply" ${videoUrl ? '' : 'disabled'}>生成并应用动画光标</button></div><div class="hint" id="videoStatus"></div></div></div>`;
  const imported = c.scheme === 'imported' ? `<div class="success-box">当前使用导入指针：${esc(c.imported_file)}</div>` : '';
  const videoActive = c.scheme === 'video' ? `<div class="success-box">当前使用视频动画指针：${esc(c.imported_file)}</div>` : '';
  const feedback = `<div class="settings-block">${switchRow('cursor.click_feedback', '点击反馈动画', '点击鼠标时在指针位置播放反馈动画（独立透明窗口，不拦截点击）', c.click_feedback)}${selectRow('cursor.click_style', '反馈样式', c.click_style || 'ripple', [['ripple', '水波涟漪'], ['glow', '柔光扩散'], ['ring', '光环']])}${colorRow('cursor.click_color', '反馈颜色', c.click_color || '#70a5ff')}</div>`;
  const options = `<div class="settings-block">${rangeRow('cursor.base_size', '指针基准大小', 16, 64, 1, c.base_size, 'px')}${switchRow('cursor.trails', '鼠标轨迹', '使用 Windows 原生短轨迹；互动页另有桌面光绘效果', c.trails)}${switchRow('cursor.shadow', '指针阴影', '开启 Windows 指针阴影', c.shadow)}${switchRow('cursor.precision', '提高指针精确度', 'Windows 原生指针加速选项', c.precision)}</div>`;
  return section('完整指针方案', '生成并应用 17 类 Windows 指针', `<div class="cursor-grid">${cards}</div>`) + section('导入 Windows 指针', '支持 CUR 静态指针与 ANI 动画指针，应用到正常选择和链接选择', `<button class="btn primary" data-act="cursor-import">选择 CUR / ANI 文件</button>${imported}`) + section('从图片生成', '支持 PNG、JPG、WebP 与 BMP', `<div class="card padded">${custom}</div>`) + section('从视频生成动画光标', '提取视频帧并合成为 .ani 动画光标，可设置热点', `<div class="card padded">${video}</div>${videoActive}`) + section('点击反馈动画', '在指针位置显示水波、柔光或光环反馈', feedback) + section('系统指针选项', '仅影响当前用户，可随时恢复默认指针', options);
}

function pageMonitor() {
  const s = CJX.state.stats || {};
  const card = (id, label, value, unit) => `<div class="stat-card"><div class="stat-top">${label}<span>实时</span></div><div class="stat-value"><span id="${id}">${value}</span><small>${unit}</small></div><canvas class="spark" id="${id}Spark" width="300" height="42"></canvas></div>`;
  const c = cfg();
  const weather = CJX.state.weather || {};
  const weatherIds = ['rain', 'snow', 'thunder', 'fog', 'frost', 'hail', 'dust', 'cloud', 'star'];
  const active = (c.effects.active || []).filter((id) => !(c.weather.enabled && c.weather.sync_effects && weatherIds.includes(id)));
  if (c.weather.enabled && c.weather.sync_effects && weather.ok) active.push(...(weather.effects || []));
  const activeNames = [...new Set(active)].map(effectName).join(' · ');
  const current = `<div class="settings-block"><div class="row"><div class="row-main"><div class="row-title">当前壁纸</div><div class="row-sub">${currentWallpaper()}</div></div></div><div class="row"><div class="row-main"><div class="row-title">运行效果</div><div class="row-sub">${activeNames || '无'}${c.effects.audio ? ' · 音频律动' : ''}</div></div></div><div class="row"><div class="row-main"><div class="row-title">真实天气</div><div class="row-sub">${esc(weather.condition || '未更新')}</div></div></div><div class="row"><div class="row-main"><div class="row-title">Dock</div><div class="row-sub">${c.dock.enabled ? '运行中' : '已关闭'} · ${c.dock.apps.length} 个应用</div></div></div></div>`;
  return `<div class="stat-grid">${card('stCpu', 'CPU 占用', Number(s.cpu || 0).toFixed(1), '%')}${card('stRam', '内存占用', Number(s.ram || 0).toFixed(0), 'MB')}${card('stGpu', 'GPU 占用', s.gpu < 0 ? '--' : Number(s.gpu || 0).toFixed(1), '%')}${card('stFps', '桌面层帧率', String(s.fps || 0), 'FPS')}</div>` + section('当前运行状态', '统计每 1.5 秒刷新一次', current) + '<div class="notice">CPU 与内存统计 CJX desktop 进程自身；GPU 来自系统性能计数器，部分设备可能显示 --。暂停动态壁纸后帧率会下降，这是正常的节能行为。</div>';
}

function pageSettings() {
  const st = CJX.state;
  const general = `<div class="settings-block">${switchRow('general.autostart', '开机自动启动', '登录 Windows 后在后台运行，保持壁纸与 Dock', st.config.general.autostart || st.isAutostart)}<div class="row"><div class="row-main"><div class="row-title">数据目录</div><div class="row-sub">${esc(st.dataDir)}</div></div><button class="btn small" data-act="open-data">打开文件夹</button></div></div>`;
  const themes = `<div class="settings-block"><div class="row"><div class="row-main"><div class="row-title">导出 / 导入主题包</div><div class="row-sub">.cjxtheme 仅包含配置，不包含图片、音乐或其他本地文件</div></div><button class="btn small" data-act="theme-export">导出</button><button class="btn small" data-act="theme-import">导入</button></div><div class="row"><div class="row-main"><div class="row-title">恢复默认设置</div><div class="row-sub">重置壁纸、效果、组件、Dock 与系统模组，保留开机启动选项</div></div><button class="btn small danger" data-act="reset">恢复默认</button></div></div>`;
  const about = `<div class="about-card"><div class="about-logo">CJX</div><div class="about-copy"><div class="about-name">CJX desktop <span class="mini-tag">v${st.version}</span></div><div class="about-desc">作者：陈俊熹<br>动态场景与壁纸、真实天气、桌面组件、互动效果、Dock、系统模组、指针管理与点击反馈。<br>天气启用时仅联网获取位置和气象数据，其余个人内容保存在本机。</div></div><div class="about-actions"><button class="btn small" data-act="show-license">用户协议</button><button class="btn small ghost" data-act="quit">退出应用</button></div></div>`;
  const sysInfo = st.system || {};
  const requirements = `<div class="req-grid">
    <div class="req-card"><div class="req-title">最低配置</div><ul><li>系统：Windows 10 22H2 64 位</li><li>CPU：i3-8100 或同级别</li><li>内存：8 GB</li><li>显卡：UHD 630 同级别，支持 DirectX 11（feature level 11_0）</li><li>DirectX：11</li><li>磁盘：至少 1 GB 空闲；自行放置视频 / 壁纸需额外空间</li><li>网络：Steam、创意工坊需要联网</li></ul></div>
    <div class="req-card"><div class="req-title">推荐配置</div><ul><li>系统：Windows 11 64 位</li><li>CPU：i5-10400 / R5 3600 同级</li><li>内存：16 GB</li><li>显卡：GTX1650 / RX6400 同级</li><li>磁盘：预留 2 GB</li></ul></div>
  </div>
  <div class="settings-block" style="margin-top:10px"><div class="row"><div class="row-main"><div class="row-title">当前系统</div><div class="row-sub">${esc((sysInfo.name || 'Windows') + ' ' + (sysInfo.display || '') + '（Build ' + (sysInfo.build || '--') + '）')} · CPU：${esc(sysInfo.cpu || '未知')} · 内存：${Math.round(Number(sysInfo.ram_gb || 0))} GB</div></div></div></div>`;
  const materials = `<div class="settings-block">
    <div class="row"><div class="row-main"><div class="row-title">壁纸底材</div><div class="row-sub">图片、视频文件（常规图片、视频格式），可在“动态壁纸”或“场景工坊”导入</div></div></div>
    <div class="row"><div class="row-main"><div class="row-title">光标素材</div><div class="row-sub">.cur、.ani，或者图片 / 视频；可设置热点、点击反馈动画并导出光标包</div></div></div>
    <div class="row"><div class="row-main"><div class="row-title">自定义特效</div><div class="row-sub">支持 HLSL、C++ 编写效果（保存并检查语法）；Dock 动画与装饰使用 JS</div></div></div>
    <div class="row"><div class="row-main"><div class="row-title">导出保存</div><div class="row-sub">软件自有场景文件（.cjxscene）保存整套美化工程，光标包（.cjxpack）保存光标素材</div></div></div>
  </div>`;
  return section('常规', '程序配置与数据保存在当前用户目录', general) + section('主题包', '备份或迁移桌面配置', themes) + section('硬件与系统要求', '最低与推荐配置，运行前请确认系统满足要求', requirements) + section('素材文件要求', '自行准备的美化资源', materials) + section('关于', `CJX desktop ${st.version} · 作者：陈俊熹`, about);
}

function afterRender() {
  if (CJX.page === 'cursor') {
    document.querySelectorAll('canvas[data-cursor-kind]').forEach((cv) => {
      const scheme = CURSORS.find((s) => s.id === cv.dataset.scheme) || CURSORS[0];
      drawCursor(cv, cv.dataset.cursorKind, scheme.theme);
    });
    paintHotspot();
  }
  if (CJX.page === 'monitor') updateStats();
}
function updateStats() {
  const s = CJX.state.stats || {};
  const set = (id, value) => { const el = document.getElementById(id); if (el) el.textContent = value; };
  set('stCpu', Number(s.cpu || 0).toFixed(1)); set('stRam', Number(s.ram || 0).toFixed(0));
  set('stGpu', s.gpu < 0 ? '--' : Number(s.gpu || 0).toFixed(1)); set('stFps', String(s.fps || 0));
  spark('stCpuSpark', CJX.history.cpu, '#60a5fa', 100);
  spark('stRamSpark', CJX.history.ram, '#a78bfa', Math.max(80, Math.max(...CJX.history.ram, 1) * 1.3));
  spark('stGpuSpark', CJX.history.gpu.filter((v) => v >= 0), '#34d399', 100);
  spark('stFpsSpark', CJX.history.fps, '#fbbf24', 120);
}
function spark(id, data, color, max) {
  const cv = document.getElementById(id); if (!cv || data.length < 2) return;
  const ctx = cv.getContext('2d'), w = cv.width, h = cv.height;
  ctx.clearRect(0, 0, w, h);
  ctx.beginPath();
  data.forEach((v, i) => { const x = i * w / (data.length - 1), y = h - Math.min(h, v / max * h * .9); if (i) ctx.lineTo(x, y); else ctx.moveTo(x, y); });
  ctx.strokeStyle = color; ctx.lineWidth = 2; ctx.stroke();
  ctx.lineTo(w, h); ctx.lineTo(0, h); ctx.closePath();
  const g = ctx.createLinearGradient(0, 0, 0, h); g.addColorStop(0, color + '44'); g.addColorStop(1, color + '00'); ctx.fillStyle = g; ctx.fill();
}

function drawCursor(canvas, kind, theme) {
  const ctx = canvas.getContext('2d'); ctx.clearRect(0, 0, 64, 64); ctx.save();
  ctx.lineJoin = 'round'; ctx.lineCap = 'round'; ctx.fillStyle = theme.fill; ctx.strokeStyle = theme.stroke; ctx.lineWidth = 2.4;
  if (theme.glow) { ctx.shadowColor = theme.accent; ctx.shadowBlur = 6; }
  const path = new Path2D();
  if (['Arrow', 'Help', 'AppStarting'].includes(kind)) {
    path.moveTo(8, 4); path.lineTo(8, 46); path.lineTo(18, 36); path.lineTo(25, 52); path.lineTo(32, 49); path.lineTo(25, 33); path.lineTo(42, 32); path.closePath(); ctx.fill(path); ctx.stroke(path);
    if (kind === 'Help') { ctx.beginPath(); ctx.arc(44, 44, 10, 0, Math.PI * 2); ctx.fillStyle = theme.accent; ctx.fill(); ctx.fillStyle = '#fff'; ctx.font = 'bold 13px Segoe UI'; ctx.textAlign = 'center'; ctx.fillText('?', 44, 49); }
    if (kind === 'AppStarting') { ctx.beginPath(); ctx.arc(44, 44, 9, .4, Math.PI * 1.6); ctx.strokeStyle = theme.accent; ctx.lineWidth = 4; ctx.stroke(); }
  } else if (kind === 'Wait') {
    path.moveTo(18, 12); path.lineTo(46, 12); path.lineTo(34, 32); path.lineTo(46, 52); path.lineTo(18, 52); path.lineTo(30, 32); path.closePath(); ctx.fill(path); ctx.stroke(path);
  } else if (kind === 'Crosshair') {
    ctx.lineWidth = 3.4; ctx.beginPath(); ctx.moveTo(32, 8); ctx.lineTo(32, 24); ctx.moveTo(32, 40); ctx.lineTo(32, 56); ctx.moveTo(8, 32); ctx.lineTo(24, 32); ctx.moveTo(40, 32); ctx.lineTo(56, 32); ctx.stroke(); ctx.beginPath(); ctx.arc(32, 32, 3, 0, Math.PI * 2); ctx.fill();
  } else if (kind === 'IBeam') {
    path.moveTo(22, 10); path.lineTo(42, 10); path.lineTo(42, 15); path.lineTo(35, 15); path.lineTo(35, 49); path.lineTo(42, 49); path.lineTo(42, 54); path.lineTo(22, 54); path.lineTo(22, 49); path.lineTo(29, 49); path.lineTo(29, 15); path.lineTo(22, 15); path.closePath(); ctx.fill(path); ctx.stroke(path);
  } else if (kind === 'NWPen') {
    path.moveTo(12, 52); path.lineTo(16, 38); path.lineTo(44, 12); path.lineTo(52, 20); path.lineTo(26, 46); path.closePath(); ctx.fill(path); ctx.stroke(path);
  } else if (kind === 'No') {
    ctx.beginPath(); ctx.arc(32, 32, 21, 0, Math.PI * 2); ctx.fill(); ctx.stroke(); ctx.beginPath(); ctx.moveTo(17, 47); ctx.lineTo(47, 17); ctx.strokeStyle = theme.accent; ctx.lineWidth = 5; ctx.stroke();
  } else if (kind === 'UpArrow') {
    path.moveTo(32, 8); path.lineTo(48, 30); path.lineTo(38, 30); path.lineTo(38, 52); path.lineTo(26, 52); path.lineTo(26, 30); path.lineTo(16, 30); path.closePath(); ctx.fill(path); ctx.stroke(path);
  } else if (kind.startsWith('Size')) {
    const seg = (x1, y1, x2, y2) => { const ang = Math.atan2(y2 - y1, x2 - x1); ctx.beginPath(); ctx.moveTo(x1, y1); ctx.lineTo(x2, y2); ctx.stroke(); ctx.beginPath(); ctx.moveTo(x2, y2); ctx.lineTo(x2 - 10 * Math.cos(ang - .55), y2 - 10 * Math.sin(ang - .55)); ctx.lineTo(x2 - 10 * Math.cos(ang + .55), y2 - 10 * Math.sin(ang + .55)); ctx.closePath(); ctx.fill(); };
    ctx.lineWidth = 4; ctx.strokeStyle = theme.fill;
    if (['SizeNS', 'SizeAll'].includes(kind)) { seg(32, 32, 32, 8); seg(32, 32, 32, 56); }
    if (['SizeWE', 'SizeAll'].includes(kind)) { seg(32, 32, 8, 32); seg(32, 32, 56, 32); }
    if (['SizeNWSE', 'SizeAll'].includes(kind)) { seg(32, 32, 10, 10); seg(32, 32, 54, 54); }
    if (['SizeNESW', 'SizeAll'].includes(kind)) { seg(32, 32, 54, 10); seg(32, 32, 10, 54); }
  } else if (kind === 'Hand') {
    path.moveTo(20, 54); path.lineTo(20, 28); path.bezierCurveTo(20, 23, 27, 23, 27, 28); path.lineTo(27, 20); path.bezierCurveTo(27, 15, 34, 15, 34, 20); path.lineTo(34, 18); path.bezierCurveTo(34, 13, 41, 13, 41, 18); path.lineTo(41, 30); path.bezierCurveTo(41, 26, 48, 26, 48, 32); path.lineTo(48, 40); path.bezierCurveTo(48, 51, 41, 54, 34, 54); path.closePath(); ctx.fill(path); ctx.stroke(path);
  } else if (kind === 'Pin') {
    path.moveTo(32, 56); path.lineTo(20, 34); path.bezierCurveTo(12, 20, 24, 8, 32, 8); path.bezierCurveTo(40, 8, 52, 20, 44, 34); path.closePath(); ctx.fill(path); ctx.stroke(path); ctx.beginPath(); ctx.arc(32, 24, 6, 0, Math.PI * 2); ctx.strokeStyle = theme.accent; ctx.lineWidth = 3; ctx.stroke();
  } else if (kind === 'Person') {
    ctx.beginPath(); ctx.arc(32, 21, 9, 0, Math.PI * 2); ctx.fill(); ctx.stroke(); ctx.beginPath(); ctx.moveTo(14, 55); ctx.bezierCurveTo(14, 38, 50, 38, 50, 55); ctx.closePath(); ctx.fill(); ctx.stroke();
  }
  ctx.restore();
}
function paintHotspot() { document.querySelectorAll('#hotspotDot, #hotspotDotVideo, .hotspot').forEach((dot) => { dot.style.left = CJX.cursorHotspot.x * 100 + '%'; dot.style.top = CJX.cursorHotspot.y * 100 + '%'; }); }
function cursorData(id) {
  const scheme = CURSORS.find((s) => s.id === id); if (!scheme) return null;
  const canvas = document.createElement('canvas'); canvas.width = 64; canvas.height = 64;
  const images = {}, hotspots = {};
  CURSOR_KINDS.forEach((kind) => { drawCursor(canvas, kind, scheme.theme); images[kind] = canvas.toDataURL('image/png'); hotspots[kind] = CURSOR_HOTSPOTS[kind]; });
  return { images, hotspots };
}

function actionElement(target) { while (target && target !== document.body) { if (target.dataset && target.dataset.act) return target; target = target.parentElement; } return null; }
document.addEventListener('click', (e) => {
  const el = actionElement(e.target); if (!el) return;
  const act = el.dataset.act;
  if (act === 'goto') return CJX.goto(el.dataset.page);
  switch (act) {
    case 'apply-wall': CJX.send('apply_wallpaper', { kind: el.dataset.kind, value: el.dataset.value }); break;
    case 'pick-wall': CJX.send('pick_wallpaper', { kind: el.dataset.kind }); break;
    case 'sys-wall': CJX.send('set_system_wallpaper', { file: el.dataset.file }); break;
    case 'del-wall': if (confirm('确定删除这张导入的壁纸吗？')) CJX.send('delete_wallpaper', { file: el.dataset.file }); break;
    case 'effect-select': CJX.effectSel = el.dataset.effect; renderPage(); break;
    case 'save-preset': askText('保存当前效果组合', '输入组合名称', '我的桌面组合', (name) => CJX.send('preset_save', { name })); break;
    case 'preset-apply': CJX.send('preset_apply', { index: Number(el.dataset.index) }); break;
    case 'preset-del': CJX.send('preset_delete', { index: Number(el.dataset.index) }); break;
    case 'pick-music': CJX.send('pick_music'); break;
    case 'pick-lyrics': CJX.send('pick_lyrics'); break;
    case 'clear-music': CJX.send('clear_music'); break;
    case 'open-folder': CJX.send('open_folder'); break;
    case 'dock-add': CJX.send('dock_add'); break;
    case 'dock-remove': CJX.send('dock_remove', { index: Number(el.dataset.index) }); break;
    case 'dock-move': CJX.send('dock_move', { from: Number(el.dataset.from), to: Number(el.dataset.to) }); break;
    case 'dock-launch': CJX.send('dock_launch', { index: Number(el.dataset.index) }); break;
    case 'weather-refresh': CJX.send('weather_refresh'); CJX.toast('正在更新天气'); break;
    case 'weather-search': {
      const query = ($('#weatherQuery') || {}).value || '';
      if (!query.trim()) { CJX.toast('请输入城市名称'); break; }
      CJX.searching = true; CJX.searchError = ''; CJX.places = []; CJX.send('weather_search', { query }); renderPage(); break;
    }
    case 'weather-city': CJX.send('weather_set_city', { place: CJX.places[Number(el.dataset.index)] }); CJX.places = []; break;
    case 'mods-restore': CJX.send('mods_restore'); break;
    case 'restart-explorer': if (confirm('将关闭并重新启动 Windows 资源管理器，任务栏会短暂消失。请先保存文件操作。是否继续？')) CJX.send('restart_explorer'); break;
    case 'cursor-import': CJX.send('cursor_import_file'); break;
    case 'cursor-scheme': { const data = cursorData(el.dataset.scheme); if (data) CJX.send('cursor_apply', { scheme: el.dataset.scheme, images: data.images, hotspots: data.hotspots }); break; }
    case 'cursor-pick': CJX.send('cursor_pick_image'); break;
    case 'cursor-apply-custom': CJX.send('cursor_apply_custom', { x: CJX.cursorHotspot.x, y: CJX.cursorHotspot.y }); break;
    case 'cursor-pick-video': CJX.send('cursor_pick_video'); break;
    case 'cursor-video-apply': applyVideoCursor(); break;
    case 'cursor-export-pack': CJX.send('cursor_export_pack'); break;
    case 'cursor-restore': CJX.send('cursor_restore'); break;
    case 'scene-save': askText('保存场景', '输入场景名称', (cfg().scene && cfg().scene.name) || '我的场景', (name) => CJX.send('scene_save', { name })); break;
    case 'scene-load': CJX.send('scene_load', { file: el.dataset.file }); break;
    case 'scene-del': if (confirm('确定删除这个场景吗？')) CJX.send('scene_delete', { file: el.dataset.file }); break;
    case 'scene-export': CJX.send('scene_export'); break;
    case 'scene-import': CJX.send('scene_import'); break;
    case 'scene-layer-add': CJX.send('scene_layer_add', { kind: el.dataset.kind }); break;
    case 'scene-layer-pick': CJX.send('scene_layer_pick', { index: Number(el.dataset.index) }); break;
    case 'scene-layer-move': CJX.send('scene_layer_move', { index: Number(el.dataset.index), dir: Number(el.dataset.dir) }); break;
    case 'scene-layer-remove': CJX.send('scene_layer_remove', { index: Number(el.dataset.index) }); break;
    case 'custom-effect-add': CJX.send('custom_effect_add', { lang: el.dataset.lang }); break;
    case 'custom-effect-save': {
      const i = Number(el.dataset.index);
      const name = ($('#ceName' + i) || {}).value || '';
      const lang = ($('#ceLang' + i) || {}).value || 'js';
      const code = ($('#ceCode' + i) || {}).value || '';
      if (lang === 'js') {
        try { new Function('ctx', 'W', 'H', 'now', 'dt', 'level', 'audio', 'mouse', 'api', '"use strict";\n' + code); }
        catch (err) { CJX.toast('JS 语法错误：' + (err.message || err)); break; }
      }
      CJX.send('custom_effect_save', { index: i, name, lang, code });
      break;
    }
    case 'custom-effect-check': {
      const i = Number(el.dataset.index);
      const name = ($('#ceName' + i) || {}).value || '';
      const lang = ($('#ceLang' + i) || {}).value || 'js';
      const code = ($('#ceCode' + i) || {}).value || '';
      if (lang === 'js') {
        try { new Function('ctx', 'W', 'H', 'now', 'dt', 'level', 'audio', 'mouse', 'api', '"use strict";\n' + code); }
        catch (err) { CJX.toast('JS 语法错误：' + (err.message || err)); break; }
      }
      CJX.send('custom_effect_save', { index: i, name, lang, code });
      CJX.send('custom_effect_check', { index: i });
      CJX.toast(lang === 'hlsl' ? '正在调用 D3DCompile 检查 HLSL' : lang === 'cpp' ? '正在检查 C++ 语法' : 'JS 效果语法正确，已保存');
      break;
    }
    case 'custom-effect-del': if (confirm('确定删除这个自定义特效吗？')) CJX.send('custom_effect_delete', { index: Number(el.dataset.index) }); break;
    case 'dock-js-save': { const ta = $('#dockJs'); if (ta) { CJX.send('set', { path: 'dock.custom_js', value: ta.value }); CJX.toast('Dock 自定义 JS 已保存'); } break; }
    case 'dock-js-example': { const ta = $('#dockJs'); if (ta) ta.value = DOCK_JS_EXAMPLE; CJX.send('set', { path: 'dock.custom_js', value: DOCK_JS_EXAMPLE }); CJX.toast('已填入示例并保存'); break; }
    case 'dock-js-clear': { const ta = $('#dockJs'); if (ta) ta.value = ''; CJX.send('set', { path: 'dock.custom_js', value: '' }); CJX.toast('已清空 Dock 自定义 JS'); break; }
    case 'theme-export': CJX.send('theme_export'); break;
    case 'theme-import': CJX.send('theme_import'); break;
    case 'open-data': CJX.send('open_data_dir'); break;
    case 'show-license': showLicense(); break;
    case 'reset': if (confirm('确定恢复默认设置吗？桌面配置和系统模组将被重置。')) CJX.send('reset_defaults'); break;
    case 'quit': if (confirm('退出后桌面效果会关闭，确定退出 CJX desktop 吗？')) CJX.send('quit'); break;
  }
});
document.addEventListener('change', (e) => {
  const el = e.target, act = el.dataset.act;
  if (act === 'set') {
    let value = el.type === 'checkbox' ? el.checked : el.dataset.number ? Number(el.value) : el.value;
    if (el.dataset.path === 'weather.refresh_minutes') value = Number(value);
    CJX.send('set', { path: el.dataset.path, value });
  } else if (act === 'effect-toggle') CJX.send('effect_toggle', { effect: el.dataset.effect });
  else if (act === 'effect-opt') {
    const value = el.dataset.key === 'color' ? el.value : Number(el.value);
    CJX.send('effect_opt', { effect: el.dataset.effect, key: el.dataset.key, value });
  } else if (act === 'scene-layer') {
    const index = Number(el.dataset.index), key = el.dataset.key;
    const value = el.type === 'checkbox' ? el.checked : el.dataset.number ? Number(el.value) : el.value;
    CJX.send('scene_layer_update', { index, key, value });
  } else if (act === 'custom-effect-toggle') {
    CJX.send('custom_effect_toggle', { index: Number(el.dataset.index) });
  }
});
document.addEventListener('input', (e) => {
  const el = e.target;
  if (el.type !== 'range') return;
  const label = el.parentElement.querySelector('.editor-val'); if (!label) return;
  const multiplier = Number(el.dataset.multiplier || 1), unit = el.dataset.unit || '';
  label.textContent = Math.round(Number(el.value) * multiplier * 100) / 100 + unit;
});
document.addEventListener('keydown', (e) => {
  if (e.key === 'Enter' && e.target.id === 'weatherQuery') { e.preventDefault(); const btn = document.querySelector('[data-act="weather-search"]'); if (btn) btn.click(); }
});
document.addEventListener('mousedown', (e) => {
  const preview = e.target.closest('#customPreview, #videoPreview');
  if (!preview || !CJX.state || (!CJX.state.cursorImage && !CJX.state.cursorVideoUrl)) return;
  const pr = preview.getBoundingClientRect();
  const media = preview.querySelector('img, video');
  let r = pr;
  if (media) {
    const nw = media.videoWidth || media.naturalWidth || pr.width, nh = media.videoHeight || media.naturalHeight || pr.height;
    const scale = Math.min(pr.width / nw, pr.height / nh), w = nw * scale, h = nh * scale;
    r = { left: pr.left + (pr.width - w) / 2, top: pr.top + (pr.height - h) / 2, width: w, height: h };
  }
  CJX.cursorHotspot = { x: Math.max(0, Math.min(1, (e.clientX - r.left) / r.width)), y: Math.max(0, Math.min(1, (e.clientY - r.top) / r.height)) };
  paintHotspot();
});
function seekVideo(v, t) {
  return new Promise((resolve) => {
    let finished = false;
    const finish = () => { if (finished) return; finished = true; v.removeEventListener('seeked', finish); clearTimeout(timer); resolve(); };
    const timer = setTimeout(finish, 1500);
    v.addEventListener('seeked', finish);
    try { v.currentTime = t; } catch (_) { finish(); }
  });
}
function captureVideoFrames(url, count) {
  return new Promise((resolve, reject) => {
    const v = document.createElement('video');
    v.src = url; v.muted = true; v.playsInline = true; v.preload = 'auto';
    let done = false;
    const fail = (msg) => { if (done) return; done = true; reject(new Error(msg || '视频读取失败')); };
    v.onerror = () => fail('无法解码该视频，请尝试 MP4 / WebM');
    v.onloadedmetadata = async () => {
      try {
        const rawDur = Number.isFinite(v.duration) && v.duration > 0 ? v.duration : 2;
        const dur = Math.min(Math.max(rawDur, 0.2), 4);
        const canvas = document.createElement('canvas'); canvas.width = 64; canvas.height = 64;
        const ctx = canvas.getContext('2d');
        const frames = [];
        for (let i = 0; i < count; i++) {
          const t = Math.min(Math.max(0.02, dur * i / count), Math.max(0.02, rawDur - 0.03));
          await seekVideo(v, t);
          ctx.clearRect(0, 0, 64, 64);
          const vw = v.videoWidth || 64, vh = v.videoHeight || 64;
          const scale = Math.min(64 / vw, 64 / vh), dw = vw * scale, dh = vh * scale;
          ctx.drawImage(v, (64 - dw) / 2, (64 - dh) / 2, dw, dh);
          frames.push(canvas.toDataURL('image/png'));
        }
        if (!done) { done = true; resolve(frames); }
      } catch (err) { fail(err && err.message ? err.message : String(err)); }
    };
    v.load();
  });
}
async function applyVideoCursor() {
  const url = CJX.state && CJX.state.cursorVideoUrl;
  if (!url) { CJX.toast('请先选择视频'); return; }
  const btn = $('#videoApplyBtn'), status = $('#videoStatus');
  if (btn) { btn.disabled = true; btn.textContent = '正在提取视频帧...'; }
  if (status) status.textContent = '正在读取视频并提取 12 帧，请稍候...';
  try {
    const frames = await captureVideoFrames(url, 12);
    CJX.send('cursor_apply_video', { frames, x: CJX.cursorHotspot.x, y: CJX.cursorHotspot.y });
    CJX.toast('已提取 ' + frames.length + ' 帧，正在生成动画光标');
    if (status) status.textContent = '已发送 ' + frames.length + ' 帧，正在生成 .ani 并应用。';
  } catch (err) {
    const msg = err && err.message ? err.message : String(err);
    CJX.toast('视频帧提取失败：' + msg);
    if (status) status.textContent = '视频帧提取失败：' + msg;
  } finally {
    if (btn) { btn.disabled = false; btn.textContent = '生成并应用动画光标'; }
  }
}
function askText(title, desc, value, callback) {
  $('#modalTitle').textContent = title;
  $('#modalBody').innerHTML = `<p>${desc}</p><input type="text" id="modalInput" value="${esc(value)}">`;
  $('#modal').classList.remove('hidden');
  const input = $('#modalInput'); input.focus(); input.select();
  const close = () => $('#modal').classList.add('hidden');
  $('#modalOk').onclick = () => { const v = input.value.trim(); close(); if (v) callback(v); };
  $('#modalCancel').onclick = close;
}
function showLicense() {
  $('#modalTitle').textContent = 'CJX desktop 用户协议与隐私说明';
  $('#modalBody').innerHTML = '<div class="license"><p><b>1. 免费使用</b><br>CJX desktop 是免费软件，作者：陈俊熹。</p><p><b>2. 天气联网</b><br>启用真实天气时，程序会向 ipwho.is 请求大致位置（失败时备用 ipapi.co），并向 Open-Meteo 请求城市搜索、气象与沙尘数据。关闭真实天气后不会发起这些请求。壁纸、音乐、便签和待办内容不会上传。</p><p><b>3. 系统修改</b><br>系统模组、外观与指针功能会修改当前 Windows 用户设置，可使用恢复功能或在 Windows 设置中还原。本程序不注入或修改第三方进程。</p><p><b>4. 本地数据</b><br>配置和导入文件保存在 %LOCALAPPDATA%\\CJX desktop。音频律动只用于实时频谱计算，不保存或传输音频。</p><p><b>5. 素材责任</b><br>请确保自行导入的壁纸、音乐与指针素材来源合法。软件按“现状”提供，个别功能可能受 Windows 版本限制。</p></div>';
  $('#modalCancel').style.display = 'none'; $('#modalOk').textContent = '我知道了'; $('#modal').classList.remove('hidden');
  $('#modalOk').onclick = () => { $('#modal').classList.add('hidden'); $('#modalCancel').style.display = ''; $('#modalOk').textContent = '确定'; };
}
window.addEventListener('DOMContentLoaded', () => { renderNav(); CJX.send('ready'); });
window.CJX = CJX;
