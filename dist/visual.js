/* Capa visual: anime.js para el line-art que se dibuja y micro-interacciones.
   Degrada bien si la lib no carga o si el usuario prefiere menos movimiento. */
(function () {
  "use strict";
  var reduced = window.matchMedia && matchMedia("(prefers-reduced-motion: reduce)").matches;

  /* ---------- Diagrama line-art blanco que se dibuja (anime.js) ---------- */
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

  /* ---------- Conteo animado de las stats del panel (anime.js) ---------- */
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
