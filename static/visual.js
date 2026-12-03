/* Capa visual: p5.js (gráfico generativo iridiscente) + anime.js (line-art que
   se dibuja y micro-interacciones). Degrada bien si las libs no cargan o si el
   usuario prefiere menos movimiento. */
(function () {
  "use strict";
  var reduced = window.matchMedia && matchMedia("(prefers-reduced-motion: reduce)").matches;

  /* ---------- 1) Espécimen generativo iridiscente (p5.js) ----------
     Filamentos que siguen un campo de flujo (Perlin), espejados en el eje
     vertical para dar simetría orgánica. Cada filamento mantiene un color FIJO
     tomado de la paleta oficial, para que el conjunto quede iridiscente y vivo
     (no se promedia a gris). El color "vive" dentro de la forma. */
  var specimen = document.getElementById("specimen");
  if (specimen && window.p5) {
    var palette = ["#1d2b9c", "#5a6ae0", "#f6a9cf", "#d2dd36", "#ef4a23"];
    new p5(function (p) {
      var W, H, cols, parts = [], frames = 0;

      function seed() {
        return {
          x: W * 0.5 + p.random(-W * 0.1, W * 0.1),
          y: p.random(H * 0.2, H * 0.8),
          t: p.random(1),
          life: 0,
          span: p.random(60, 140),
        };
      }
      function pal(t) {
        var n = cols.length - 1, f = (((t % 1) + 1) % 1) * n, i = Math.floor(f);
        return p.lerpColor(cols[i], cols[Math.min(i + 1, n)], f - i);
      }
      function step(fr) {
        for (var j = 0; j < parts.length; j++) {
          var pt = parts[j];
          var ang = p.noise(pt.x * 0.0022, pt.y * 0.0022, fr * 0.003) * Math.PI * 2.6;
          var nx = pt.x + Math.cos(ang) * 2.2, ny = pt.y + Math.sin(ang) * 2.4;
          var col = pal(pt.t); col.setAlpha(70);
          p.stroke(col);
          p.line(pt.x, pt.y, nx, ny);
          p.line(W - pt.x, pt.y, W - nx, ny); // espejo = simetría
          pt.x = nx; pt.y = ny; pt.life++;
          if (nx < W * 0.14 || nx > W * 0.86 || ny < H * 0.08 || ny > H * 0.92 || pt.life > pt.span) {
            parts[j] = seed();
          }
        }
      }

      p.setup = function () {
        var r = specimen.getBoundingClientRect();
        W = Math.max(260, Math.floor(r.width)); H = W;
        var c = p.createCanvas(W, H); c.parent(specimen);
        cols = palette.map(function (h) { return p.color(h); });
        p.background(246, 237, 220); p.strokeWeight(1.5);
        for (var i = 0; i < 230; i++) parts.push(seed());
        if (reduced) { for (var k = 0; k < 320; k++) step(k); p.noLoop(); }
      };
      // loop vivo: un fundido suave (crema) cada frame evita que se emborrone
      p.draw = function () {
        p.noStroke(); p.fill(246, 237, 220, 12); p.rect(0, 0, W, H);
        step(frames); frames++;
      };
    });
  }

  /* ---------- 2) Diagrama line-art blanco que se dibuja (anime.js) ---------- */
  var diagram = document.getElementById("diagram");
  if (diagram && window.anime && !reduced) {
    anime({
      targets: "#diagram .draw",
      strokeDashoffset: [anime.setDashoffset, 0],
      easing: "easeInOutSine",
      duration: 1100,
      delay: anime.stagger(55),
    });
  }

  /* ---------- 3) Conteo animado de las stats del panel (anime.js) ---------- */
  if (document.getElementById("s-tasks") && window.anime && !reduced) {
    ["s-tasks", "s-goals", "s-days"].forEach(function (id) {
      var el = document.getElementById(id);
      var target = parseInt(el.textContent, 10) || 0;
      if (target === 0) return;
      var obj = { v: 0 };
      anime({ targets: obj, v: target, round: 1, easing: "easeOutExpo", duration: 1200,
        update: function () { el.textContent = obj.v; } });
    });
  }
})();
