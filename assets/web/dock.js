const D = { state: null, cfg: null, menuIndex: -1, frames: [], appKey: '', jsKey: '' };
const $ = (s) => document.querySelector(s);
const esc = (s) => String(s == null ? '' : s).replace(/[&<>"']/g, (c) => ({ '&': '&amp;', '<': '&lt;', '>': '&gt;', '"': '&quot;', "'": '&#39;' }[c]));
function send(action, extra) { try { window.ipc.postMessage(JSON.stringify(Object.assign({ action }, extra || {}))); } catch (_) {} }

window.CJX = window.CJX || {};
CJX.onState = (state) => { D.state = state; D.cfg = state.config.dock; render(); };
CJX.onStats = () => {};
CJX.onDockRunning = (running) => {
  if (!D.state) return;
  const next = running || [];
  const key = JSON.stringify(next);
  if (key === JSON.stringify(D.state.dockRunning || [])) return;
  D.state.dockRunning = next;
  // 仅更新运行指示点，绝不重建 Dock DOM，避免点击应用后 Dock 闪烁/重开
  updateRunning();
};
CJX.onAudio = () => {};
CJX.onPause = () => {};
CJX.onWeatherSearch = () => {};

function updateRunning() {
  const d = D.cfg; if (!d) return;
  const running = (D.state && D.state.dockRunning) || [];
  $('#bar').querySelectorAll('.item[data-index]').forEach((el) => {
    const i = Number(el.dataset.index);
    el.classList.toggle('running', !!(d.running_indicator && running[i]));
  });
}
function render() {
  const d = D.cfg;
  document.body.dataset.pos = d.position || 'bottom';
  document.body.dataset.theme = d.theme || 'glass';
  document.body.dataset.hover = d.hover_anim || 'magnify';
  document.body.dataset.click = d.click_anim || 'bounce';
  document.body.classList.toggle('autohide', !!d.autohide);
  document.body.classList.toggle('show-labels', !!d.show_labels);
  document.body.classList.toggle('idle', !!d.idle_anim);
  const bar = $('#bar');
  bar.style.setProperty('--icon', (d.icon_size || 46) + 'px');
  bar.style.setProperty('--opacity', Number(d.opacity ?? .82));
  bar.style.gap = Math.max(0, d.spacing ?? 9) + 'px';
  // 只有应用列表结构变化时才重建节点；普通设置/运行状态变化全部原地更新，保持动画与自定义 JS 状态
  const apps = d.apps || [];
  const key = JSON.stringify([apps.map((a) => [a.name, a.icon]), !!d.recycle_bin, apps.length === 0]);
  if (key !== D.appKey) {
    D.appKey = key;
    let html = apps.map((a, i) => `
    <div class="item" data-index="${i}" data-name="${esc(a.name)}">
      <div class="icon-box">${a.icon ? `<img src="/icons/${a.icon}" alt="">` : esc((a.name || '?').slice(0, 1))}</div>
      <span class="item-label">${esc(a.name)}</span>
    </div>`).join('');
    if (d.recycle_bin) html += `<div class="item recycle" data-special="recycle" data-name="回收站"><div class="icon-box">回</div><span class="item-label">回收站</span></div>`;
    bar.innerHTML = html || '<div class="item empty" data-name="添加应用"><div class="icon-box">+</div></div>';
    D.jsKey = null;
  }
  updateRunning();
  const jsKey = ((d.custom_js) || '').trim();
  if (jsKey !== D.jsKey) {
    D.jsKey = jsKey;
    applyCustomJs();
  }
}
function applyCustomJs() {
  D.frames = [];
  const deco = $('#deco'); if (deco) deco.innerHTML = '';
  const code = ((D.cfg && D.cfg.custom_js) || '').trim();
  if (!code) return;
  const bar = $('#bar');
  const api = {
    bar, deco, body: document.body, cfg: D.cfg,
    iconSize: D.cfg.icon_size || 46, position: D.cfg.position || 'bottom',
    items: () => [...document.querySelectorAll('#bar .item')],
    frame: (fn) => { if (typeof fn === 'function') D.frames.push(fn); },
    setVar: (k, v) => bar.style.setProperty(k, v),
  };
  try { new Function('api', 'bar', 'deco', '"use strict";\n' + code)(api, bar, deco); }
  catch (err) { console.warn('Dock 自定义 JS 执行失败', err); }
  if (D.frames.length) startTick();
}
let lastTick = performance.now(), rafId = 0;
function startTick() {
  if (rafId) return;
  lastTick = performance.now();
  rafId = requestAnimationFrame(tick);
}
function tick(now) {
  rafId = 0;
  const dt = Math.min(.05, (now - lastTick) / 1000); lastTick = now;
  if (D.cfg && D.frames.length) {
    for (const fn of D.frames) { try { fn(now / 1000, dt, D.cfg); } catch (err) { console.warn('Dock 自定义动画失败', err); } }
    rafId = requestAnimationFrame(tick);
  }
}
function showTip(el) {
  if (!el || !el.dataset.name || document.body.classList.contains('show-labels')) return;
  const tip = $('#tip'), r = el.getBoundingClientRect(), pos = document.body.dataset.pos;
  tip.textContent = el.dataset.name;
  tip.style.left = Math.max(10, Math.min(innerWidth - 10, r.left + r.width / 2)) + 'px';
  if (pos === 'bottom') { tip.style.top = '2px'; tip.style.bottom = 'auto'; }
  else if (pos === 'top') { tip.style.top = 'auto'; tip.style.bottom = '2px'; }
  else { tip.style.top = Math.max(4, Math.min(innerHeight - 28, r.top)) + 'px'; tip.style.bottom = 'auto'; }
  tip.classList.add('show');
}
function hideTip() { $('#tip').classList.remove('show'); }

$('#bar').addEventListener('mousemove', (e) => {
  const d = D.cfg; if (!d) return;
  const items = [...$('#bar').querySelectorAll('.item')], base = d.icon_size || 46, magnify = Number(d.magnify ?? 1.5);
  const mode = d.hover_anim || 'magnify';
  const horizontal = ['bottom', 'top'].includes(d.position), cursor = horizontal ? e.clientX : e.clientY;
  let hovered = null;
  items.forEach((el) => {
    const r = el.getBoundingClientRect();
    const over = e.clientX >= r.left && e.clientX <= r.right && e.clientY >= r.top && e.clientY <= r.bottom;
    if (over) hovered = el;
    if (mode === 'magnify') {
      const center = horizontal ? r.left + r.width / 2 : r.top + r.height / 2;
      const t = Math.max(0, 1 - Math.abs(cursor - center) / (base * 2.4));
      el.style.transform = `scale(${(1 + (magnify - 1) * Math.pow(t, 1.5)).toFixed(3)})`;
      el.style.zIndex = String(1 + Math.round(t * 10));
    } else if (mode === 'bounce') {
      el.style.transform = over ? 'translateY(-10px) scale(1.14)' : '';
      el.style.zIndex = over ? '10' : '';
    } else if (mode === 'glow') {
      el.style.transform = over ? 'scale(1.08)' : '';
      el.classList.toggle('hover-glow', over);
      el.style.zIndex = over ? '10' : '';
    } else {
      el.style.transform = ''; el.style.zIndex = ''; el.classList.remove('hover-glow');
    }
  });
  if (hovered) showTip(hovered); else hideTip();
});
$('#bar').addEventListener('mouseleave', () => {
  $('#bar').querySelectorAll('.item').forEach((el) => { el.style.transform = ''; el.style.zIndex = ''; el.classList.remove('hover-glow'); });
  hideTip();
});
$('#bar').addEventListener('click', (e) => {
  const item = e.target.closest('.item'); if (!item) return;
  const mode = (D.cfg && D.cfg.click_anim) || 'bounce';
  if (mode !== 'none') {
    const cls = mode === 'pulse' ? 'click-pulse' : mode === 'ring' ? 'click-ring' : 'click-bounce';
    item.classList.remove('click-bounce', 'click-pulse', 'click-ring');
    void item.offsetWidth;
    item.classList.add(cls);
    setTimeout(() => item.classList.remove(cls), 480);
  }
  if (item.dataset.special === 'recycle') return send('dock_recycle');
  if (item.classList.contains('empty')) return send('open_main', { page: 'dock' });
  const index = Number(item.dataset.index); if (!Number.isNaN(index)) send('dock_launch', { index });
});
$('#bar').addEventListener('contextmenu', (e) => {
  e.preventDefault();
  const item = e.target.closest('.item'); if (!item) return;
  if (item.dataset.special || item.classList.contains('empty')) return send('open_main', { page: 'dock' });
  D.menuIndex = Number(item.dataset.index);
  const menu = $('#menu'); menu.classList.remove('hidden');
  menu.style.left = Math.min(e.clientX, innerWidth - 174) + 'px';
  menu.style.top = Math.max(4, Math.min(e.clientY, innerHeight - 116)) + 'px';
});
$('#menu').addEventListener('click', (e) => {
  const item = e.target.closest('.menu-item'); if (!item) return;
  $('#menu').classList.add('hidden');
  if (item.dataset.cmd === 'open') send('dock_launch', { index: D.menuIndex });
  else if (item.dataset.cmd === 'remove') send('dock_remove', { index: D.menuIndex });
  else if (item.dataset.cmd === 'settings') send('open_main', { page: 'dock' });
});
document.addEventListener('click', (e) => { if (!e.target.closest('#menu')) $('#menu').classList.add('hidden'); });
document.addEventListener('contextmenu', (e) => { if (!e.target.closest('#bar')) { e.preventDefault(); $('#menu').classList.add('hidden'); } });
send('ready');
