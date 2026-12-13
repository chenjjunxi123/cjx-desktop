/* CJX dock */
const D = { state: null, cfg: null, menuIndex: -1, entering: false };
const $ = (s) => document.querySelector(s);
const esc = (s) => String(s == null ? '' : s).replace(/[&<>"']/g, (c) => ({ '&': '&amp;', '<': '&lt;', '>': '&gt;', '"': '&quot;', "'": '&#39;' }[c]));

function send(action, extra) {
  try { window.ipc.postMessage(JSON.stringify(Object.assign({ action }, extra || {}))); } catch (e) {}
}

window.CJX = window.CJX || {};
CJX.onState = function (state) {
  D.state = state;
  D.cfg = state.config.dock;
  render();
};

function render() {
  const d = D.cfg;
  document.body.dataset.pos = d.position || 'bottom';
  document.body.classList.toggle('autohide', !!d.autohide);
  const bar = $('#bar');
  bar.style.setProperty('--icon', (d.icon_size || 46) + 'px');
  bar.style.gap = Math.max(6, Math.round((d.icon_size || 46) * 0.22)) + 'px';
  bar.style.background = `rgba(24,20,34,${Number(d.opacity ?? 0.82)})`;
  const apps = d.apps || [];
  if (!apps.length) {
    bar.innerHTML = '<div class="item" style="opacity:.5">＋</div>';
    return;
  }
  bar.innerHTML = apps.map((a, i) => `
    <div class="item" data-index="${i}" data-name="${esc(a.name)}">
      ${a.icon ? `<img src="/icons/${a.icon}" alt="">` : esc((a.name || '?').slice(0, 1))}
    </div>`).join('');
}

function showTip(el) {
  const tip = $('#tip');
  tip.textContent = el.dataset.name;
  const r = el.getBoundingClientRect();
  const pos = document.body.dataset.pos;
  tip.style.transform = 'translateX(-50%)';
  tip.style.left = Math.max(10, Math.min(innerWidth - 10, r.left + r.width / 2)) + 'px';
  if (pos === 'bottom') { tip.style.top = '3px'; tip.style.bottom = 'auto'; }
  else if (pos === 'top') { tip.style.top = 'auto'; tip.style.bottom = '3px'; }
  else { tip.style.top = 'auto'; tip.style.bottom = Math.max(3, innerHeight - r.top + 5) + 'px'; }
  tip.classList.add('show');
}

function hideTip() {
  $('#tip').classList.remove('show');
}

$('#bar').addEventListener('mousemove', (e) => {
  const d = D.cfg;
  if (!d) return;
  const items = [...$('#bar').querySelectorAll('.item')];
  const base = d.icon_size || 46;
  const magnify = Number(d.magnify ?? 1.5);
  const rect = $('#bar').getBoundingClientRect();
  const horizontal = d.position === 'bottom' || d.position === 'top';
  const cursor = horizontal ? e.clientX : e.clientY;
  items.forEach((el) => {
    const r = el.getBoundingClientRect();
    const center = horizontal ? r.left + r.width / 2 : r.top + r.height / 2;
    const dist = Math.abs(cursor - center);
    const t = Math.max(0, 1 - dist / (base * 2.4));
    const scale = 1 + (magnify - 1) * Math.pow(t, 1.5);
    el.style.transform = `scale(${scale.toFixed(3)})`;
    el.style.zIndex = String(1 + Math.round(t * 10));
  });
  const hovered = items.find((el) => {
    const r = el.getBoundingClientRect();
    return e.clientX >= r.left && e.clientX <= r.right && e.clientY >= r.top && e.clientY <= r.bottom;
  });
  if (hovered) showTip(hovered);
  else hideTip();
});

$('#bar').addEventListener('mouseleave', () => {
  $('#bar').querySelectorAll('.item').forEach((el) => { el.style.transform = ''; });
  hideTip();
});

$('#bar').addEventListener('click', (e) => {
  const item = e.target.closest('.item');
  if (!item) return;
  const index = Number(item.dataset.index);
  if (Number.isNaN(index)) return;
  send('dock_launch', { index });
});

$('#bar').addEventListener('contextmenu', (e) => {
  e.preventDefault();
  const item = e.target.closest('.item');
  if (!item) return;
  D.menuIndex = Number(item.dataset.index);
  const menu = $('#menu');
  menu.classList.remove('hidden');
  const mw = 170, mh = 110;
  menu.style.left = Math.min(e.clientX, innerWidth - mw - 6) + 'px';
  menu.style.top = Math.max(4, Math.min(e.clientY, innerHeight - mh - 6)) + 'px';
});

$('#menu').addEventListener('click', (e) => {
  const item = e.target.closest('.menu-item');
  if (!item) return;
  $('#menu').classList.add('hidden');
  if (item.dataset.cmd === 'open') send('dock_launch', { index: D.menuIndex });
  else if (item.dataset.cmd === 'remove') send('dock_remove', { index: D.menuIndex });
  else if (item.dataset.cmd === 'settings') send('open_main', { page: 'dock' });
});

document.addEventListener('click', (e) => {
  if (!e.target.closest('#menu')) $('#menu').classList.add('hidden');
});

document.addEventListener('contextmenu', (e) => {
  if (!e.target.closest('#bar')) {
    e.preventDefault();
    $('#menu').classList.add('hidden');
  }
});

window.CJX = window.CJX;
send('ready');
