const D = { state: null, cfg: null, menuIndex: -1 };
const $ = (s) => document.querySelector(s);
const esc = (s) => String(s == null ? '' : s).replace(/[&<>"']/g, (c) => ({ '&': '&amp;', '<': '&lt;', '>': '&gt;', '"': '&quot;', "'": '&#39;' }[c]));
function send(action, extra) { try { window.ipc.postMessage(JSON.stringify(Object.assign({ action }, extra || {}))); } catch (_) {} }

window.CJX = window.CJX || {};
CJX.onState = (state) => { D.state = state; D.cfg = state.config.dock; render(); };
CJX.onStats = () => {};
CJX.onDockRunning = (running) => {
  if (!D.state) return;
  const key = JSON.stringify(running || []);
  if (key === JSON.stringify(D.state.dockRunning || [])) return;
  D.state.dockRunning = running || [];
  render();
};
CJX.onAudio = () => {};
CJX.onPause = () => {};
CJX.onWeatherSearch = () => {};

function render() {
  const d = D.cfg;
  document.body.dataset.pos = d.position || 'bottom';
  document.body.dataset.theme = d.theme || 'glass';
  document.body.classList.toggle('autohide', !!d.autohide);
  document.body.classList.toggle('show-labels', !!d.show_labels);
  const bar = $('#bar');
  bar.style.setProperty('--icon', (d.icon_size || 46) + 'px');
  bar.style.setProperty('--opacity', Number(d.opacity ?? .82));
  bar.style.gap = Math.max(6, Math.round((d.icon_size || 46) * .2)) + 'px';
  const running = D.state.dockRunning || [];
  let html = (d.apps || []).map((a, i) => `
    <div class="item ${d.running_indicator && running[i] ? 'running' : ''}" data-index="${i}" data-name="${esc(a.name)}">
      <div class="icon-box">${a.icon ? `<img src="/icons/${a.icon}" alt="">` : esc((a.name || '?').slice(0, 1))}</div>
      <span class="item-label">${esc(a.name)}</span>
    </div>`).join('');
  if (d.recycle_bin) html += `<div class="item recycle" data-special="recycle" data-name="回收站"><div class="icon-box">回</div><span class="item-label">回收站</span></div>`;
  bar.innerHTML = html || '<div class="item empty" data-name="添加应用"><div class="icon-box">+</div></div>';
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
  const horizontal = ['bottom', 'top'].includes(d.position), cursor = horizontal ? e.clientX : e.clientY;
  items.forEach((el) => {
    const r = el.getBoundingClientRect(), center = horizontal ? r.left + r.width / 2 : r.top + r.height / 2;
    const t = Math.max(0, 1 - Math.abs(cursor - center) / (base * 2.4));
    el.style.transform = `scale(${(1 + (magnify - 1) * Math.pow(t, 1.5)).toFixed(3)})`;
    el.style.zIndex = String(1 + Math.round(t * 10));
  });
  const hovered = items.find((el) => { const r = el.getBoundingClientRect(); return e.clientX >= r.left && e.clientX <= r.right && e.clientY >= r.top && e.clientY <= r.bottom; });
  if (hovered) showTip(hovered); else hideTip();
});
$('#bar').addEventListener('mouseleave', () => { $('#bar').querySelectorAll('.item').forEach((el) => el.style.transform = ''); hideTip(); });
$('#bar').addEventListener('click', (e) => {
  const item = e.target.closest('.item'); if (!item) return;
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
