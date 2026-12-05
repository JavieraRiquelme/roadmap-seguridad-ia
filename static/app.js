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

/* Progreso: cada leccion se marca como hecha al final de su pagina. La lista de
   contenidos de cada pilar y las barras del panel leen lo mismo (localStorage). */
(function () {
  "use strict";
  var K_PROG = "hub.progreso", K_SEM = "hub.semana";
  function leer(k) { try { return JSON.parse(localStorage.getItem(k)) || {}; } catch (e) { return {}; } }
  function guardar(k, v) { try { localStorage.setItem(k, JSON.stringify(v)); return true; } catch (e) { return false; } }
  var hechos = leer(K_PROG);

  function pintar() {
    [].forEach.call(document.querySelectorAll("button.hecho[data-id]"), function (b) {
      var on = !!hechos[b.dataset.id];
      b.setAttribute("aria-pressed", on ? "true" : "false");
      b.textContent = on ? "✓ Hecho" : "Marcar como hecho";
    });
    [].forEach.call(document.querySelectorAll(".lec-lista li[data-id]"), function (li) {
      li.classList.toggle("ok", !!hechos[li.dataset.id]);
    });
    [].forEach.call(document.querySelectorAll(".prog-fila[data-pilar]"), function (fila) {
      var pre = fila.dataset.pilar + "/", total = +fila.dataset.total || 0, n = 0;
      Object.keys(hechos).forEach(function (k) { if (hechos[k] && k.indexOf(pre) === 0) n++; });
      var h = fila.querySelector(".hechos"); if (h) h.textContent = n;
      var bar = fila.querySelector(".prog-barra span");
      if (bar) bar.style.width = (total ? Math.min(1, n / total) * 100 : 0) + "%";
    });
  }

  document.addEventListener("click", function (e) {
    var b = e.target.closest && e.target.closest("button.hecho[data-id]");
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

  window.addEventListener("storage", function (e) {
    if (e.key === K_PROG) { hechos = leer(K_PROG); pintar(); }
    if (e.key === K_SEM) { semana = leer(K_SEM); llenarSemana(); }
  });
  window.addEventListener("pageshow", function () { hechos = leer(K_PROG); semana = leer(K_SEM); pintar(); llenarSemana(); });
  pintar();
  llenarSemana();
})();

/* Autoevaluacion: al elegir una opcion se ve si es correcta y por que. */
(function () {
  "use strict";
  document.addEventListener("click", function (e) {
    var b = e.target.closest && e.target.closest(".preg .opt");
    if (!b) return;
    var preg = b.closest(".preg"), ok = +b.dataset.i === +preg.dataset.correcta;
    [].forEach.call(preg.querySelectorAll(".opt"), function (o) {
      o.classList.remove("bien", "mal");
      if (+o.dataset.i === +preg.dataset.correcta) o.classList.add("bien");
    });
    b.classList.add(ok ? "bien" : "mal");
    var pq = preg.querySelector(".por-que");
    pq.hidden = false;
    pq.textContent = (ok ? "Correcto. " : "No exactamente. ") + pq.textContent.replace(/^(Correcto\. |No exactamente\. )/, "");
  });
})();

/* Demos interactivas de las lecciones. */
(function () {
  "use strict";
  function el(tag, attrs, html) {
    var n = document.createElement(tag);
    for (var k in attrs || {}) n.setAttribute(k, attrs[k]);
    if (html != null) n.innerHTML = html;
    return n;
  }
  function esc(t) { return String(t).replace(/[&<>"]/g, function (c) { return { "&": "&amp;", "<": "&lt;", ">": "&gt;", '"': "&quot;" }[c]; }); }
  function tokens(t) {
    return t.toLowerCase().normalize("NFD").replace(/[̀-ͯ]/g, "").split(/[^a-z0-9ñ]+/).filter(Boolean);
  }

  // --- indice invertido en vivo
  function demoIndice(box) {
    var docs = ["El gato duerme en la casa", "El perro y el gato juegan", "La casa del perro es roja"];
    box.innerHTML = "";
    box.appendChild(el("p", { "class": "demo-ayuda" }, "Edita los documentos y escribe una consulta: el índice se reconstruye en vivo y la consulta usa AND."));
    var cols = el("div", { "class": "demo-docs" });
    var tas = docs.map(function (d, i) {
      var l = el("label", { "class": "demo-doc" }, "<span>doc " + (i + 1) + "</span>");
      var t = el("textarea", { rows: "2" }); t.value = d; l.appendChild(t); cols.appendChild(l); return t;
    });
    box.appendChild(cols);
    var q = el("input", { type: "text", "class": "demo-q", value: "gato casa", "aria-label": "Consulta" });
    var ql = el("label", { "class": "demo-ql" }, "<span>consulta</span>"); ql.appendChild(q); box.appendChild(ql);
    var res = el("p", { "class": "demo-res" }); box.appendChild(res);
    var tabla = el("div", { "class": "demo-tabla" }); box.appendChild(tabla);
    function run() {
      var idx = {};
      tas.forEach(function (t, i) { tokens(t.value).forEach(function (w) { (idx[w] = idx[w] || []); if (idx[w].indexOf(i + 1) < 0) idx[w].push(i + 1); }); });
      var qs = tokens(q.value);
      var terms = Object.keys(idx).sort();
      tabla.innerHTML = "<div class='fila cab'><span>término</span><span>df</span><span>postings</span></div>" + terms.map(function (w) {
        var on = qs.indexOf(w) >= 0;
        return "<div class='fila" + (on ? " on" : "") + "'><span>" + esc(w) + "</span><span>" + idx[w].length + "</span><span>" + idx[w].map(function (d) { return "<b>" + d + "</b>"; }).join("") + "</span></div>";
      }).join("");
      if (!qs.length) { res.textContent = "Escribe una consulta."; return; }
      var listas = qs.map(function (w) { return idx[w] || []; }).sort(function (a, b) { return a.length - b.length; });
      var r = listas.reduce(function (acc, l) { return acc.filter(function (d) { return l.indexOf(d) >= 0; }); });
      res.innerHTML = "Resultado de <code>" + esc(qs.join(" AND ")) + "</code>: " + (r.length ? r.map(function (d) { return "doc " + d; }).join(", ") : "ningún documento") +
        " <span class='demo-nota'>(empieza por la lista más corta: " + listas[0].length + " posting" + (listas[0].length === 1 ? "" : "s") + ")</span>";
    }
    tas.forEach(function (t) { t.addEventListener("input", run); });
    q.addEventListener("input", run);
    run();
  }

  // --- BM25 con perillas
  function demoBm25(box) {
    box.innerHTML = "";
    box.appendChild(el("p", { "class": "demo-ayuda" }, "Mueve las perillas: la curva muestra cuánto aporta un término según cuántas veces aparece (tf). Fíjate cómo se satura."));
    var vals = { k1: 1.2, b: 0.75, tf: 3, r: 1 };
    var specs = [["k1", "k1 (saturación)", 0, 3, 0.1], ["b", "b (normalización por largo)", 0, 1, 0.05], ["tf", "tf (apariciones)", 0, 20, 1], ["r", "largo del doc / promedio", 0.25, 3, 0.05]];
    var ctr = el("div", { "class": "demo-ctr" });
    var outs = {};
    specs.forEach(function (sp) {
      var l = el("label", { "class": "demo-sl" }, "<span>" + sp[1] + " <output></output></span>");
      var r = el("input", { type: "range", min: sp[2], max: sp[3], step: sp[4], value: vals[sp[0]] });
      r.addEventListener("input", function () { vals[sp[0]] = +r.value; run(); });
      l.appendChild(r); ctr.appendChild(l); outs[sp[0]] = l.querySelector("output");
    });
    box.appendChild(ctr);
    var svg = el("div", { "class": "demo-graf" }); box.appendChild(svg);
    var res = el("p", { "class": "demo-res" }); box.appendChild(res);
    function f(tf) { var K = vals.k1 * (1 - vals.b + vals.b * vals.r); return tf * (vals.k1 + 1) / (tf + K || 1); }
    function run() {
      Object.keys(outs).forEach(function (k) { outs[k].textContent = vals[k]; });
      var W = 600, H = 220, P = 28, maxY = Math.max(3.2, vals.k1 + 1.2);
      var pts = []; for (var t = 0; t <= 20; t += 0.25) pts.push([P + (t / 20) * (W - 2 * P), H - P - (f(t) / maxY) * (H - 2 * P)]);
      var cx = P + (vals.tf / 20) * (W - 2 * P), cy = H - P - (f(vals.tf) / maxY) * (H - 2 * P);
      svg.innerHTML = "<svg viewBox='0 0 " + W + " " + H + "' role='img' aria-label='Curva de saturación de BM25'>" +
        "<line x1='" + P + "' y1='" + (H - P) + "' x2='" + (W - P) + "' y2='" + (H - P) + "' class='eje'/>" +
        "<line x1='" + P + "' y1='" + P + "' x2='" + P + "' y2='" + (H - P) + "' class='eje'/>" +
        "<line x1='" + P + "' y1='" + (H - P - ((vals.k1 + 1) / maxY) * (H - 2 * P)) + "' x2='" + (W - P) + "' y2='" + (H - P - ((vals.k1 + 1) / maxY) * (H - 2 * P)) + "' class='techo'/>" +
        "<polyline points='" + pts.map(function (p) { return p[0].toFixed(1) + "," + p[1].toFixed(1); }).join(" ") + "' class='curva'/>" +
        "<circle cx='" + cx.toFixed(1) + "' cy='" + cy.toFixed(1) + "' r='7' class='punto'/>" +
        "<text x='" + (W - P) + "' y='" + (H - 8) + "' text-anchor='end'>tf →</text>" +
        "<text x='" + (P + 6) + "' y='" + (P - 8) + "'>aporte</text>" +
        "<text x='" + (W - P) + "' y='" + (H - P - ((vals.k1 + 1) / maxY) * (H - 2 * P) - 6) + "' text-anchor='end'>techo = k1 + 1</text></svg>";
      res.innerHTML = "Con tf = " + vals.tf + ", el término aporta <b>" + f(vals.tf).toFixed(2) + "</b> × idf. El máximo posible es k1 + 1 = " + (vals.k1 + 1).toFixed(1) + ".";
    }
    run();
  }

  // --- metricas sobre un ranking de 10
  function demoMetricas(box) {
    box.innerHTML = "";
    box.appendChild(el("p", { "class": "demo-ayuda" }, "Este es el top 10 de un buscador. Haz clic en cada resultado para cambiar su relevancia (0 a 3) y mira cómo cambian las métricas."));
    var rel = [3, 0, 2, 0, 0, 1, 0, 0, 2, 0];
    var totalRel = el("input", { type: "number", min: "1", max: "50", value: "6", "aria-label": "Relevantes en toda la colección" });
    var tl = el("label", { "class": "demo-ql" }, "<span>relevantes que existen en la colección</span>"); tl.appendChild(totalRel); box.appendChild(tl);
    var lista = el("ol", { "class": "demo-rank" }); box.appendChild(lista);
    var tabla = el("div", { "class": "demo-met" }); box.appendChild(tabla);
    function run() {
      lista.innerHTML = rel.map(function (r, i) { return "<li><button type='button' class='rk r" + r + "' data-i='" + i + "'>resultado " + (i + 1) + "<b>" + r + "</b></button></li>"; }).join("");
      var R = Math.max(1, +totalRel.value || 1), bin = rel.map(function (r) { return r > 0 ? 1 : 0; });
      function pAt(k) { return bin.slice(0, k).reduce(function (a, b) { return a + b; }, 0) / k; }
      var hits10 = bin.reduce(function (a, b) { return a + b; }, 0);
      var rec = Math.min(1, hits10 / R), p10 = pAt(10), f1 = p10 + rec ? 2 * p10 * rec / (p10 + rec) : 0;
      var first = bin.indexOf(1), rr = first < 0 ? 0 : 1 / (first + 1);
      var ap = 0, h = 0; bin.forEach(function (b, i) { if (b) { h++; ap += h / (i + 1); } }); ap = ap / R;
      function dcg(a) { return a.reduce(function (s, r, i) { return s + r / Math.log2(i + 2); }, 0); }
      var ideal = rel.slice().sort(function (a, b) { return b - a; }), nd = dcg(ideal) ? dcg(rel) / dcg(ideal) : 0;
      var m = [["P@5", pAt(5)], ["P@10", p10], ["Recall@10", rec], ["F1@10", f1], ["RR", rr], ["AP@10", ap], ["nDCG@10", nd]];
      tabla.innerHTML = m.map(function (x) { return "<div><span>" + x[0] + "</span><b>" + x[1].toFixed(2) + "</b><i style='width:" + (x[1] * 100).toFixed(0) + "%'></i></div>"; }).join("");
    }
    lista.addEventListener("click", function (e) { var b = e.target.closest("button[data-i]"); if (!b) return; var i = +b.dataset.i; rel[i] = (rel[i] + 1) % 4; run(); });
    totalRel.addEventListener("input", run);
    run();
  }

  var demos = { indice: demoIndice, bm25: demoBm25, metricas: demoMetricas };
  [].forEach.call(document.querySelectorAll(".demo[data-demo]"), function (box) {
    var f = demos[box.dataset.demo]; if (f) f(box);
  });
})();

/* Formulas: KaTeX renderiza \( \) en linea y \[ \] en bloque (solo en lecciones). */
window.addEventListener("DOMContentLoaded", function () {
  if (!window.renderMathInElement) return;
  var art = document.querySelector(".lec-art");
  if (art) renderMathInElement(art, {
    delimiters: [{ left: "\\[", right: "\\]", display: true }, { left: "\\(", right: "\\)", display: false }],
    throwOnError: false
  });
});

/* Leccion en ventanas: se ve una a la vez; anterior/siguiente, flechas del teclado,
   indice lateral y #vN en la URL. Recuerda la ultima ventana vista. */
(function () {
  "use strict";
  var art = document.querySelector(".lec-art[data-leccion]");
  if (!art) return;
  var vs = [].slice.call(art.querySelectorAll(".ventana"));
  var nav = art.querySelector(".pasador");
  var bAnt = nav.querySelector(".pas-ant"), bSig = nav.querySelector(".pas-sig");
  var cont = nav.querySelector(".pas-cont");
  var links = [].slice.call(document.querySelectorAll(".lec-indice a[data-v]"));
  var K = "hub.ventana";
  var actual = -1;
  function leer() { try { return JSON.parse(localStorage.getItem(K)) || {}; } catch (e) { return {}; } }
  function guardar(i) { try { var m = leer(); m[art.dataset.leccion] = i; localStorage.setItem(K, JSON.stringify(m)); } catch (e) {} }

  document.documentElement.classList.add("con-ventanas");
  nav.hidden = false;

  function ir(i, desplazar) {
    i = Math.max(0, Math.min(vs.length - 1, i));
    if (i === actual) return;
    actual = i;
    vs.forEach(function (v, k) { v.classList.toggle("activa", k === i); });
    cont.textContent = (i + 1) + " / " + vs.length;
    bAnt.disabled = i === 0;
    bSig.disabled = i === vs.length - 1;
    bAnt.querySelector("b").textContent = i > 0 ? vs[i - 1].dataset.t : "";
    bSig.querySelector("b").textContent = i < vs.length - 1 ? vs[i + 1].dataset.t : "";
    var activo = null;
    links.forEach(function (a) {
      var on = +a.dataset.v === i;
      a.classList.toggle("on", on);
      if (on) activo = a;
    });
    // la seccion que contiene la ventana actual queda abierta en el indice
    [].forEach.call(document.querySelectorAll(".ind-sec"), function (s) {
      s.classList.toggle("abierta", !!(activo && s.contains(activo)));
    });
    if (history.replaceState) history.replaceState(null, "", "#v" + i);
    guardar(i);
    if (desplazar) {
      var top = art.getBoundingClientRect().top + window.pageYOffset - 24;
      if (window.pageYOffset > top || art.getBoundingClientRect().top > window.innerHeight * 0.6) window.scrollTo(0, top);
    }
    document.dispatchEvent(new CustomEvent("ventana", { detail: vs[i] }));
  }

  bAnt.addEventListener("click", function () { ir(actual - 1, true); });
  bSig.addEventListener("click", function () { ir(actual + 1, true); });
  links.forEach(function (a) {
    a.addEventListener("click", function (e) { e.preventDefault(); ir(+a.dataset.v, true); });
  });
  document.addEventListener("keydown", function (e) {
    var t = e.target.tagName;
    if (t === "TEXTAREA" || t === "INPUT" || e.altKey || e.ctrlKey || e.metaKey) return;
    if (e.key === "ArrowRight") { ir(actual + 1, true); }
    if (e.key === "ArrowLeft") { ir(actual - 1, true); }
  });
  window.addEventListener("hashchange", function () {
    var m = /^#v(\d+)$/.exec(location.hash);
    if (m) ir(+m[1], true);
  });

  var m = /^#v(\d+)$/.exec(location.hash);
  var guardada = leer()[art.dataset.leccion];
  ir(m ? +m[1] : (typeof guardada === "number" ? guardada : 0), false);
})();

/* Diagramas paso a paso. Cada uno es una lista de cuadros {html, txt}. */
(function () {
  "use strict";
  function chips(xs, cls) {
    return xs.map(function (x, i) { return '<span class="ch ' + ((cls && cls(i, x)) || "") + '">' + x + "</span>"; }).join("");
  }

  var VIS = {};

  VIS.matriz = function () {
    var obras = ["Antony &amp; Cleopatra", "Julius Caesar", "The Tempest", "Hamlet", "Othello", "Macbeth"];
    var filas = { Brutus: "110100", Caesar: "110111", Calpurnia: "010000" };
    function tabla(rows, colsOn) {
      var h = '<table class="vm"><thead><tr><th></th>' + obras.map(function (o, i) {
        return '<th class="' + (colsOn && colsOn.indexOf(i) >= 0 ? "on" : "") + '">' + o + "</th>";
      }).join("") + "</tr></thead><tbody>";
      rows.forEach(function (r) {
        h += '<tr class="' + (r.cls || "") + '"><th>' + r.n + "</th>" + r.b.split("").map(function (b, i) {
          return '<td class="b' + b + (colsOn && colsOn.indexOf(i) >= 0 ? " on" : "") + '">' + b + "</td>";
        }).join("") + "</tr>";
      });
      return h + "</tbody></table>";
    }
    var B = { n: "Brutus", b: filas.Brutus }, C = { n: "Caesar", b: filas.Caesar }, P = { n: "Calpurnia", b: filas.Calpurnia };
    return [
      { html: tabla([B, C, P]), txt: "Tomamos solo las filas de los tres términos de la consulta. Cada fila es un vector de 6 bits, uno por obra." },
      { html: tabla([{ n: "Brutus", b: B.b, cls: "hl" }, C, P]), txt: "Brutus → 110100: aparece en Antony &amp; Cleopatra, Julius Caesar y Hamlet." },
      { html: tabla([{ n: "Brutus", b: B.b, cls: "hl" }, { n: "Caesar", b: C.b, cls: "hl" }, P]), txt: "Caesar → 110111: aparece en todas menos The Tempest." },
      { html: tabla([B, C, { n: "Calpurnia", b: P.b, cls: "dim" }, { n: "NOT Calpurnia", b: "101111", cls: "hl" }]), txt: "NOT invierte cada bit: 010000 se vuelve 101111 (las obras donde Calpurnia <em>no</em> aparece)." },
      { html: tabla([{ n: "Brutus", b: B.b, cls: "hl" }, { n: "Caesar", b: C.b, cls: "hl" }, { n: "NOT Calpurnia", b: "101111", cls: "hl" }, { n: "AND", b: "100100", cls: "res" }]), txt: "AND columna por columna: el resultado es 1 solo donde las tres filas tienen 1. Queda 100100." },
      { html: tabla([{ n: "resultado", b: "100100", cls: "res" }], [0, 3]), txt: "Los unos están en la columna 1 y la 4: <strong>Antony &amp; Cleopatra</strong> y <strong>Hamlet</strong>." },
    ];
  };

  VIS.invertir = function () {
    var obras = 6;
    function fila(n, b, modo) {
      var celdas = b.split("").map(function (x, i) {
        var cls = "b" + x + (modo >= 1 && x === "0" ? " fuera" : "") + (modo >= 1 && x === "1" ? " uno" : "");
        return '<span class="cel ' + cls + '"><i>' + (i + 1) + "</i>" + x + "</span>";
      }).join("");
      return '<div class="vf"><b>' + n + "</b><div class=\"cels\">" + celdas + "</div></div>";
    }
    function postings(n, b) {
      var ids = []; b.split("").forEach(function (x, i) { if (x === "1") ids.push(i + 1); });
      return '<div class="vf"><b>' + n + '</b><span class="df">df ' + ids.length + '</span><div class="post">' + chips(ids, function () { return "uno"; }).replace(/<\/span><span/g, '</span><s>→</s><span') + "</div></div>";
    }
    var T = [["Brutus", "110100"], ["Caesar", "110111"], ["Calpurnia", "010000"]];
    return [
      { html: fila("Brutus", "110100", 0), txt: "La fila de Brutus en la matriz: un bit por documento (los números chicos son los docID)." },
      { html: fila("Brutus", "110100", 1), txt: "Los ceros no aportan información útil para responder consultas: los descartamos." },
      { html: postings("Brutus", "110100"), txt: "Nos quedamos con los docID de los unos, en orden: Brutus → 1 → 2 → 4. Esa es su <strong>lista de postings</strong>, y su largo es el df." },
      { html: T.map(function (t) { return postings(t[0], t[1]); }).join(""), txt: "Repetimos para cada término. El diccionario (izquierda) apunta a las listas (derecha): eso es el <strong>índice invertido</strong>." },
    ];
  };

  VIS.construccion = function () {
    var docs = {
      1: "I did enact Julius Caesar: I was killed i' the Capitol; Brutus killed me.",
      2: "So let it be with Caesar. The noble Brutus hath told you Caesar was ambitious:"
    };
    var pares = [];
    [1, 2].forEach(function (d) { (docs[d].toLowerCase().match(/[a-z']+/g) || []).forEach(function (t) { pares.push([t, d]); }); });
    var ord = pares.slice().sort(function (a, b) { return a[0] < b[0] ? -1 : a[0] > b[0] ? 1 : a[1] - b[1]; });
    var idx = {}, orden = [];
    ord.forEach(function (p) {
      if (!idx[p[0]]) { idx[p[0]] = []; orden.push(p[0]); }
      if (idx[p[0]][idx[p[0]].length - 1] !== p[1]) idx[p[0]].push(p[1]);
    });
    function pp(xs, marca) {
      return '<div class="pares">' + xs.map(function (p) {
        return '<span class="par d' + p[1] + (marca && marca(p) ? " hl" : "") + '">' + p[0] + "<i>" + p[1] + "</i></span>";
      }).join("") + "</div>";
    }
    var dic = '<div class="dic">' + orden.map(function (t) {
      var hl = t === "killed" || t === "caesar" || t === "brutus";
      return '<div class="dic-f' + (hl ? " hl" : "") + '"><b>' + t + "</b><span>" + idx[t].length + "</span><em>" + idx[t].join(" → ") + "</em></div>";
    }).join("") + "</div>";
    return [
      { html: pp(pares), txt: "Pasos 2 a 4: tokenizar, pasar a minúsculas y emitir un par (término, docID) por cada aparición. Hay " + pares.length + " pares; el color indica el documento." },
      { html: pp(ord), txt: "Paso 5: ordenar por término y luego por docID. Los pares de un mismo término quedan juntos." },
      { html: pp(ord, function (p) { return p[0] === "killed" || p[0] === "caesar"; }), txt: "Fíjate en los repetidos: <em>killed</em> aparece dos veces en el doc 1, y <em>caesar</em> dos veces en el doc 2." },
      { html: dic, txt: "Paso 6: fusionar repetidos y agrupar. Cada fila es término · df · postings. Quedan " + orden.length + " términos en el diccionario." },
    ];
  };

  function trazaInterseccion(A, B, saltosA, saltosB) {
    var cuadros = [], i = 0, j = 0, res = [], k = 0;
    function foto(txt, extra) {
      cuadros.push({ i: i, j: j, res: res.slice(), txt: txt, saltA: extra && extra.a, saltB: extra && extra.b });
    }
    foto("Dos punteros, uno al inicio de cada lista. El resultado empieza vacío.");
    while (i < A.length && j < B.length) {
      k++;
      var a = A[i], b = B[j];
      if (a === b) {
        res.push(a); i++; j++;
        foto("Comparación " + k + ": " + a + " = " + b + ". ¡Coinciden! " + a + " va al resultado y avanzan ambos punteros.");
      } else if (a < b) {
        if (saltosA && saltosA[i] != null && A[saltosA[i]] <= b) {
          var desde = i;
          while (saltosA[i] != null && A[saltosA[i]] <= b) i = saltosA[i];
          foto("Comparación " + k + ": " + a + " &lt; " + b + ". El atajo de " + A[desde] + " lleva a " + A[i] + ", que es ≤ " + b + ": saltamos directo a " + A[i] + ".", { a: [desde, i] });
        } else {
          i++;
          foto("Comparación " + k + ": " + a + " &lt; " + b + ". " + a + " no puede estar en la otra lista: avanza el puntero de arriba.");
        }
      } else {
        if (saltosB && saltosB[j] != null && B[saltosB[j]] <= a) {
          var d2 = j;
          while (saltosB[j] != null && B[saltosB[j]] <= a) j = saltosB[j];
          foto("Comparación " + k + ": " + b + " &lt; " + a + ". El atajo de " + B[d2] + " lleva a " + B[j] + ", que es ≤ " + a + ": saltamos directo a " + B[j] + ".", { b: [d2, j] });
        } else {
          j++;
          foto("Comparación " + k + ": " + b + " &lt; " + a + ". " + b + " no puede estar en la otra lista: avanza el puntero de abajo.");
        }
      }
    }
    cuadros[cuadros.length - 1].txt += " Una lista se acabó: terminamos con " + k + " comparaciones. Resultado: [" + res.join(", ") + "].";
    return cuadros;
  }
  function dibujaListas(nA, A, nB, B, c, saltosA, saltosB) {
    function fila(n, xs, p, saltos, salto) {
      return '<div class="vf"><b>' + n + '</b><div class="post">' + xs.map(function (x, k) {
        var cls = k === p ? "ptr" : k < p ? "pasado" : "";
        if (c.res.indexOf(x) >= 0 && k < p) cls += " ok";
        if (salto && k > salto[0] && k < salto[1]) cls += " saltado";
        var sk = saltos && saltos[k] != null ? '<sup>↷' + xs[saltos[k]] + "</sup>" : "";
        return '<span class="ch ' + cls + '">' + x + sk + "</span>";
      }).join("") + "</div></div>";
    }
    return fila(nA, A, c.i, saltosA, c.saltA) + fila(nB, B, c.j, saltosB, c.saltB) +
      '<div class="vf res"><b>resultado</b><div class="post">' + (c.res.length ? chips(c.res, function () { return "ok"; }) : '<span class="vacio">[ ]</span>') + "</div></div>";
  }

  VIS.interseccion = function () {
    var A = [1, 2, 4, 11, 31, 45, 173, 174], B = [2, 31, 54, 101];
    return trazaInterseccion(A, B).map(function (c) {
      return { html: dibujaListas("Brutus", A, "Calpurnia", B, c), txt: c.txt };
    });
  };

  VIS.saltos = function () {
    var A = [2, 4, 8, 41, 48, 64, 128], B = [1, 2, 3, 8, 11, 17, 21, 31];
    var sA = { 0: 3, 3: 6 }, sB = { 0: 4, 4: 7 };
    return trazaInterseccion(A, B, sA, sB).map(function (c) {
      return { html: dibujaListas("lista 1", A, "lista 2", B, c, sA, sB), txt: c.txt };
    });
  };

  VIS.frase = function () {
    var d1 = ["to", "be", "or", "not", "to", "be"];
    function doc(hl, txt) {
      return '<div class="frase"><b>doc 1</b>' + d1.map(function (w, i) {
        return '<span class="pal' + (hl.indexOf(i + 1) >= 0 ? " hl" : "") + '">' + w + "<i>" + (i + 1) + "</i></span>";
      }).join("") + "</div>" + (txt ? '<p class="frase-c">' + txt + "</p>" : "");
    }
    return [
      { html: doc([]), txt: "El documento 1 dice <em>to be or not to be</em>. Bajo cada palabra, su posición." },
      { html: doc([1, 5], "to → ⟨1, 5⟩ &nbsp;&nbsp; be → ⟨2, 6⟩"), txt: "El índice posicional guarda, para el doc 1: <em>to</em> en las posiciones 1 y 5, <em>be</em> en 2 y 6." },
      { html: doc([1, 2], "1 + 1 = 2 ∈ ⟨2, 6⟩ ✓"), txt: "Tomamos la primera posición de <em>to</em>, 1. ¿Está 1 + 1 = 2 entre las posiciones de <em>be</em>? Sí: la frase aparece." },
      { html: doc([5, 6], "5 + 1 = 6 ∈ ⟨2, 6⟩ ✓"), txt: "Con 5 también: 6 es posición de <em>be</em>. Basta con una coincidencia para que el doc 1 entre al resultado." },
      { html: doc([3, 4], "doc 2: to → ⟨3⟩, be → ⟨7⟩ · 3 + 1 = 4 ∉ ⟨7⟩ ✗"), txt: "En el doc 2 ambos términos aparecen, pero no juntos: queda fuera. Un índice sin posiciones lo habría devuelto (falso positivo)." },
    ];
  };

  VIS.tuberia = function () {
    function fila(xs, cls) {
      return '<div class="pares">' + xs.map(function (x, i) {
        var c = cls ? cls(i, x) : "";
        return '<span class="par tok ' + c + '">' + x + "</span>";
      }).join("") + "</div>";
    }
    var crudo = "Los Ministros NO aprobaron la ley Anti-Fraude en 2024.";
    var toks = ["Los", "Ministros", "NO", "aprobaron", "la", "ley", "Anti-Fraude", "en", "2024"];
    var norm = ["los", "ministros", "no", "aprobaron", "la", "ley", "antifraude", "en", "2024"];
    var stop = { los: 1, la: 1, en: 1 };
    var sinStop = norm.filter(function (t) { return !stop[t]; });
    var stems = ["ministr", "no", "aprob", "ley", "antifraud", "2024"];
    return [
      { html: '<p class="crudo">' + crudo + "</p>", txt: "El texto llega como una secuencia de caracteres, con mayúsculas, guiones y puntuación." },
      { html: fila(toks), txt: "<strong>1. Tokenizar:</strong> cortar en unidades y descartar la puntuación suelta (el punto final). Quedan " + toks.length + " tokens." },
      { html: fila(norm, function (i) { return norm[i] !== toks[i] ? "hl" : ""; }), txt: "<strong>2. Normalizar:</strong> minúsculas y sin guion. <em>Anti-Fraude</em> y <em>antifraude</em> ahora son el mismo término." },
      { html: fila(norm, function (i, t) { return stop[t] ? "fuera" : ""; }), txt: "<strong>3. Stop words (opcional):</strong> <em>los, la, en</em> son muy frecuentes y aportan poco. Ojo: <em>no</em> también es frecuente, pero borrarla invierte el sentido." },
      { html: fila(sinStop.map(function (t, i) { return t + " → " + stems[i]; }), function (i) { return sinStop[i] !== stems[i] ? "hl" : ""; }), txt: "<strong>4. Stemming (opcional):</strong> un stemmer para español corta sufijos: <em>ministros</em> → <code>ministr</code>, <em>aprobaron</em> → <code>aprob</code>." },
      { html: fila(stems, function () { return "uno"; }), txt: "Estos son los <strong>términos</strong> que van al índice. La consulta <em>ministro aprueba</em> pasará por la misma tubería y llegará a <code>ministr aprueb</code>… que no calza con <code>aprob</code>: el stemming no es perfecto." },
    ];
  };

  VIS.porter = function () {
    var ws = [["caresses", "sses", "ss"], ["ponies", "ies", "i"], ["ties", "ies", "i"], ["caress", "ss", "ss"], ["cats", "s", ""]];
    function tabla(n) {
      return '<div class="porter">' + ws.map(function (w, i) {
        var raiz = w[0].slice(0, w[0].length - w[1].length);
        var on = i < n, act = i === n - 1;
        return '<div class="pt-f' + (act ? " act" : "") + (on ? "" : " pend") + '"><span>' + raiz + "<u>" + w[1] + "</u></span><i>" + (on ? w[1].toUpperCase() + " → " + (w[2] ? w[2].toUpperCase() : "∅") : "") + "</i><b>" + (on ? raiz + w[2] : "") + "</b></div>";
      }).join("") + "</div>";
    }
    var expl = [
      "Cinco palabras. Para cada una buscamos la regla del paso 1a cuyo sufijo calce y sea el más largo.",
      "<em>caresses</em> termina en <em>sses</em>, <em>ses</em> y <em>s</em>. Gana la más larga: SSES → SS. Resultado <code>caress</code>.",
      "<em>ponies</em>: calzan IES y S; gana IES → I. Resultado <code>poni</code> (no es una palabra, y no importa: solo tiene que ser consistente).",
      "<em>ties</em>: igual, IES → I. Resultado <code>ti</code>.",
      "<em>caress</em>: calzan SS y S. Gana SS → SS, que no cambia nada. Esa regla existe justamente para que S no le corte la última s.",
      "<em>cats</em>: solo calza S → ∅. Resultado <code>cat</code>.",
    ];
    var out = [];
    for (var n = 0; n <= ws.length; n++) out.push({ html: tabla(n), txt: expl[n] });
    return out;
  };

  VIS.permuterm = function () {
    var t = "hello$", rots = [];
    for (var i = 0; i < t.length; i++) rots.push(t.slice(i) + t.slice(0, i));
    function lista(n, hl) {
      return '<div class="pares">' + rots.slice(0, n).map(function (r, i) {
        return '<span class="par tok' + (hl === i ? " hl" : "") + '">' + r + " → hello</span>";
      }).join("") + "</div>";
    }
    return [
      { html: '<p class="crudo">hello → hello$</p>', txt: "Agregamos <code>$</code> al final del término para marcar dónde termina." },
      { html: lista(3), txt: "Rotamos: cada rotación mueve la primera letra al final. Cada una se guarda en el árbol apuntando a <em>hello</em>." },
      { html: lista(6), txt: "Son 6 rotaciones (largo + 1). Este es el costo del índice permuterm: cada término aparece muchas veces." },
      { html: '<p class="crudo">consulta: hel*o  →  hel*o$  →  o$hel*</p>' + lista(6), txt: "Consulta <em>hel*o</em>: le agregamos <code>$</code> y la rotamos hasta que el <code>*</code> quede al final: <code>o$hel*</code>." },
      { html: '<p class="crudo">prefijo o$hel</p>' + lista(6, 4), txt: "Ahora es una búsqueda de prefijo en el árbol: <code>o$hell</code> empieza con <code>o$hel</code>, y apunta a <strong>hello</strong>." },
    ];
  };

  VIS.edicion = function () {
    var a = "fast", b = "cats", D = [];
    for (var i = 0; i <= a.length; i++) { D.push([]); for (var j = 0; j <= b.length; j++) D[i].push(i === 0 ? j : j === 0 ? i : 0); }
    for (i = 1; i <= a.length; i++) for (j = 1; j <= b.length; j++)
      D[i][j] = Math.min(D[i - 1][j] + 1, D[i][j - 1] + 1, D[i - 1][j - 1] + (a[i - 1] !== b[j - 1] ? 1 : 0));
    function tabla(filas, foco) {
      var h = '<table class="vm ed"><thead><tr><th></th><th>ε</th>' + b.split("").map(function (c) { return "<th>" + c + "</th>"; }).join("") + "</tr></thead><tbody>";
      for (var i = 0; i <= a.length; i++) {
        h += "<tr><th>" + (i ? a[i - 1] : "ε") + "</th>";
        for (var j = 0; j <= b.length; j++) {
          var vis = i === 0 || j === 0 || i <= filas;
          var cls = (foco && foco[0] === i && foco[1] === j) ? "b1 foco" : (foco && ((foco[0] - 1 === i && foco[1] === j) || (foco[0] === i && foco[1] - 1 === j) || (foco[0] - 1 === i && foco[1] - 1 === j)) ? "vec" : "");
          if (i === a.length && j === b.length && filas >= a.length && !foco) cls = "res1";
          h += '<td class="' + cls + '">' + (vis ? D[i][j] : "") + "</td>";
        }
        h += "</tr>";
      }
      return h + "</tbody></table>";
    }
    var out = [{ html: tabla(0), txt: "Primera fila y primera columna: transformar en (o desde) la cadena vacía ε cuesta tantas operaciones como letras. D[i][0] = i, D[0][j] = j." }];
    for (i = 1; i <= a.length; i++) {
      var j2 = b.length, c = a[i - 1] === b[j2 - 1];
      out.push({ html: tabla(i, [i, j2]), txt: "Fila <strong>" + a[i - 1] + "</strong>: cada celda es el mínimo entre arriba + 1, izquierda + 1 y diagonal + (0 si las letras son iguales, 1 si no). Por ejemplo D[" + i + "][" + j2 + "] = min(" + (D[i - 1][j2] + 1) + ", " + (D[i][j2 - 1] + 1) + ", " + D[i - 1][j2 - 1] + " + " + (c ? 0 : 1) + ") = " + D[i][j2] + "." });
    }
    out.push({ html: tabla(a.length), txt: "La esquina inferior derecha es la respuesta: la distancia entre <em>fast</em> y <em>cats</em> es <strong>" + D[a.length][b.length] + "</strong>." });
    return out;
  };

  [].forEach.call(document.querySelectorAll(".visual[data-visual]"), function (fig) {
    var gen = VIS[fig.dataset.visual];
    if (!gen) return;
    var cuadros = gen(), k = 0;
    var lienzo = fig.querySelector(".vis-lienzo"), txt = fig.querySelector(".vis-txt");
    var ant = fig.querySelector(".vis-ant"), sig = fig.querySelector(".vis-sig"), rei = fig.querySelector(".vis-rei");
    var cont = fig.querySelector(".vis-cont");
    function pinta() {
      lienzo.innerHTML = cuadros[k].html;
      txt.innerHTML = cuadros[k].txt;
      cont.textContent = (k + 1) + " / " + cuadros.length;
      ant.disabled = k === 0;
      sig.disabled = k === cuadros.length - 1;
    }
    ant.addEventListener("click", function () { if (k > 0) { k--; pinta(); } });
    sig.addEventListener("click", function () { if (k < cuadros.length - 1) { k++; pinta(); } });
    rei.addEventListener("click", function () { k = 0; pinta(); });
    pinta();
  });
})();

/* Python en el navegador con Pyodide. Se descarga solo la primera vez que se ejecuta algo. */
(function () {
  "use strict";
  var editores = document.querySelectorAll(".py");
  if (!editores.length) return;
  var BASE = "https://cdn.jsdelivr.net/pyodide/v0.26.4/full/";
  var listo = null, cola = Promise.resolve();
  function cargar() {
    if (listo) return listo;
    listo = new Promise(function (ok, mal) {
      var s = document.createElement("script");
      s.src = BASE + "pyodide.js";
      s.onload = function () { window.loadPyodide({ indexURL: BASE }).then(ok, mal); };
      s.onerror = function () { mal(new Error("No se pudo descargar Python. Revisa tu conexión.")); };
      document.head.appendChild(s);
    });
    listo.catch(function () { listo = null; });
    return listo;
  }
  function limpiarError(msg) {
    var ls = String(msg).trim().split("\n");
    // deja el traceback desde el codigo del usuario, sin los marcos internos de Pyodide
    var k = -1;
    for (var i = 0; i < ls.length; i++) if (/File "<exec>"/.test(ls[i])) { k = i; break; }
    return (k >= 0 ? ls.slice(k) : ls.slice(-3)).join("\n");
  }

  [].forEach.call(editores, function (ed) {
    var ta = ed.querySelector(".py-cod"), out = ed.querySelector(".py-out");
    var run = ed.querySelector(".py-run"), rest = ed.querySelector(".py-rest");
    var original = ta.value, pruebas = ed.dataset.pruebas;
    var etiqueta = run.textContent;

    function ajustar() { ta.style.height = "auto"; ta.style.height = ta.scrollHeight + 2 + "px"; }
    ta.addEventListener("input", ajustar);
    document.addEventListener("ventana", function (e) { if (e.detail.contains(ta)) ajustar(); });
    ta.addEventListener("keydown", function (e) {
      if (e.key === "Tab" && !e.shiftKey) {
        e.preventDefault();
        var a = ta.selectionStart, b = ta.selectionEnd;
        ta.value = ta.value.slice(0, a) + "    " + ta.value.slice(b);
        ta.selectionStart = ta.selectionEnd = a + 4;
      }
      if (e.key === "Enter" && (e.metaKey || e.ctrlKey)) { e.preventDefault(); run.click(); }
    });
    rest.addEventListener("click", function () { ta.value = original; ajustar(); out.hidden = true; ed.classList.remove("paso", "fallo"); });

    run.addEventListener("click", function () {
      run.disabled = true;
      out.hidden = false;
      ed.classList.remove("paso", "fallo");
      out.textContent = listo ? "Ejecutando…" : "Cargando Python (solo la primera vez, unos segundos)…";
      cola = cola.then(function () { return cargar(); }).then(function (py) {
        var buf = [];
        py.setStdout({ batched: function (s) { buf.push(s); } });
        py.setStderr({ batched: function (s) { buf.push(s); } });
        var ns = py.globals.get("dict")();
        var codigo = ta.value + (pruebas ? "\n\n" + pruebas : "");
        return py.runPythonAsync(codigo, { globals: ns }).then(function () {
          out.textContent = buf.join("\n") || "(sin salida: usa print para ver resultados)";
          if (pruebas) ed.classList.add("paso");
        }, function (err) {
          var m = limpiarError(err.message);
          if (pruebas && /AssertionError/.test(m)) m = "✗ " + m.split("\n").pop().replace(/^AssertionError:\s*/, "");
          out.textContent = (buf.length ? buf.join("\n") + "\n" : "") + m;
          ed.classList.add("fallo");
        }).then(function () { ns.destroy(); });
      }).catch(function (err) {
        out.textContent = err.message;
        ed.classList.add("fallo");
      }).then(function () { run.disabled = false; run.textContent = etiqueta; });
      // una ejecucion a la vez: stdout de Pyodide es global
    });
  });
})();
