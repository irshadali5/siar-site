(function () {
  var rafId = null;

  function initThemeToggle() {
    if (localStorage.getItem('siar-oled') === '1') {
      document.body.classList.add('oled-mode');
    }
    var btn = document.getElementById('btnToggleOled');
    if (btn && !btn.dataset.bound) {
      btn.dataset.bound = '1';
      btn.addEventListener('click', function () {
        document.body.classList.toggle('oled-mode');
        localStorage.setItem('siar-oled', document.body.classList.contains('oled-mode') ? '1' : '0');
      });
    }
  }

  function initMobileNav() {
    var toggle = document.getElementById('mobileMenuBtn');
    var links = document.getElementById('navLinks');
    if (toggle && links && !toggle.dataset.bound) {
      toggle.dataset.bound = '1';
      toggle.addEventListener('click', function () {
        links.classList.toggle('open');
      });
    }
    if (links) {
      links.classList.remove('open');
    }
  }

  function initMeshCanvas() {
    if (rafId) {
      cancelAnimationFrame(rafId);
      rafId = null;
    }
    var canvas = document.getElementById('meshCanvas');
    if (!canvas) return;

    var ctx = canvas.getContext('2d');
    var dpr = window.devicePixelRatio || 1;
    var rect = canvas.getBoundingClientRect();
    canvas.width = Math.max(300, rect.width * dpr);
    canvas.height = Math.max(200, rect.height * dpr);
    ctx.scale(dpr, dpr);

    var w = rect.width;
    var h = rect.height;
    var nodes = [
      { x: w * 0.16, y: h * 0.30, vx: 0.22, vy: 0.15, label: 'RELAY-01', color: '#5eead4' },
      { x: w * 0.42, y: h * 0.22, vx: -0.18, vy: 0.20, label: 'GATEWAY', color: '#818cf8' },
      { x: w * 0.72, y: h * 0.28, vx: 0.15, vy: -0.16, label: 'BLE-PEER', color: '#34d399' },
      { x: w * 0.25, y: h * 0.72, vx: 0.19, vy: -0.14, label: 'DTN-NODE', color: '#5eead4' },
      { x: w * 0.56, y: h * 0.62, vx: -0.16, vy: -0.19, label: 'QUIC-HUB', color: '#818cf8' },
      { x: w * 0.84, y: h * 0.68, vx: -0.21, vy: 0.14, label: 'LORA-915', color: '#fbbf24' }
    ];

    var tick = 0;
    function draw() {
      ctx.clearRect(0, 0, w, h);
      tick += 0.018;

      for (var i = 0; i < nodes.length; i++) {
        var n = nodes[i];
        n.x += n.vx;
        n.y += n.vy;
        if (n.x < 36 || n.x > w - 36) n.vx *= -1;
        if (n.y < 28 || n.y > h - 28) n.vy *= -1;
      }

      for (var a = 0; a < nodes.length; a++) {
        for (var b = a + 1; b < nodes.length; b++) {
          var dx = nodes[a].x - nodes[b].x;
          var dy = nodes[a].y - nodes[b].y;
          var dist = Math.hypot(dx, dy);
          if (dist < 190) {
            ctx.strokeStyle = 'rgba(94, 234, 212, ' + ((1 - dist / 190) * 0.38).toFixed(2) + ')';
            ctx.lineWidth = 1.2;
            ctx.beginPath();
            ctx.moveTo(nodes[a].x, nodes[a].y);
            ctx.lineTo(nodes[b].x, nodes[b].y);
            ctx.stroke();

            if ((a + b) % 2 === 0) {
              var t = (tick + a * 0.3) % 1;
              var px = nodes[a].x + (nodes[b].x - nodes[a].x) * t;
              var py = nodes[a].y + (nodes[b].y - nodes[a].y) * t;
              ctx.fillStyle = '#5eead4';
              ctx.beginPath();
              ctx.arc(px, py, 2.3, 0, Math.PI * 2);
              ctx.fill();
            }
          }
        }
      }

      for (var k = 0; k < nodes.length; k++) {
        var node = nodes[k];
        ctx.fillStyle = node.color;
        ctx.beginPath();
        ctx.arc(node.x, node.y, 5, 0, Math.PI * 2);
        ctx.fill();

        ctx.fillStyle = 'rgba(241, 245, 249, 0.72)';
        ctx.font = '10px ui-monospace, monospace';
        ctx.fillText(node.label, node.x + 9, node.y + 3);
      }

      rafId = requestAnimationFrame(draw);
    }

    draw();
  }

  function boot() {
    initThemeToggle();
    initMobileNav();
    initMeshCanvas();
  }

  document.addEventListener('DOMContentLoaded', boot);
  document.addEventListener('htmx:afterSwap', boot);
})();
