/* Sombras de hojas que se mecen solas y se desplazan con el mouse; la pildora rosada
   se acerca un poco al cursor. Sin librerias. */
(function () {
  "use strict";
  var hero = document.getElementById("hero");
  if (!hero) return;
  if (window.matchMedia && matchMedia("(prefers-reduced-motion: reduce)").matches) return;

  var sh = [].slice.call(document.querySelectorAll(".sh")).map(function (el, i) {
    return { el: el, r: +el.dataset.r || 0, d: 0.4 + (i % 5) * 0.22, sp: 0.18 + (i % 4) * 0.07, ph: i * 1.37 };
  });
  var pill = document.getElementById("pill");

  var nx = 0, ny = 0, cx = 0, cy = 0, px = 0, py = 0, tpx = 0, tpy = 0;
  hero.addEventListener("pointermove", function (e) {
    var r = hero.getBoundingClientRect();
    nx = ((e.clientX - r.left) / r.width) * 2 - 1;
    ny = ((e.clientY - r.top) / r.height) * 2 - 1;
    if (pill) {
      var b = pill.getBoundingClientRect();
      var dx = e.clientX - (b.left + b.width / 2), dy = e.clientY - (b.top + b.height / 2);
      var dist = Math.hypot(dx, dy), pull = Math.max(0, 1 - dist / 420);
      tpx = dx * 0.08 * pull; tpy = dy * 0.08 * pull;
    }
  });
  hero.addEventListener("pointerleave", function () { nx = ny = 0; tpx = tpy = 0; });

  function loop(now) {
    var t = now / 1000;
    cx += (nx - cx) * 0.04; cy += (ny - cy) * 0.04;
    for (var i = 0; i < sh.length; i++) {
      var s = sh[i];
      var x = Math.sin(t * s.sp + s.ph) * 18 - cx * s.d * 55;
      var y = Math.cos(t * s.sp * 0.8 + s.ph) * 12 - cy * s.d * 40;
      var rot = s.r + Math.sin(t * s.sp * 0.6 + s.ph) * 6;
      s.el.style.transform = "translate3d(" + x.toFixed(1) + "px," + y.toFixed(1) + "px,0) rotate(" + rot.toFixed(1) + "deg)";
    }
    px += (tpx - px) * 0.12; py += (tpy - py) * 0.12;
    if (pill) pill.style.transform = "translate(" + px.toFixed(1) + "px," + py.toFixed(1) + "px) rotate(-11deg)";
    requestAnimationFrame(loop);
  }
  requestAnimationFrame(loop);
})();

/* Cursor personalizado: estrella de puntas largas, quieta; crece sobre links. */
(function () {
  "use strict";
  if (!window.matchMedia || !matchMedia("(pointer: fine)").matches) return;

  // aguja afilada desde el centro (50,50) hacia un angulo
  function needle(deg, len, hw) {
    var a = deg * Math.PI / 180, ux = Math.cos(a), uy = Math.sin(a), px = -uy, py = ux;
    var c = 50, pts = [
      [c + px * hw, c + py * hw], [c + ux * len, c + uy * len],
      [c - px * hw, c - py * hw], [c - ux * hw * 1.6, c - uy * hw * 1.6]
    ];
    return "M" + pts.map(function (p) { return p[0].toFixed(2) + " " + p[1].toFixed(2); }).join(" L") + "Z";
  }
  var solid = [[-92, 47], [-130, 38], [-55, 35], [118, 45], [72, 49]];
  var grain = [[-116, 34], [180, 41], [-4, 38], [36, 37], [96, 42]];
  var svg = '<svg viewBox="0 0 100 100" aria-hidden="true"><defs><filter id="gc" x="-20%" y="-20%" width="140%" height="140%">' +
    '<feTurbulence type="fractalNoise" baseFrequency="1.6" numOctaves="2" result="n"/>' +
    '<feColorMatrix in="n" values="0 0 0 0 0  0 0 0 0 0  0 0 0 0 0  0 0 0 -3 2.1" result="m"/>' +
    '<feComposite in="SourceGraphic" in2="m" operator="in"/></filter></defs>' +
    '<g filter="url(#gc)" fill="currentColor">' + grain.map(function (n) { return '<path d="' + needle(n[0], n[1], 4.6) + '"/>'; }).join("") + '</g>' +
    '<g fill="currentColor">' + solid.map(function (n) { return '<path d="' + needle(n[0], n[1], 3.6) + '"/>'; }).join("") +
    '</g></svg>';

  var cur = document.createElement("div");
  cur.className = "cur";
  cur.innerHTML = svg;
  document.body.appendChild(cur);

  // ---- deteccion de "esta encima del color cafe" ----
  var CAFE = "rgb(53, 30, 40)";
  var probe = document.createElement("canvas");
  var pctx = probe.getContext("2d", { willReadFrequently: true });

  function caret(x, y) {
    if (document.caretPositionFromPoint) {
      var p = document.caretPositionFromPoint(x, y);
      return p ? { node: p.offsetNode, off: p.offset } : null;
    }
    if (document.caretRangeFromPoint) {
      var r = document.caretRangeFromPoint(x, y);
      return r ? { node: r.startContainer, off: r.startOffset } : null;
    }
    return null;
  }

  // dibuja la letra en un canvas y mira si el punto cae sobre tinta
  function sobreLetra(node, off, x, y) {
    if (off < 0 || off >= node.length) return false;
    var rg = document.createRange();
    rg.setStart(node, off); rg.setEnd(node, off + 1);
    var b = rg.getBoundingClientRect();
    if (x < b.left || x > b.right || y < b.top || y > b.bottom) return false;
    var cs = getComputedStyle(node.parentElement);
    if (cs.color !== CAFE) return false;
    if (cs.writingMode && cs.writingMode.indexOf("vertical") === 0) return true; // texto vertical: basta la caja
    var w = Math.ceil(b.width) + 4, h = Math.ceil(b.height) + 4;
    if (probe.width < w) probe.width = w;
    if (probe.height < h) probe.height = h;
    pctx.clearRect(0, 0, probe.width, probe.height);
    pctx.font = cs.fontStyle + " " + cs.fontWeight + " " + cs.fontSize + " " + cs.fontFamily;
    var ch = node.data.charAt(off);
    var asc = pctx.measureText(ch).fontBoundingBoxAscent || parseFloat(cs.fontSize) * 0.9;
    pctx.fillStyle = "#000";
    pctx.fillText(ch, 0, asc);
    var px = Math.round(x - b.left), py = Math.round(y - b.top);
    var d = pctx.getImageData(Math.max(0, px - 1), Math.max(0, py - 1), 3, 3).data;
    for (var i = 3; i < d.length; i += 4) if (d[i] > 60) return true;
    return false;
  }

  function sobreCafe(e) {
    // 1) fondo cafe (cuadrados, etc.)
    for (var el = e.target; el && el.nodeType === 1 && el !== document.documentElement; el = el.parentElement) {
      var bg = getComputedStyle(el).backgroundColor;
      if (bg === CAFE) return true;
      if (bg !== "rgba(0, 0, 0, 0)" && bg !== "transparent") break; // otro fondo opaco: parar
    }
    // 2) letras cafe
    var c = caret(e.clientX, e.clientY);
    if (!c || !c.node || c.node.nodeType !== 3) return false;
    return sobreLetra(c.node, c.off, e.clientX, e.clientY) ||
           sobreLetra(c.node, c.off - 1, e.clientX, e.clientY);
  }

  window.addEventListener("pointermove", function (e) {
    cur.style.transform = "translate(" + e.clientX + "px," + e.clientY + "px)";
    cur.classList.add("on");
    var link = e.target.closest && e.target.closest("a,button");
    cur.classList.toggle("big", !!link);
    // siempre que este encima de algo cafe (fondo o letra), el cursor pasa a celeste
    cur.classList.toggle("light", sobreCafe(e));
  });
  document.addEventListener("pointerleave", function () { cur.classList.remove("on"); });
  window.addEventListener("blur", function () { cur.classList.remove("on"); });

})();

