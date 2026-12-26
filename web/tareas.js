// Pestañas, tareas e ideas.
(function () {
  const S = { tareas: [], ideas: [] };
  const $ = (id) => document.getElementById(id);
  const hoyISO = () => { const d = new Date(); d.setMinutes(d.getMinutes() - d.getTimezoneOffset()); return d.toISOString().slice(0, 10); };
  function el(tag, attrs, ...kids) {
    const e = document.createElement(tag);
    for (const [k, v] of Object.entries(attrs || {})) {
      if (k === "class") e.className = v; else if (k.startsWith("on")) e.addEventListener(k.slice(2), v);
      else if (v === true) e.setAttribute(k, ""); else if (v !== false && v != null) e.setAttribute(k, v);
    }
    for (const k of kids.flat()) if (k != null) e.append(k.nodeType ? k : document.createTextNode(String(k)));
    return e;
  }

  // ---------- pestañas (la elegida se recuerda en este navegador)
  const tabs = document.querySelectorAll(".tabs button");
  function abrir(t) {
    tabs.forEach((b) => b.setAttribute("aria-selected", String(b.dataset.tab === t)));
    document.querySelectorAll('main > section[id^="p-"]').forEach((p) => { p.hidden = p.id !== "p-" + t; });
    document.dispatchEvent(new CustomEvent("pestana", { detail: t }));
    try { localStorage.setItem("ventaviva-tab", t); } catch (e) {}
  }
  tabs.forEach((b) => b.addEventListener("click", () => abrir(b.dataset.tab)));
  try { const t = localStorage.getItem("ventaviva-tab"); abrir(t && $("t-" + t) ? t : "negocio"); } catch (e) { abrir("negocio"); }
  const db = window.panel.db;
  const sinDb = (msg) => { const a = $("aviso"); a.hidden = false; a.textContent = msg; };
  async function guardar(fn) {
    try { await fn(); } catch (e) { sinDb("No se pudo guardar. Probá de nuevo en unos segundos."); }
  }

  // ---------- render
  function render() {
    // Tareas
    const grupos = [["hoy", "Hoy"], ["semana", "Esta semana"], ["proxima", "Próxima semana"], ["cada-venta", "Siempre"]];
    const box = $("tareas"); box.replaceChildren();
    if (!S.tareas.length) box.append(el("p", { class: "vacio" }, "Sin tareas. Agregá la primera con el formulario de abajo."));
    for (const [g, nombre] of grupos) {
      const ts = S.tareas.filter((t) => t.grupo === g).sort((a, b) => (a.hecha - b.hecha) || ((a.orden || 0) - (b.orden || 0)));
      if (!ts.length) continue;
      const hechas = ts.filter((t) => t.hecha).length;
      box.append(el("h3", {}, nombre + " · " + hechas + "/" + ts.length));
      const l = el("ul", { class: "lista" });
      for (const t of ts) {
        const id = "tk-" + t.id;
        l.append(el("li", { class: "fila" + (t.hecha ? " hecha" : "") },
          el("input", { type: "checkbox", id, checked: !!t.hecha, onchange: (e) => guardar(() => db.doc("tareas/" + t.id).update({ hecha: e.target.checked })) }),
          el("label", { for: id, class: "txt", style: "font: inherit; color: inherit; letter-spacing: 0; display: block" }, t.texto),
          el("button", { class: "x", type: "button", "aria-label": "Borrar tarea", onclick: () => guardar(() => db.doc("tareas/" + t.id).delete()) }, "×")));
      }
      box.append(l);
    }

    // Ideas
    const estados = [["idea", "Ideas"], ["validando", "Validando"], ["aprobada", "Aprobadas"], ["produccion", "En producción"], ["publicada", "Publicadas"]];
    const kb = $("kanban"); kb.replaceChildren();
    estados.forEach(([e, nombre], i) => {
      const its = S.ideas.filter((x) => (x.estado || "idea") === e).sort((a, b) => (a.prioridad || 2) - (b.prioridad || 2));
      const col = el("div", { class: "col" }, el("h3", {}, el("span", {}, nombre), el("span", {}, String(its.length))));
      if (!its.length) col.append(el("p", { class: "muted", style: "margin:0" }, "Vacío"));
      for (const x of its) {
        const prio = { 1: ["Alta", "bad"], 2: ["Media", "warn"], 3: ["Baja", ""] }[x.prioridad || 2];
        col.append(el("div", { class: "idea" },
          el("b", {}, x.titulo),
          el("div", { class: "acc" }, el("span", { class: "chip " + prio[1] }, prio[0]), el("span", { class: "chip" }, x.tipo || "idea"), x.origen ? el("span", { class: "muted" }, x.origen) : null),
          x.nota ? el("div", { class: "muted" }, x.nota) : null,
          el("div", { class: "acc" },
            i > 0 ? el("button", { class: "mini", type: "button", onclick: () => guardar(() => db.doc("ideas/" + x.id).update({ estado: estados[i - 1][0] })) }, "← " + estados[i - 1][1]) : null,
            i < estados.length - 1 ? el("button", { class: "mini", type: "button", onclick: () => guardar(() => db.doc("ideas/" + x.id).update({ estado: estados[i + 1][0] })) }, estados[i + 1][1] + " →") : null,
            el("button", { class: "x", type: "button", "aria-label": "Borrar idea", onclick: () => guardar(() => db.doc("ideas/" + x.id).delete()) }, "×"))));
      }
      kb.append(col);
    });

  }

  // ---------- formularios
  $("f-tarea").addEventListener("submit", (e) => { e.preventDefault(); const texto = $("tarea-texto").value.trim(); if (!texto) return;
    guardar(async () => { await db.collection("tareas").add({ texto, grupo: $("tarea-grupo").value, hecha: false, orden: Date.now() }); $("tarea-texto").value = ""; }); });
  $("f-idea").addEventListener("submit", (e) => { e.preventDefault();
    guardar(async () => { await db.collection("ideas").add({ titulo: $("i-titulo").value.trim(), tipo: $("i-tipo").value, origen: $("i-origen").value.trim(), prioridad: Number($("i-prio").value), nota: $("i-nota").value.trim(), estado: "idea", fecha: hoyISO() });
      ["i-titulo", "i-origen", "i-nota"].forEach((i) => { $(i).value = ""; }); }); });

  // ---------- datos en vivo
  render();
  const err = () => sinDb("Se cortó la conexión con los datos. Recargá la página.");
  for (const c of ["tareas", "ideas"]) db.collection(c).onSnapshot((snap) => { S[c] = snap.docs.map((d) => ({ id: d.id, ...d.data() })); render(); }, err);
})();
