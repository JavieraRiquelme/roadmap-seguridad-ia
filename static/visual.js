/* Capa visual: anime.js para el line-art que se dibuja, el medidor del panel y
   micro-interacciones. Degrada bien sin la lib o con "reduce motion". */
(function () {
  "use strict";
  var reduced = window.matchMedia && matchMedia("(prefers-reduced-motion: reduce)").matches;

  function ls(k, f) {
    try { var v = localStorage.getItem("roadmap-seg-ia:" + k); return v == null ? f : JSON.parse(v); }
    catch (e) { return f; }
  }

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

  /* ---------- Panel: medidor de arco + tiles KPI ---------- */
  var gauge = document.getElementById("gauge");
  if (gauge) {
    var tasks = ls("tasks", {});
    var done = 0; for (var k in tasks) { if (tasks[k]) done++; }
    var total = ls("tasksTotal", 22) || 22; if (total < done) total = done;
    var pct = total ? Math.round((done / total) * 100) : 0;
    var goals = ls("goals", []);
    var pend = 0; goals.forEach(function (g) { if (!g.done) pend++; });
    var plan = ls("plan", {});
    var days = 0; for (var d in plan) { if ((plan[d] || "").trim()) days++; }

    var ticks = [].slice.call(gauge.querySelectorAll(".tick"));
    var num = document.getElementById("g-num");
    var sub = document.getElementById("g-sub");
    if (sub) sub.innerHTML = "Llevas <b>" + done + "</b> de " + total + " tareas";

    function paintGauge(p) {
      var on = Math.round((p / 100) * ticks.length);
      for (var i = 0; i < ticks.length; i++) ticks[i].classList.toggle("on", i < on);
      if (num) num.textContent = p + "%";
    }
    function setNum(id, v) { var el = document.getElementById(id); if (el) el.textContent = v; }

    if (reduced || !window.anime) {
      paintGauge(pct);
      setNum("s-tasks", done); setNum("s-goals", pend); setNum("s-days", days);
    } else {
      anime({ targets: { p: 0 }, p: pct, round: 1, duration: 1500, easing: "easeOutCubic",
        update: function (a) { paintGauge(a.animations[0].currentValue); } });
      [["s-tasks", done], ["s-goals", pend], ["s-days", days]].forEach(function (pair) {
        var el = document.getElementById(pair[0]); if (!el) return;
        if (pair[1] === 0) { el.textContent = 0; return; }
        var o = { v: 0 };
        anime({ targets: o, v: pair[1], round: 1, duration: 1200, easing: "easeOutExpo",
          update: function () { el.textContent = o.v; } });
      });
    }
  }
})();