/* Progreso compartido: los botones "hecho" de cada pilar y del panel usan la misma
   memoria (localStorage), asi el panel y las barras se actualizan solos. */
(function () {
  "use strict";
  var K_PROG = "hub.progreso", K_SEM = "hub.semana";
  function leer(k) { try { return JSON.parse(localStorage.getItem(k)) || {}; } catch (e) { return {}; } }
  function guardar(k, v) { try { localStorage.setItem(k, JSON.stringify(v)); return true; } catch (e) { return false; } }

  var hechos = leer(K_PROG);

  function pintar() {
    // cada boton refleja si esta hecho
    [].forEach.call(document.querySelectorAll(".paso[data-id]"), function (b) {
      var on = !!hechos[b.dataset.id];
      b.setAttribute("aria-pressed", on ? "true" : "false");
      if (b.classList.contains("marcar")) b.textContent = on ? "hecho" : "marcar como hecho";
    });
    // cada fila de progreso (panel y pilares) cuenta lo hecho de su pilar
    [].forEach.call(document.querySelectorAll(".prog-fila[data-pilar]"), function (fila) {
      var pre = fila.dataset.pilar + "-", total = 6, n = 0;
      Object.keys(hechos).forEach(function (k) { if (hechos[k] && k.indexOf(pre) === 0) n++; });
      var h = fila.querySelector(".hechos"); if (h) h.textContent = n;
      var bar = fila.querySelector(".prog-barra span"); if (bar) bar.style.width = (n / total) * 100 + "%";
    });
  }

  document.addEventListener("click", function (e) {
    var b = e.target.closest && e.target.closest(".paso[data-id]");
    if (!b) return;
    if (hechos[b.dataset.id]) delete hechos[b.dataset.id]; else hechos[b.dataset.id] = true;
    guardar(K_PROG, hechos);
    pintar();
  });

  // plan de la semana: se guarda al escribir y avisa "guardado"
  var semana = leer(K_SEM);
  function llenarSemana() {
    [].forEach.call(document.querySelectorAll("textarea[data-dia]"), function (t) {
      if (document.activeElement !== t) t.value = semana[t.dataset.dia] || "";
    });
  }
  [].forEach.call(document.querySelectorAll("textarea[data-dia]"), function (t) {
    var est = t.parentNode.querySelector(".dia-estado"), timer;
    t.addEventListener("input", function () {
      semana[t.dataset.dia] = t.value;
      var ok = guardar(K_SEM, semana);
      if (!est) return;
      est.textContent = ok ? "guardado" : "no se pudo guardar";
      clearTimeout(timer); timer = setTimeout(function () { est.textContent = ""; }, 1400);
    });
  });

  // si cambia en otra pestana o al volver con "atras", se vuelve a leer
  window.addEventListener("storage", function (e) {
    if (e.key === K_PROG) { hechos = leer(K_PROG); pintar(); }
    if (e.key === K_SEM) { semana = leer(K_SEM); llenarSemana(); }
  });
  window.addEventListener("pageshow", function () { hechos = leer(K_PROG); semana = leer(K_SEM); pintar(); llenarSemana(); });

  pintar();
  llenarSemana();
})();
