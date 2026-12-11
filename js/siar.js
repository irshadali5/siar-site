(function () {
  var raf = null;
  var resizeBound = false;
  var mediaBound = false;
  var visBound = false;
  var MOON_PATH = 'M12 3c-4.97 0-9 4.03-9 9s4.03 9 9 9 9-4.03 9-9c0-.46-.04-.92-.1-1.36-.98 1.37-2.58 2.26-4.4 2.26-2.98 0-5.4-2.42-5.4-5.4 0-1.81.89-3.42 2.26-4.4-.44-.06-.9-.1-1.36-.1z';
  var SUN_PATH = 'M12 7a5 5 0 1 0 0 10 5 5 0 0 0 0-10zm0-5a1 1 0 0 1 1 1v2a1 1 0 1 1-2 0V3a1 1 0 0 1 1-1zm0 16a1 1 0 0 1 1 1v2a1 1 0 1 1-2 0v-2a1 1 0 0 1 1-1zm9-7a1 1 0 0 1-1 1h-2a1 1 0 1 1 0-2h2a1 1 0 0 1 1 1zM5 12a1 1 0 0 1-1 1H2a1 1 0 1 1 0-2h2a1 1 0 0 1 1 1zm13.66 6.66a1 1 0 0 1-1.41 0l-1.42-1.42a1 1 0 1 1 1.42-1.41l1.41 1.41a1 1 0 0 1 0 1.42zM7.76 7.76a1 1 0 0 1-1.42 0L4.93 6.34a1 1 0 0 1 1.41-1.41l1.42 1.41a1 1 0 0 1 0 1.42zm9.9-1.42-1.42 1.42a1 1 0 1 1-1.41-1.42l1.41-1.41a1 1 0 1 1 1.42 1.41zM7.76 16.24l-1.42 1.42a1 1 0 1 1-1.41-1.42l1.41-1.41a1 1 0 1 1 1.42 1.41z';

  function readStoredTheme() {
    try {
      var v = localStorage.getItem('siar-theme');
      return v === 'light' || v === 'dark' ? v : null;
    } catch (e) {
      return null;
    }
  }

  function writeStoredTheme(val) {
    try {
      if (val) localStorage.setItem('siar-theme', val);
      else localStorage.removeItem('siar-theme');
    } catch (e) {}
  }

  function getSystemTheme() {
    return window.matchMedia && window.matchMedia('(prefers-color-scheme: light)').matches ? 'light' : 'dark';
  }

  function getActiveTheme() {
    return readStoredTheme() || getSystemTheme();
  }

  function syncThemeUI() {
    var theme = getActiveTheme();
    var saved = readStoredTheme();
    if (saved) {
      document.documentElement.dataset.theme = saved;
    } else {
      delete document.documentElement.dataset.theme;
    }
    var icon = document.getElementById('themeIcon');
    if (icon) {
      var p = icon.querySelector('path');
      if (p) p.setAttribute('d', theme === 'light' ? MOON_PATH : SUN_PATH);
    }
    var btn = document.getElementById('btnToggleTheme');
    if (btn) {
      btn.setAttribute('title', theme === 'light' ? 'Switch to Dark Mode' : 'Switch to Light Mode');
      btn.setAttribute('aria-pressed', theme === 'light' ? 'true' : 'false');
    }
    var meta = document.getElementById('themeColorMeta');
    if (meta) {
      meta.setAttribute('content', theme === 'light' ? '#f8fafc' : '#090b10');
    }
  }

  function syncActiveNav() {
    var path = window.location.pathname || '/';
    var morePaths = ['/simulator', '/plugins', '/verify', '/infra', '/roadmap', '/offline', '/pipeline', '/portal'];
    var isMore = morePaths.some(function (p) { return path === p || path.indexOf(p + '/') === 0; });

    document.querySelectorAll('.nav-link, .mobile-tab[href], .mobile-sheet-item[href]').forEach(function (el) {
      var href = el.getAttribute('href');
      var active = href === '/'
        ? path === '/'
        : (path === href || path.indexOf(href + '/') === 0);
      if (active) {
        el.classList.add('active');
        el.setAttribute('aria-current', 'page');
      } else {
        el.classList.remove('active');
        el.removeAttribute('aria-current');
      }
    });

    var moreBtn = document.getElementById('mobileMoreBtn');
    if (moreBtn) {
      moreBtn.classList.toggle('active', isMore);
    }
  }

  function closeMobileSheet() {
    var sheet = document.getElementById('mobileSheet');
    var scrim = document.getElementById('mobileSheetScrim');
    if (sheet) sheet.classList.remove('open');
    if (scrim) scrim.classList.remove('open');
    document.body.classList.remove('sheet-open');
  }

  function openMobileSheet() {
    var sheet = document.getElementById('mobileSheet');
    var scrim = document.getElementById('mobileSheetScrim');
    if (sheet) sheet.classList.add('open');
    if (scrim) scrim.classList.add('open');
    document.body.classList.add('sheet-open');
  }

  function bindCopyButtons() {
    document.querySelectorAll('.copy-btn').forEach(function (btn) {
      if (btn.dataset.b) return;
      btn.dataset.b = 1;
      btn.onclick = function () {
        var text = btn.getAttribute('data-copy');
        if (!text && btn.closest('.code-box')) {
          var first = btn.closest('.code-box').querySelector('span, code');
          text = first ? first.textContent.trim() : '';
        }
        if (!text || !navigator.clipboard) return;
        navigator.clipboard.writeText(text).then(function () {
          var orig = btn.textContent;
          btn.textContent = 'Copied';
          setTimeout(function () { btn.textContent = orig; }, 1600);
        }).catch(function () {});
      };
    });
  }

  function setupCanvas() {
    if (raf) {
      cancelAnimationFrame(raf);
      raf = null;
    }
    var c = document.getElementById('meshCanvas');
    if (!c) return;
    var ctx = c.getContext('2d');
    var d = window.devicePixelRatio || 1;
    var r = c.getBoundingClientRect();
    var w = Math.max(260, r.width);
    var h = Math.max(180, r.height);
    c.width = w * d;
    c.height = h * d;
    ctx.setTransform(d, 0, 0, d, 0, 0);

    var isLight = getActiveTheme() === 'light';
    var nodes = [
      { x: w * 0.16, y: h * 0.3, vx: 0.22, vy: 0.15, l: 'RELAY-01', c: isLight ? '#0d9488' : '#5eead4' },
      { x: w * 0.42, y: h * 0.22, vx: -0.18, vy: 0.2, l: 'GATEWAY', c: isLight ? '#4f46e5' : '#818cf8' },
      { x: w * 0.72, y: h * 0.28, vx: 0.15, vy: -0.16, l: 'BLE-PEER', c: isLight ? '#059669' : '#34d399' },
      { x: w * 0.25, y: h * 0.72, vx: 0.19, vy: -0.14, l: 'DTN-NODE', c: isLight ? '#0d9488' : '#5eead4' },
      { x: w * 0.56, y: h * 0.62, vx: -0.16, vy: -0.19, l: 'QUIC-HUB', c: isLight ? '#4f46e5' : '#818cf8' },
      { x: w * 0.84, y: h * 0.68, vx: -0.21, vy: 0.14, l: 'LORA-915', c: isLight ? '#d97706' : '#fbbf24' }
    ];
    var t = 0;
    var reducedMotion = window.matchMedia && window.matchMedia('(prefers-reduced-motion: reduce)').matches;

    function draw() {
      ctx.clearRect(0, 0, w, h);
      if (!reducedMotion) t += 0.018;
      var lightNow = getActiveTheme() === 'light';
      for (var i = 0; i < nodes.length; i++) {
        var n = nodes[i];
        n.x += n.vx;
        n.y += n.vy;
        if (n.x < 28 || n.x > w - 42) n.vx *= -1;
        if (n.y < 24 || n.y > h - 24) n.vy *= -1;
      }
      var maxDist = Math.min(190, w * 0.45);
      for (var a = 0; a < nodes.length; a++) {
        for (var b2 = a + 1; b2 < nodes.length; b2++) {
          var dist = Math.hypot(nodes[a].x - nodes[b2].x, nodes[a].y - nodes[b2].y);
          if (dist < maxDist) {
            ctx.strokeStyle = (lightNow ? 'rgba(13,148,136,' : 'rgba(94,234,212,') + (1 - dist / maxDist) * 0.42 + ')';
            ctx.lineWidth = 1.2;
            ctx.beginPath();
            ctx.moveTo(nodes[a].x, nodes[a].y);
            ctx.lineTo(nodes[b2].x, nodes[b2].y);
            ctx.stroke();
            if ((a + b2) % 2 === 0) {
              var p = (t + a * 0.3) % 1;
              ctx.fillStyle = lightNow ? '#0d9488' : '#5eead4';
              ctx.beginPath();
              ctx.arc(
                nodes[a].x + (nodes[b2].x - nodes[a].x) * p,
                nodes[a].y + (nodes[b2].y - nodes[a].y) * p,
                2.3,
                0,
                Math.PI * 2
              );
              ctx.fill();
            }
          }
        }
      }
      for (var k = 0; k < nodes.length; k++) {
        var nd = nodes[k];
        ctx.fillStyle = nd.c;
        ctx.beginPath();
        ctx.arc(nd.x, nd.y, 5, 0, Math.PI * 2);
        ctx.fill();
        ctx.fillStyle = lightNow ? 'rgba(15,23,42,.82)' : 'rgba(241,245,249,.72)';
        ctx.font = '10px ui-monospace,monospace';
        ctx.fillText(nd.l, nd.x + 9, nd.y + 3);
      }
      if (!reducedMotion && !document.hidden) {
        raf = requestAnimationFrame(draw);
      }
    }
    draw();
  }

  function boot() {
    syncThemeUI();
    syncActiveNav();
    bindCopyButtons();
    closeMobileSheet();

    var b = document.getElementById('btnToggleTheme');
    if (b && !b.dataset.b) {
      b.dataset.b = 1;
      b.onclick = function () {
        var next = getActiveTheme() === 'light' ? 'dark' : 'light';
        // Follow system again when user toggles back to OS preference
        writeStoredTheme(next === getSystemTheme() ? null : next);
        syncThemeUI();
        setupCanvas();
      };
    }

    if (!mediaBound && window.matchMedia) {
      mediaBound = true;
      var mq = window.matchMedia('(prefers-color-scheme: light)');
      if (mq.addEventListener) {
        mq.addEventListener('change', function () {
          if (!readStoredTheme()) {
            syncThemeUI();
            setupCanvas();
          }
        });
      }
    }

    var m = document.getElementById('mobileMenuBtn');
    var l = document.getElementById('navLinks');
    if (m && l && !m.dataset.b) {
      m.dataset.b = 1;
      m.onclick = function (e) {
        e.stopPropagation();
        l.classList.toggle('open');
      };
      l.addEventListener('click', function () {
        l.classList.remove('open');
      });
      document.addEventListener('click', function (e) {
        if (l.classList.contains('open') && !l.contains(e.target) && e.target !== m) {
          l.classList.remove('open');
        }
      });
    }
    if (l) l.classList.remove('open');

    var moreBtn = document.getElementById('mobileMoreBtn');
    var sheetClose = document.getElementById('mobileSheetClose');
    var scrim = document.getElementById('mobileSheetScrim');
    if (moreBtn && !moreBtn.dataset.b) {
      moreBtn.dataset.b = 1;
      moreBtn.onclick = openMobileSheet;
    }
    if (sheetClose && !sheetClose.dataset.b) {
      sheetClose.dataset.b = 1;
      sheetClose.onclick = closeMobileSheet;
    }
    if (scrim && !scrim.dataset.b) {
      scrim.dataset.b = 1;
      scrim.onclick = closeMobileSheet;
    }

    var docsToggle = document.getElementById('docsSidebarToggle');
    var docsSidebar = document.getElementById('docsSidebar');
    if (docsToggle && docsSidebar && !docsToggle.dataset.b) {
      docsToggle.dataset.b = 1;
      docsToggle.onclick = function () {
        var isOpen = docsSidebar.classList.toggle('open');
        docsToggle.setAttribute('aria-expanded', isOpen ? 'true' : 'false');
      };
    }

    setupCanvas();
    if (!resizeBound) {
      resizeBound = true;
      var timer;
      window.addEventListener('resize', function () {
        clearTimeout(timer);
        timer = setTimeout(setupCanvas, 150);
      });
    }
    if (!visBound) {
      visBound = true;
      document.addEventListener('visibilitychange', function () {
        if (document.hidden && raf) { cancelAnimationFrame(raf); raf = null; }
        else if (!document.hidden) setupCanvas();
      });
    }
  }

  document.addEventListener('DOMContentLoaded', boot);
  document.addEventListener('htmx:afterSwap', boot);
})();
