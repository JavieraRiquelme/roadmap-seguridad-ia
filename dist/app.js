/* Interactividad del roadmap. Todo se guarda en localStorage de este navegador.
   Cada bloque esta envuelto en try/catch porque el almacenamiento puede fallar
   (ventana privada, permisos, etc.) sin que la pagina deje de funcionar. */
(function () {
  "use strict";

  var NS = "roadmap-seg-ia:";
  function load(key, fallback) {
    try { var v = localStorage.getItem(NS + key); return v == null ? fallback : JSON.parse(v); }
    catch (e) { return fallback; }
  }
  function save(key, value) {
    try { localStorage.setItem(NS + key, JSON.stringify(value)); } catch (e) {}
  }

  /* ---------- 1. Tareas + barra de progreso ---------- */
  var tasks = [].slice.call(document.querySelectorAll("input.task"));
  var doneMap = load("tasks", {});
  var fill = document.getElementById("bar-fill");
  var label = document.getElementById("pct-label");

  function refreshProgress() {
    var done = tasks.filter(function (t) { return t.checked; }).length;
    var total = tasks.length;
    var pct = total ? Math.round((done / total) * 100) : 0;
    if (fill) fill.style.width = pct + "%";
    if (label) label.textContent = done + " / " + total + " tareas · " + pct + "%";
    document.querySelectorAll(".phase").forEach(function (ph) {
      var ins = ph.querySelectorAll("input.task");
      var all = ins.length > 0 && [].every.call(ins, function (i) { return i.checked; });
      ph.classList.toggle("done-all", all);
    });
  }

  tasks.forEach(function (t) {
    if (doneMap[t.id]) t.checked = true;
    t.addEventListener("change", function () {
      doneMap[t.id] = t.checked;
      save("tasks", doneMap);
      refreshProgress();
    });
  });
  refreshProgress();

  var resetBtn = document.getElementById("reset-btn");
  if (resetBtn) {
    resetBtn.addEventListener("click", function () {
      doneMap = {};
      save("tasks", doneMap);
      tasks.forEach(function (t) { t.checked = false; });
      refreshProgress();
    });
  }

  /* ---------- 2. Planificador semanal (autoguardado) ---------- */
  var planMap = load("plan", {});
  [].slice.call(document.querySelectorAll("textarea.plan")).forEach(function (ta) {
    if (planMap[ta.id]) ta.value = planMap[ta.id];
    ta.addEventListener("input", function () {
      planMap[ta.id] = ta.value;
      save("plan", planMap);
    });
  });

  /* ---------- 3. Metas con fecha ---------- */
  var goals = load("goals", []);
  var listEl = document.getElementById("goal-list");
  var emptyEl = document.getElementById("goal-empty");
  var textEl = document.getElementById("goal-text");
  var dateEl = document.getElementById("goal-date");
  var addEl = document.getElementById("goal-add");

  function fmtDate(iso) {
    if (!iso) return "sin fecha";
    var p = iso.split("-");
    if (p.length !== 3) return iso;
    return p[2] + "/" + p[1] + "/" + p[0];
  }

  function renderGoals() {
    if (!listEl) return;
    listEl.innerHTML = "";
    if (emptyEl) emptyEl.style.display = goals.length ? "none" : "block";
    // ordenar: pendientes primero, luego por fecha
    goals
      .map(function (g, i) { return { g: g, i: i }; })
      .sort(function (a, b) {
        if (a.g.done !== b.g.done) return a.g.done ? 1 : -1;
        var da = a.g.date || "9999", db = b.g.date || "9999";
        return da < db ? -1 : da > db ? 1 : 0;
      })
      .forEach(function (wrap) {
        var g = wrap.g, idx = wrap.i;
        var li = document.createElement("li");
        if (g.done) li.className = "done";

        var cb = document.createElement("input");
        cb.type = "checkbox"; cb.checked = !!g.done;
        cb.addEventListener("change", function () { goals[idx].done = cb.checked; save("goals", goals); renderGoals(); });

        var txt = document.createElement("span");
        txt.className = "g-text"; txt.textContent = g.text;

        var dt = document.createElement("span");
        dt.className = "g-date"; dt.textContent = fmtDate(g.date);

        var del = document.createElement("button");
        del.className = "g-del"; del.type = "button"; del.textContent = "×";
        del.title = "Eliminar";
        del.addEventListener("click", function () { goals.splice(idx, 1); save("goals", goals); renderGoals(); });

        li.appendChild(cb); li.appendChild(txt); li.appendChild(dt); li.appendChild(del);
        listEl.appendChild(li);
      });
  }

  function addGoal() {
    if (!textEl) return;
    var t = textEl.value.trim();
    if (!t) { textEl.focus(); return; }
    goals.push({ text: t, date: dateEl ? dateEl.value : "", done: false });
    save("goals", goals);
    textEl.value = ""; if (dateEl) dateEl.value = "";
    renderGoals();
    textEl.focus();
  }

  if (addEl) addEl.addEventListener("click", addGoal);
  if (textEl) textEl.addEventListener("keydown", function (e) { if (e.key === "Enter") addGoal(); });
  renderGoals();

  /* ---------- 5. Resumen del panel (lee lo guardado por otras vistas) ---------- */
  var sTasks = document.getElementById("s-tasks");
  if (sTasks) {
    var storedTasks = load("tasks", {});
    var doneCount = Object.keys(storedTasks).filter(function (k) { return storedTasks[k]; }).length;
    var pend = goals.filter(function (g) { return !g.done; }).length;
    var daysWithPlan = Object.keys(planMap).filter(function (k) { return (planMap[k] || "").trim(); }).length;
    sTasks.textContent = doneCount;
    var sg = document.getElementById("s-goals"); if (sg) sg.textContent = pend;
    var sd = document.getElementById("s-days"); if (sd) sd.textContent = daysWithPlan;
  }

  /* ---------- 4. Filtro de recursos ---------- */
  var chips = [].slice.call(document.querySelectorAll(".chip"));
  var cards = [].slice.call(document.querySelectorAll(".recurso"));
  chips.forEach(function (chip) {
    chip.addEventListener("click", function () {
      var f = chip.getAttribute("data-filter");
      chips.forEach(function (c) { c.classList.toggle("active", c === chip); });
      cards.forEach(function (card) {
        var show = f === "todos" || card.getAttribute("data-tag") === f;
        card.classList.toggle("hidden", !show);
      });
    });
  });
})();
