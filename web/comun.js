// Base de las secciones de datos: carga, período elegido, formatos y gráficos. Los números llegan ya calculados (calcular.rs).
window.P = (function () {
  const NS = "http://www.w3.org/2000/svg", DIAS = ["dom", "lun", "mar", "mié", "jue", "vie", "sáb"], $ = (id) => document.getElementById(id);
  const P = { d: null, c: null, estado: {}, periodo: "7", secciones: {}, textos: [], viejo: false }; P.enTareas = (c) => P.textos.some((t) => t.startsWith(c.titulo + " · "));
  try { P.periodo = localStorage.getItem("panel-periodo") === "30" ? "30" : "7"; } catch (e) {}

  const el = P.el = function (tag, attrs, ...kids) {
    const e = tag.startsWith("svg:") ? document.createElementNS(NS, tag.slice(4)) : document.createElement(tag);
    for (const [k, v] of Object.entries(attrs || {})) {
      if (k.startsWith("on")) e.addEventListener(k.slice(2), v); else if (v === true) e.setAttribute(k, ""); else if (v !== false && v != null) e.setAttribute(k, v);
    }
    for (const k of kids.flat(3)) if (k != null && k !== false) e.append(k.nodeType ? k : document.createTextNode(String(k)));
    return e;
  };
  const n = P.n = (x, d = 0) => (x == null ? "—" : Number(x).toLocaleString("es-AR", { minimumFractionDigits: d, maximumFractionDigits: d }));
  const usd = P.usd = (x, d = 0) => (x == null ? "—" : (x < 0 ? "−" : "") + "US$ " + n(Math.abs(x), d));
  P.pct = (x, d = 1) => (x == null ? "—" : n(x, d) + " %");
  P.cant = (x, uno, varios) => n(x) + " " + (x === 1 ? uno : varios);
  P.fecha = (iso) => { const [y, m, d] = iso.slice(0, 10).split("-").map(Number); return new Date(y, m - 1, d); };
  P.dia = (iso) => { const f = P.fecha(iso); return isNaN(f) ? iso : DIAS[f.getDay()] + " " + f.getDate() + "/" + (f.getMonth() + 1); };
  P.per = () => P.d.periodos[P.periodo];
  const nombres = new Intl.DisplayNames(["es-AR"], { type: "region" });
  P.pais = (c) => { try { return nombres.of(c); } catch (e) { return c; } };

  P.delta = function (a, b, alReves) {
    if (a == null || !b) return null;
    const p = Math.round((a - b) / Math.abs(b) * 100), bien = alReves ? p <= 0 : p >= 0;
    return el("span", { class: "delta " + (p === 0 ? "" : bien ? "ok" : "bad") }, (p >= 0 ? "▲ " : "▼ ") + Math.abs(p) + " %");
  };
  P.panel = (titulo, bajada, ...kids) => el("div", { class: "panel" }, titulo && el("div", { class: "fila-cab" }, el("h2", {}, titulo)), bajada && el("p", { class: "muted" }, bajada), ...kids);
  P.chip = (cl, t) => el("span", { class: "chip " + cl }, t);
  P.SENAL = { ganador: ["ok", "Ganador"], mirar: ["warn", "Para mirar"], flojo: ["bad", "Flojo"], "pocos-datos": ["", "Pocos datos"] };

  // ---- globo de ayuda, uno para toda la página
  const globo = el("div", { class: "globo", hidden: true, role: "status" });
  document.body.append(globo);
  P.globo = function (e, ...kids) {
    globo.replaceChildren(...kids.filter(Boolean).map((k) => (k.nodeType ? k : el("div", {}, k)))); globo.hidden = false;
    const r = e.currentTarget.getBoundingClientRect(), x = e.clientX || r.left + r.width / 2, y = e.clientY || r.top, w = globo.offsetWidth, h = globo.offsetHeight;
    globo.style.left = Math.max(8, Math.min(innerWidth - w - 8, x + 14)) + "px"; globo.style.top = (y + h + 24 > innerHeight ? Math.max(8, y - h - 12) : y + 16) + "px";
  };
  P.sinGlobo = () => { globo.hidden = true; };
  P.conGlobo = (f) => ({ onmousemove: (e) => P.globo(e, ...f()), onmouseleave: P.sinGlobo, onfocus: (e) => P.globo(e, ...f()), onblur: P.sinGlobo });
  addEventListener("scroll", P.sinGlobo, { passive: true });

  P.tabla = function (cab, filas, opc = {}) {
    const num = cab.map((c) => c.endsWith(":n"));
    return el("div", { class: "tabla" }, el("table", {},
      el("thead", {}, el("tr", {}, cab.map((c, i) => el("th", { class: num[i] && "n", scope: "col", "aria-sort": opc.orden && opc.orden[0] === i ? (opc.orden[1] < 0 ? "descending" : "ascending") : null },
        opc.ordenar && opc.ordenables[i] ? el("button", { class: "orden", type: "button", onclick: () => opc.ordenar(i) }, c.replace(":n", ""), opc.orden[0] === i ? (opc.orden[1] < 0 ? " ↓" : " ↑") : "") : c.replace(":n", ""))))),
      el("tbody", {}, filas.map((f) => (f.nodeType ? f : el("tr", {}, f.map((c, i) => el("td", { class: num[i] && "n" }, c))))))));
  };

  P.linea = function (vals, color = "--s-ing", w = 120, h = 32) {  // mini tendencia
    const max = Math.max(...vals, 1e-9), x = (i) => 2 + i * (w - 4) / Math.max(1, vals.length - 1), y = (v) => h - 3 - v / max * (h - 6);
    const p = vals.map((v, i) => `${i ? "L" : "M"}${x(i).toFixed(1)} ${y(v).toFixed(1)}`).join("");
    return el("svg:svg", { class: "tend", viewBox: `0 0 ${w} ${h}`, "aria-hidden": "true", preserveAspectRatio: "none" },
      el("svg:path", { d: p + `L${x(vals.length - 1)} ${h}L${x(0)} ${h}Z`, fill: `var(${color})`, "fill-opacity": .12 }),
      el("svg:path", { d: p, fill: "none", stroke: `var(${color})`, "stroke-width": 2, "stroke-linejoin": "round", "vector-effect": "non-scaling-stroke" }));
  };

  // filas con barra: [{t, sub, v, txt, extra, alTocar}]
  P.barras = function (filas, color = "--s-ing") {
    const max = Math.max(...filas.map((f) => f.v || 0), 1e-9);
    return el("ul", { class: "barras" }, filas.map((f) => el("li", {}, el(f.alTocar ? "button" : "div", { class: "barra", type: f.alTocar && "button", onclick: f.alTocar },
      el("span", { class: "bt" }, f.t, f.sub && el("small", {}, f.sub)), el("span", { class: "bv" }, f.txt, f.extra && el("small", {}, f.extra)),
      el("span", { class: "bb" }, el("i", { style: `width:${Math.max(f.v > 0 ? 1 : 0, (f.v || 0) / max * 100)}%;background:var(${color})` }))))));
  };

  P.columnas = function (f, series, opc = {}) {  // f: filas; series: [{k, nombre, color, fmt}]
    const chico = innerWidth < 700, W = chico ? 400 : opc.ancho || 900, H = chico ? 200 : opc.alto || 240, izq = 44, abajo = 24, arriba = opc.marcas ? 22 : 10;
    const max = Math.max(1e-9, ...f.flatMap((x) => series.map((s) => x[s.k] || 0)), 1);
    const paso = [1, 2, 5, 10, 20, 25, 50, 100, 200, 250, 500, 1000, 2500, 5000].find((p) => max / p <= 5) || max;
    const tope = Math.ceil(max / paso) * paso, y = (v) => arriba + (H - arriba - abajo) * (1 - v / tope), ancho = (W - izq) / f.length;
    const b = Math.min(20, (ancho * .74 - 2 * (series.length - 1)) / series.length), cada = Math.ceil(f.length / (W / 60));
    const svg = el("svg:svg", { viewBox: `0 0 ${W} ${H}`, role: "img", "aria-label": opc.etiqueta || "" });
    for (let v = 0; v <= tope + 1e-9; v += paso) svg.append(el("svg:line", { class: "regla", x1: izq, x2: W, y1: y(v), y2: y(v) }), el("svg:text", { x: izq - 8, y: y(v) + 4, "text-anchor": "end" }, n(v)));
    if (opc.meta && opc.meta <= tope) svg.append(el("svg:line", { class: "meta", x1: izq, x2: W, y1: y(opc.meta), y2: y(opc.meta) }));
    f.forEach((x, i) => {
      const cx = izq + ancho * (i + .5), parcial = opc.parcial && i === f.length - 1, x0 = cx - (b * series.length + 2 * (series.length - 1)) / 2;
      series.forEach((s, j) => {
        const v = x[s.k] || 0, h = y(0) - y(v); if (h < .5) return; const r = Math.min(4, h, b / 2);
        svg.append(el("svg:path", { "fill-opacity": parcial ? .5 : 1, fill: `var(${s.color})`, d: `M${x0 + j * (b + 2)} ${y(0)}v${-(h - r)}q0 ${-r} ${r} ${-r}h${b - 2 * r}q${r} 0 ${r} ${r}v${h - r}z` }));
      });
      if (opc.marcas && opc.marcas[x.dia]) { const alto = Math.min(...series.map((s) => y(x[s.k] || 0))) - 9; svg.append(el("svg:rect", { class: "marca", x: cx - 4, y: alto - 4, width: 8, height: 8, transform: `rotate(45 ${cx} ${alto})` })); }
      if ((f.length - 1 - i) % cada === 0) svg.append(el("svg:text", { x: cx, y: H - 6, "text-anchor": "middle" }, opc.eje(x, parcial)));
      svg.append(el("svg:rect", { class: "zona", x: izq + ancho * i, y: 0, width: ancho, height: H, tabindex: 0, "aria-label": opc.detalle(x, parcial).join(". "), ...P.conGlobo(() => { const [t, ...r] = opc.detalle(x, parcial); return [el("b", {}, t), ...r]; }) }));
    });
    return el("div", {}, series.length > 1 && el("div", { class: "leyenda" }, series.map((s) => el("span", { style: `--c:var(${s.color})` }, s.nombre))), el("div", { class: "graf" }, svg));
  };

  P.embudo = function (pasos) {  // [{t, v}]
    const max = pasos[0].v || 1;
    return el("div", { class: "embudo" }, pasos.map((p, i) => el("div", {}, el("b", {}, n(p.v)), el("span", {}, p.t), el("i", { style: `height:${Math.max(4, (p.v || 0) / max * 64)}px` }),
      el("small", {}, i ? (pasos[i - 1].v ? n(p.v / pasos[i - 1].v * 100, 1) + " % del paso anterior" : "—") : "100 %"))));
  };

  // ---- datos
  const NEG = () => Object.keys(P.secciones);
  P.actual = () => (document.querySelector('.tabs [aria-selected="true"]') || { dataset: {} }).dataset.tab;
  P.pintar = function () {
    const t = P.actual(), s = P.secciones[t]; pintarCima(!!s); P.sinGlobo();
    if (!s) return;
    const raiz = $("p-" + t);
    if (!P.d && P.viejo) return raiz.replaceChildren(P.panel("Sin conexión con el programa", "Fijate que Ventaviva esté abierto (el ícono al lado del reloj) y recargá."));
    if (!P.d && t !== "ajustes") {
      if (!P.estado.listo && !P.estado.corriendo) return raiz.replaceChildren(P.bienvenida());
      return raiz.replaceChildren(P.panel(P.estado.corriendo ? "Trayendo tus datos" : "Todavía no hay datos", P.estado.corriendo ? "La primera vez tarda entre 5 y 10 minutos. Podés cerrar la ventana: sigue solo y aparecen acá." : "Tocá «Actualizar» para traerlos."), P.estado.error && el("div", { class: "aviso" }, P.estado.error.texto));
    }
    raiz.replaceChildren(...s().filter(Boolean));
  };
  function pintarCima(si) {
    const c = $("cima-datos"); c.hidden = !si; if (!si) return;
    const g = P.d && P.d.generado, horas = g ? (Date.now() - new Date(g)) / 36e5 : 0, e = P.estado.error;
    $("negocio-nombre").textContent = (P.d && P.d.ajustes && P.d.ajustes.negocio) || "";
    c.replaceChildren(...[
      P.estado.ejemplo && el("button", { class: "chip warn ejemplo", type: "button", title: "Conectar tus cuentas", onclick: () => $("t-ajustes").click() }, "Datos inventados"),
      P.d && el("div", { class: "seg2", role: "group", "aria-label": "Período" }, ["7", "30"].map((p) => el("button", { type: "button", "aria-pressed": String(P.periodo === p), onclick: () => { P.periodo = p; try { localStorage.setItem("panel-periodo", p); } catch (x) {} P.pintar(); } }, p + " días"))),
      el("span", { class: "frescura " + (e || horas > 14 ? "bad" : ""), title: e ? e.texto : "" }, P.estado.corriendo ? "Actualizando…" : e ? "Falló la última actualización" : g ? "Actualizado " + (new Date(g).toDateString() === new Date().toDateString() ? "" : P.dia(g) + " ") + g.slice(11, 16) : ""),
      el("button", { class: "b sec", type: "button", disabled: P.estado.corriendo, onclick: () => P.actualizar(false) }, "Actualizar")].filter(Boolean));
  }
  P.actualizar = async function (consejos) {
    try { await window.panel.pedir("/api/negocio/actualizar", { method: "POST", body: JSON.stringify({ consejos }) }); } catch (e) { alert("No se pudo: " + e.message); }
    P.cargar();
  };
  let firma = "";
  P.cargar = async function () {
    let e; try { e = await window.panel.pedir("/api/negocio"); } catch (x) { if (!P.d) { P.viejo = true; P.pintar(); } return; }
    P.viejo = false;
    try { P.textos = (await window.panel.pedir("/api/col/tareas")).map((t) => t.texto || ""); } catch (x) {}
    const f = JSON.stringify(e), nuevos = !P.d || e.ejemplo !== P.estado.ejemplo || e.generado !== P.estado.generado || e.consejos !== P.estado.consejos;
    if (f === firma) return;
    if (nuevos) { try { const r = await window.panel.pedir("/api/negocio/datos"); P.d = r.datos; P.c = r.consejos; } catch (x) { return; } }
    firma = f; P.estado = e;
    if (nuevos) P.pintar(); else pintarCima(!!P.secciones[P.actual()]);
  };
  P.recargar = () => { firma = ""; P.estado = {}; return P.cargar(); };  // después de guardar algo que cambia las cuentas
  document.addEventListener("pestana", () => P.pintar());
  return P;
})();
