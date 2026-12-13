(function () {
  // 滚动淡入
  var items = document.querySelectorAll('.rv');
  if ('IntersectionObserver' in window) {
    var io = new IntersectionObserver(function (entries) {
      entries.forEach(function (e) {
        if (e.isIntersecting) {
          e.target.classList.add('in');
          io.unobserve(e.target);
        }
      });
    }, { threshold: 0.12, rootMargin: '0px 0px -40px 0px' });
    items.forEach(function (el) { io.observe(el); });
  } else {
    items.forEach(function (el) { el.classList.add('in'); });
  }

  // 点击截图放大
  var lb = document.getElementById('lb');
  var lbImg = lb ? lb.querySelector('img') : null;
  document.querySelectorAll('.shot img').forEach(function (img) {
    img.addEventListener('click', function () {
      if (!lb || !lbImg) return;
      lbImg.src = img.src;
      lbImg.alt = img.alt || '';
      lb.classList.add('on');
    });
  });
  if (lb) {
    lb.addEventListener('click', function () { lb.classList.remove('on'); });
    document.addEventListener('keydown', function (e) {
      if (e.key === 'Escape') lb.classList.remove('on');
    });
  }
})();
