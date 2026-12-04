/* Banner interactivo: parallax de bloques, rastro rosa a mano que sigue al mouse,
   badge que gira hacia el puntero. Sin librerias. */
(function () {
  "use strict";
  var banner = document.getElementById("banner");
  if (!banner) return;
  var reduce = window.matchMedia && matchMedia("(prefers-reduced-motion: reduce)").matches;
  var blks = [].slice.call(banner.querySelectorAll(".blk"));
  var badge = document.getElementById("badge");
  var cv = document.getElementById("trail");
  var ctx = cv.getContext("2d");
  var DPR = Math.min(window.devicePixelRatio || 1, 2);
  var PINK = "#f39bd6";

  var tx = 0, ty = 0, cx = 0, cy = 0, moved = false, t0 = performance.now();
  var ang = 0, tang = -40, pts = [];

  function size() {
    var r = banner.getBoundingClientRect();
    cv.width = Math.round(r.width * DPR);
    cv.height = Math.round(r.height * DPR);
  }
  size();
  window.addEventListener("resize", size);

  function addPoint(x, y) {
    var last = pts[pts.length - 1];
    if (last && Math.hypot(x - last.x, y - last.y) < 5) return;
    // pequeno temblor para que parezca trazo a mano
    pts.push({ x: x + (Math.random() - 0.5) * 2, y: y + (Math.random() - 0.5) * 2, t: performance.now() });
    if (pts.length > 220) pts.shift();
  }

  banner.addEventListener("pointermove", function (e) {
    var r = banner.getBoundingClientRect();
    var x = e.clientX - r.left, y = e.clientY - r.top;
    tx = (x / r.width) * 2 - 1;
    ty = (y / r.height) * 2 - 1;
    moved = true;
    if (!reduce) addPoint(x, y);
    if (badge) {
      var b = badge.getBoundingClientRect();
      tang = Math.atan2(e.clientY - (b.top + b.height / 2), e.clientX - (b.left + b.width / 2)) * 180 / Math.PI;
    }
  });

  function drawTrail(now) {
    ctx.clearRect(0, 0, cv.width, cv.height);
    var LIFE = 1600;
    while (pts.length && now - pts[0].t > LIFE) pts.shift();
    if (pts.length < 3) return;
    ctx.lineCap = "round";
    ctx.lineJoin = "round";
    ctx.strokeStyle = PINK;
    for (var i = 1; i < pts.length - 1; i++) {
      var a = pts[i - 1], b = pts[i], c = pts[i + 1];
      var life = 1 - (now - b.t) / LIFE;
      if (life <= 0) continue;
      ctx.globalAlpha = Math.min(1, life * 1.4);
      ctx.lineWidth = 7 * DPR * (0.35 + 0.65 * life);
      ctx.beginPath();
      ctx.moveTo((a.x + b.x) / 2 * DPR, (a.y + b.y) / 2 * DPR);
      ctx.quadraticCurveTo(b.x * DPR, b.y * DPR, (b.x + c.x) / 2 * DPR, (b.y + c.y) / 2 * DPR);
      ctx.stroke();
    }
    ctx.globalAlpha = 1;
  }

  function loop(now) {
    if (!moved) { // deriva suave mientras nadie mueve el mouse
      var s = (now - t0) / 1000;
      tx = Math.sin(s * 0.35) * 0.5;
      ty = Math.cos(s * 0.27) * 0.4;
    }
    cx += (tx - cx) * 0.06;
    cy += (ty - cy) * 0.06;
    for (var i = 0; i < blks.length; i++) {
      var d = +blks[i].dataset.d || 0.5;
      blks[i].style.transform = "translate3d(" + (cx * d * -42).toFixed(2) + "px," + (cy * d * -30).toFixed(2) + "px,0)";
    }
    var diff = ((tang - ang + 540) % 360) - 180;
    ang += diff * 0.08;
    if (badge) badge.style.transform = "rotate(" + ang.toFixed(1) + "deg)";
    drawTrail(now);
    requestAnimationFrame(loop);
  }
  if (!reduce) requestAnimationFrame(loop);
})();
