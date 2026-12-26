// Galería de anuncios, Simulador, Cambios, Ganancia y Avisos.
(function () {
  const { el, n, usd, pct, dia, delta, panel, chip, tabla, barras, columnas, SENAL } = P;
  const pocos = (t) => el("p", { class: "vacio" }, t), suma = (l, k) => l.reduce((t, x) => t + (x[k] || 0), 0);
  const falta = () => [panel("Falta una actualización", "Estos datos llegan con la próxima. Tocá «Actualizar».")];
  const kpi = (t, v, s, cl) => el("div", { class: "kpi " + (cl || "") }, el("span", { class: "l" }, t), el("span", { class: "v" }, v), el("span", { class: "s" }, s));
  const guardar = (doc, d) => window.panel.pedir("/api/doc/config/" + doc, { method: "PUT", body: JSON.stringify(d) });

  // ================================================================ GALERÍA (dentro de Anuncios)
  const G = { por: "gasto", estilo: "" };
  const src = (k, ext) => "anuncios/" + encodeURIComponent(k) + ext;
  P.foto = (a) => { const p = (P.d.piezas || {})[a.pieza]; return p ? el("img", { class: "foto", src: src(a.pieza, ".jpg"), alt: "", loading: "lazy", width: 40, height: 56 }) : null; };
  function verPieza(p) {
    const i = P.d.piezas[p.k], d = el("dialog", { class: "visor", "aria-label": p.nombre, onclick: (e) => { if (e.target === d) d.close(); }, onclose: () => d.remove() },
      el("div", { class: "visor-c" }, i.video ? el("video", { src: src(p.k, ".mp4"), poster: src(p.k, ".jpg"), controls: true, autoplay: true, playsinline: true }) : el("img", { src: src(p.k, ".jpg"), alt: p.nombre }),
        el("div", {}, el("div", { class: "fila-cab" }, el("h2", {}, p.nombre), el("button", { class: "b sec", type: "button", onclick: () => d.close() }, "Cerrar")), i.titulo && el("b", {}, i.titulo), el("p", { class: "texto-an" }, i.texto),
          tabla(["Anuncio", "Gasto:n", "Ventas:n", "ROAS:n"], p.as.map((a) => [a.nombre, usd(a.gasto, 2), n(a.ventas), n(a.roas, 2)])))));
    document.body.append(d); d.showModal();
  }
  P.galeria = function (as) {
    const fotos = P.d.piezas || {}; if (!Object.keys(fotos).length || !as.length || !as[0].pieza) return null;
    const m = {};
    for (const a of as) { const p = m[a.pieza] = m[a.pieza] || { k: a.pieza, estilo: a.estilo, as: [] }; p.as.push(a); }
    const cerrar = (p) => { for (const k of ["gasto", "ventas", "ingresos", "impresiones", "clics"]) p[k] = suma(p.as, k); p.roas = p.gasto ? p.ingresos / p.gasto : 0; p.ctr = p.impresiones ? p.clics / p.impresiones * 100 : 0; p.cpa = p.ventas ? p.gasto / p.ventas : null; return p; };
    const ps = Object.values(m).map(cerrar), es = {};
    for (const p of ps) { p.as.sort((a, b) => b.gasto - a.gasto); p.nombre = p.as[0].nombre; p.senal = p.ventas >= 5 && p.roas >= 2 ? "ganador" : p.gasto >= 15 && p.roas < 1.3 ? "flojo" : p.ventas >= 5 || p.gasto >= 15 ? "mirar" : "pocos-datos"; const e = es[p.estilo] = es[p.estilo] || { k: p.estilo, as: [], n: 0 }; e.as.push(...p.as); e.n++; }
    const caja = el("div", { class: "galeria" });
    const ver = () => {
      const l = ps.filter((p) => !G.estilo || p.estilo === G.estilo).sort((a, b) => (b[G.por] || 0) - (a[G.por] || 0) || b.gasto - a.gasto).filter((p) => G.por !== "roas" || p.gasto >= 5);
      caja.replaceChildren(...l.slice(0, 18).map((p) => el("button", { class: "pieza", type: "button", disabled: !fotos[p.k], onclick: () => verPieza(p), "aria-label": "Ver " + p.nombre },
        el("span", { class: "pieza-f" }, fotos[p.k] ? el("img", { src: src(p.k, ".jpg"), alt: "", loading: "lazy" }) : "Sin imagen", fotos[p.k] && fotos[p.k].video && el("i", { class: "play", "aria-hidden": "true" }), chip(...SENAL[p.senal])),
        el("span", { class: "pieza-t" }, el("b", {}, p.nombre), el("small", {}, p.estilo + (p.as.length > 1 ? " · " + p.as.length + " anuncios" : "")), el("span", { class: "pieza-n" }, el("span", {}, el("b", {}, n(p.roas, 2)), "ROAS"), el("span", {}, el("b", {}, n(p.ventas)), p.ventas === 1 ? "venta" : "ventas"), el("span", {}, el("b", {}, usd(p.gasto)), "gasto"))))));
    };
    const sel = (t, o, k) => el("label", { class: "tilde" }, t, el("select", { onchange: (e) => { G[k] = e.target.value; ver(); } }, o.map(([v, x]) => el("option", { value: v, selected: G[k] === v }, x))));
    ver();
    const E = Object.values(es).map(cerrar).sort((a, b) => b.gasto - a.gasto);
    return panel("Qué estilo vende", "Los anuncios iguales de distintos países se suman. Tocá uno para verlo.",
      tabla(["Estilo", "Piezas:n", "Gasto:n", "Ventas:n", "Facturado:n", "ROAS:n", "Costo por venta:n", "CTR:n"], E.map((e) => [e.k, n(e.n), usd(e.gasto), n(e.ventas), usd(e.ingresos), n(e.roas, 2), usd(e.cpa, 2), pct(e.ctr, 1)])),
      el("div", { class: "acc" }, sel("Ordenar por", [["gasto", "Gasto"], ["ventas", "Ventas"], ["roas", "ROAS"], ["ctr", "CTR"]], "por"), sel("Estilo", [["", "Todos"], ...E.map((e) => [e.k, e.k])], "estilo")), caja);
  };

  // ================================================================ SIMULADOR
  let S = null;
  P.secciones.simulador = () => {
    const g = P.d.ganancia; if (!g) return falta();
    const k = +P.periodo, t = P.per().total, com = (g.periodos[P.periodo].comision_pct || 0) / 100, imp = 1 + g.costos.impuesto_meta / 100, propio = P.d.ajustes.objetivo_dia, meta = propio || Math.max(10, Math.round(t.ingresos / k * 2 / 10) * 10);
    const base = { gasto: t.gasto / k, ticket: t.ticket, cpa: t.cpa, k: P.periodo };
    if (!base.cpa || !base.ticket) return [pocos("Hacen falta ventas y gasto en el período para simular.")];
    if (!S || S.k !== P.periodo) S = { ...base, freno: 15 };
    const cuenta = (s) => { const cpa = s.cpa * (1 + s.freno / 100) ** Math.max(0, Math.log2(s.gasto / base.gasto)), ventas = s.gasto / cpa, ing = ventas * s.ticket; return { cpa, ventas, ing, roas: ing / s.gasto, queda: ing * (1 - com) - s.gasto * imp - g.fijo_dia }; };
    const hoy = cuenta({ ...base, freno: 0 }), res = el("div", { class: "sim-res" }), camino = el("div", { class: "panel" });
    const ctl = {};
    const barra = (id, t, min, max, paso, ver, leer, poner, nota) => {
      const v = el("output", { class: "sim-v" }), i = el("input", { type: "range", min, max, step: paso, "aria-label": t, oninput: () => { poner(+i.value); pintar(); } });
      ctl[id] = () => { i.value = leer(); v.textContent = ver(leer()); i.setAttribute("aria-valuetext", v.textContent); i.style.setProperty("--p", (Math.min(max, Math.max(min, leer())) - min) / (max - min) * 100 + "%"); };
      return el("div", { class: "sim-c" }, el("div", { class: "fila-cab" }, el("b", {}, t), v), i, el("small", { class: "muted" }, nota));
    };
    const controles = el("div", { class: "panel" }, el("div", { class: "fila-cab" }, el("h2", {}, "Mové las palancas"), el("button", { class: "b sec", type: "button", onclick: () => { S = { ...base, freno: 15 }; pintar(); } }, "Volver a hoy")),
      barra("gasto", "Presupuesto por día", 10, Math.max(500, Math.ceil(base.gasto * 5 / 50) * 50), 1, (v) => usd(v), () => S.gasto, (v) => { S.gasto = v; }, "Hoy gastás " + usd(base.gasto) + " por día."),
      barra("roas", "ROAS", .8, 6, .05, (v) => n(v, 2), () => S.ticket / S.cpa, (v) => { S.cpa = S.ticket / v; }, "Hoy: " + n(hoy.roas, 2) + ". Sube con mejores anuncios o si compra más gente de la que entra."),
      barra("ticket", "Ticket promedio", 5, 40, .1, (v) => usd(v, 2), () => S.ticket, (v) => { S.ticket = v; }, "Hoy: " + usd(base.ticket, 2) + ". Sube con la casilla y la oferta post-compra, y arrastra al ROAS."),
      el("label", { class: "tilde sim-f" }, "Si duplicás el presupuesto, cada venta sale", el("select", { onchange: (e) => { S.freno = +e.target.value; pintar(); } }, [[0, "lo mismo"], [15, "15 % más"], [30, "30 % más"], [50, "50 % más"]].map(([v, x]) => el("option", { value: v, selected: S.freno === v }, x)))),
      el("p", { class: "muted" }, "Ese porcentaje es una suposición: al gastar más, Meta suele llegar a gente menos interesada."));
    function buscar(k, a, b) { const f = (x) => cuenta({ ...base, freno: S.freno, [k]: x }).ing; if ((f(b) - meta) * (f(a) - meta) > 0) return null; for (let i = 0; i < 60; i++) { const m = (a + b) / 2; ((f(m) < meta) === (f(a) < meta)) ? a = m : b = m; } return (a + b) / 2; }
    function pintar() {
      for (const f of Object.values(ctl)) f();
      const r = cuenta(S), p = r.ing / meta, L = 2 * Math.PI * 52, c = (t, v, s, cl) => el("div", {}, el("span", {}, t), el("b", { class: cl }, v), el("small", {}, s));
      res.replaceChildren(el("div", { class: "objetivo" },
        el("svg:svg", { viewBox: "0 0 120 120", role: "img", "aria-label": Math.round(p * 100) + " % del objetivo" }, el("svg:circle", { class: "aro", cx: 60, cy: 60, r: 52 }), el("svg:circle", { class: "aro lleno", cx: 60, cy: 60, r: 52, "stroke-dasharray": `${Math.min(1, p) * L} ${L}`, transform: "rotate(-90 60 60)" }), el("svg:text", { x: 60, y: 71, "text-anchor": "middle" }, Math.round(p * 100) + "%")),
        el("div", {}, el("span", { class: "muted" }, "Facturarías por día"), el("div", { class: "grande" }, usd(r.ing), el("small", {}, " de " + usd(meta))), el("span", { class: "muted" }, "Hoy: " + usd(hoy.ing)))),
        el("div", { class: "tira sim-t" }, c("Ventas por día", n(r.ventas, 1), "hoy " + n(hoy.ventas, 1)), c("Costo por venta", usd(r.cpa, 2), "hoy " + usd(hoy.cpa, 2)), c("ROAS que queda", n(r.roas, 2), "no perdés desde " + n(g.roas_minimo, 2)), c("Ganancia por día", usd(r.queda), "hoy " + usd(hoy.queda), r.queda < 0 ? "mal" : ""), c("Ganancia por mes", usd(r.queda * 30.4), "hoy " + usd(hoy.queda * 30.4), r.queda < 0 ? "mal" : "")));
      // --- qué palanca conviene
      const x = { ...base, freno: S.freno }, dif = (y) => cuenta({ ...x, ...y }).queda - hoy.queda;
      const L10 = [{ t: "Ticket 10 % más alto", sub: "De " + usd(base.ticket, 2) + " a " + usd(base.ticket * 1.1, 2), v: dif({ ticket: base.ticket * 1.1 }) }, { t: "Cada venta 10 % más barata", sub: "De " + usd(base.cpa, 2) + " a " + usd(base.cpa * .9, 2), v: dif({ cpa: base.cpa * .9 }) }, { t: "Presupuesto 10 % más alto", sub: "De " + usd(base.gasto) + " a " + usd(base.gasto * 1.1), v: dif({ gasto: base.gasto * 1.1 }) }].sort((a, b) => b.v - a.v);
      const bg = buscar("gasto", 1, base.gasto * 60), bt = buscar("ticket", 1, 400), bc = buscar("cpa", .05, 200), sem = bg && bg > base.gasto ? Math.ceil(Math.log(bg / base.gasto) / Math.log(1.2)) : 0, conBg = bg && cuenta({ ...x, gasto: bg });
      const llega = P.fecha(P.d.fechas.HOY); llega.setDate(llega.getDate() + sem * 7);
      const pasa = hoy.ing >= meta;
      camino.replaceChildren(el("h2", {}, "Qué conviene tocar primero"),
        el("p", {}, L10[0].v > 0 ? el("b", {}, L10[0].t + ": ") : null, L10[0].v > 0 ? "es lo que más ganancia deja con el mismo esfuerzo, " + usd(L10[0].v, 2) + " más por día." : "Con estos números ninguna palanca de 10 % suma ganancia."),
        el("div", { class: "grid2" }, el("div", {}, el("h3", {}, "Ganancia extra por día con un 10 % de mejora"), barras(L10.map((l) => ({ t: l.t, sub: l.sub, v: Math.max(0, l.v), txt: (l.v > 0 ? "+" : "") + usd(l.v, 2) })))),
          el("div", {}, el("h3", {}, "Para llegar a " + usd(meta) + " tocando una sola"), pasa ? el("p", {}, "Ya estás en " + usd(hoy.ing) + " por día.") : tabla(["Palanca", "Hoy:n", "Haría falta:n"], [["Presupuesto por día", usd(base.gasto), usd(bg)], ["Ticket promedio", usd(base.ticket, 2), usd(bt, 2)], ["Costo por venta", usd(base.cpa, 2), usd(bc, 2)]]),
            !pasa && sem ? el("p", { class: "muted" }, "Solo con presupuesto, subiendo 20 % cada 7 días, " + (sem === 1 ? "es 1 semana" : "son " + sem + " semanas") + " (cerca del " + dia(llega.getFullYear() + "-" + (llega.getMonth() + 1) + "-" + llega.getDate()) + ") y quedarían " + usd(conBg.queda) + " de ganancia por día.") : null)));
    }
    pintar();
    return [el("div", { class: "con-lado sim" }, el("div", { class: "panel" }, el("h2", {}, "Cuánto facturarías"), res), controles), camino,
      el("p", { class: "muted" }, "Parte del promedio de los últimos " + P.periodo + " días, con tus comisiones y gastos de la pestaña Ganancia. Es una cuenta, no una promesa." + (propio ? "" : " Como no cargaste un objetivo en Ajustes, usa el doble de lo que facturás hoy."))];
  };

  // ================================================================ CAMBIOS
  const DONDE = { meta: "Meta", impultienda: "Impultienda", nota: "Nota tuya" }, VER = { mejor: ["ok", "Mejoró"], igual: ["", "Parecido"], peor: ["bad", "Empeoró"], pocos: ["", "Pocas ventas para saber"], nuevo: ["", "Es nuevo: no hay antes"] };
  const F = { donde: "", todos: false };
  P.marcas = (c) => { const m = {}; for (const x of c || []) (m[x.dia] = m[x.dia] || []).push(x); return m; };
  P.textoMarca = (l) => [...l.slice(0, 4).map((x) => el("div", { class: "g-c" }, "◆ " + x.nombre + ": " + x.que.map((q) => q[0]).slice(0, 2).join(", ").toLowerCase())), l.length > 4 && el("div", {}, "y " + (l.length - 4) + " más")];
  function tarjeta(x) {
    const imp = x.donde === "impultienda", a = x.antes, d = x.despues, fila = (t, f, b) => el("tr", {}, el("td", {}, t), el("td", { class: "n" }, a ? f(a) : "—"), el("td", { class: "n" }, d ? f(d) : "—"), el("td", { class: "n" }, a && d && b ? delta(b(d), b(a)) : ""));
    return el("article", { class: "consejo cambio-t" }, el("div", { class: "acc" }, chip(x.donde === "nota" ? "warn" : "", DONDE[x.donde]), x.listo ? chip(...VER[x.veredicto]) : chip("", "Se ve el " + dia(x.se_ve)), el("span", { class: "muted" }, dia(x.dia) + " " + x.hora)),
      el("h3", {}, x.nombre), el("ul", { class: "que" }, x.que.map(([t, o]) => el("li", {}, t, o.length ? el("small", {}, o.slice(0, 3).join(", ") + (o.length > 3 ? " y " + (o.length - 3) + " más" : "")) : null))),
      a && !d ? el("p", { class: "muted" }, "Venía así por día: " + (imp ? "" : usd(a.gasto, 2) + " de gasto, ") + usd(a.ingresos, 2) + " facturados" + (imp ? "" : ", ROAS " + n(a.roas, 2)) + ".") : d && !a ? el("p", { class: "muted" }, (d.dias === 1 ? "Su primer día completo: " : "Sus primeros " + d.dias + " días, por día: ") + (imp ? "" : usd(d.gasto, 2) + " de gasto, ") + usd(d.ingresos, 2) + " facturados" + (imp ? "" : ", ROAS " + n(d.roas, 2)) + ".") : d ? el("div", { class: "tabla" }, el("table", {}, el("thead", {}, el("tr", {}, el("th", {}, "Por día"), el("th", { class: "n" }, "7 días antes"), el("th", { class: "n" }, d && d.dias < 7 ? d.dias + (d.dias === 1 ? " día" : " días") + " después" : "7 días después"), el("th", {}, ""))),
        el("tbody", {}, imp ? null : fila("Gasto", (v) => usd(v.gasto, 2)), fila("Facturado", (v) => usd(v.ingresos, 2), (v) => v.ingresos), fila(imp ? "Ventas" : "Compras", (v) => n(v.compras / v.dias, 1), (v) => v.compras / v.dias), imp ? null : fila("ROAS", (v) => n(v.roas, 2), (v) => v.roas)))) : el("p", { class: "muted" }, "Es nueva: todavía no hay con qué comparar."),
      x.donde === "nota" ? el("div", {}, el("button", { class: "b sec", type: "button", onclick: async () => { if (confirm("¿Borrar esta nota?")) { await window.panel.pedir("/api/doc/notas/" + x.id, { method: "DELETE" }); P.recargar(); } } }, "Borrar nota")) : null);
  }
  P.secciones.cambios = () => {
    const c = P.d.cambios; if (!c) return falta();
    const f = P.d.por_dia.slice(P.periodo === "7" ? -15 : -31), l = c.filter((x) => !F.donde || x.donde === F.donde), listos = c.filter((x) => x.listo && ["mejor", "peor", "igual"].includes(x.veredicto)), marcas = P.marcas(l), ver = F.todos ? l : l.slice(0, 12);
    const cuantos = (v, uno, varios) => { const k = listos.filter((x) => x.veredicto === v).length; return k + " " + (k === 1 ? uno : varios); };
    const txt = el("input", { type: "text", placeholder: "Qué cambiaste. Ejemplo: cambié el video de la landing", maxlength: 160, "aria-label": "Qué cambiaste" }), fe = el("input", { type: "date", value: P.d.fechas.HOY, max: P.d.fechas.HOY, "aria-label": "Fecha" });
    return [
      panel("Facturado y gasto, con cada cambio marcado", null, columnas(f, [{ k: "ingresos", nombre: "Facturado (US$)", color: "--s-ing" }, { k: "gasto", nombre: "Gasto en anuncios (US$)", color: "--s-gas" }], { marcas, parcial: true, etiqueta: "Facturado y gasto por día con los cambios marcados; el detalle está abajo.", eje: (x, h) => (h ? "hoy" : dia(x.dia).split(" ")[1]), detalle: (x, h) => [dia(x.dia) + (h ? " (hasta ahora)" : ""), "Facturado " + usd(x.ingresos, 2) + " · gasto " + usd(x.gasto, 2), ...P.textoMarca(marcas[x.dia] || []).filter(Boolean)] }),
        el("p", { class: "muted" }, "Cada rombo es un día con cambios. Pasá el mouse para ver cuáles.")),
      el("div", { class: "panel" }, el("div", { class: "fila-cab" }, el("h2", {}, "Qué pasó después de cada cambio"), el("select", { class: "sel-c", "aria-label": "Dónde", onchange: (e) => { F.donde = e.target.value; P.pintar(); } }, el("option", { value: "" }, "Todos"), Object.entries(DONDE).map(([k, v]) => el("option", { value: k, selected: F.donde === k }, v)))),
        el("p", { class: "muted" }, (listos.length ? "Con 7 días cumplidos y ventas suficientes: " + cuantos("mejor", "mejoró", "mejoraron") + ", " + cuantos("igual", "quedó parecido", "quedaron parecidos") + " y " + cuantos("peor", "empeoró", "empeoraron") + ". " : "") + "En Meta se mira el ROAS que mide Meta; en Impultienda, lo que facturó la tienda. Puede haber otras causas."),
        ver.length ? el("div", { class: "consejos" }, ver.map(tarjeta)) : pocos("No hay cambios anotados."), l.length > 12 ? el("button", { class: "b sec", type: "button", onclick: () => { F.todos = !F.todos; P.pintar(); } }, F.todos ? "Ver los últimos 12" : "Ver los " + l.length) : null),
      el("form", { class: "panel", onsubmit: async (e) => { e.preventDefault(); if (!txt.value.trim()) return txt.focus(); await window.panel.pedir("/api/col/notas", { method: "POST", body: JSON.stringify({ cuando: fe.value + "T" + new Date().toTimeString().slice(0, 5), texto: txt.value.trim() }) }); P.recargar(); } },
        el("h2", {}, "Anotar un cambio a mano"), el("p", { class: "muted" }, "Los de Meta entran solos. De Impultienda entran las landings, los precios, los productos, las pruebas A/B y las formas de pago."), el("div", { class: "nota-f" }, txt, fe, el("button", { class: "b", type: "submit" }, "Anotar")))];
  };

  // ================================================================ GANANCIA
  function cascada(x, c) {
    const f = [["Facturado", x.ingresos, "ing"], ["Anuncios", -x.gasto], x.impuesto_meta && ["Impuestos de los anuncios", -x.impuesto_meta], ["Comisiones de cobro", -x.cobro], [`Impultienda (${n(c.impultienda_pct, 1)} %)`, -x.impultienda], ["Gastos fijos", -x.fijos], ["Te queda", x.queda, x.queda < 0 ? "mal" : "fin"]].filter(Boolean);
    let ac = 0; const max = Math.max(x.ingresos, 1);
    return el("ul", { class: "cascada" }, f.map(([t, v, k]) => {
      const a = k ? 0 : ac + v, b = k ? Math.abs(v) : ac; if (k === "ing") ac = v; else if (!k) ac += v;
      return el("li", { class: k ? "tot" : "" }, el("span", {}, t), el("span", { class: "cas-b" }, el("i", { class: k || "resta", style: `left:${Math.max(0, Math.min(100, a / max * 100))}%;width:${Math.max(.6, Math.min(100, (b - Math.max(0, a)) / max * 100))}%` })), el("b", {}, usd(v, 2)));
    }));
  }
  function porDia(vals, dias) {
    const chico = innerWidth < 700, W = chico ? 400 : 900, H = 200, izq = 44, max = Math.max(...vals, 1), min = Math.min(...vals, 0), y = (v) => 10 + (H - 34) * (max - v) / (max - min), w = (W - izq) / vals.length, b = Math.min(20, w * .7), cada = Math.ceil(vals.length / (W / 60));
    const svg = el("svg:svg", { viewBox: `0 0 ${W} ${H}`, role: "img", "aria-label": "Ganancia real por día" });
    [max, 0, min].filter((v, i, a) => a.indexOf(v) === i && (v === 0 || Math.abs(y(v) - y(0)) > 16)).forEach((v) => svg.append(el("svg:line", { class: "regla", x1: izq, x2: W, y1: y(v), y2: y(v) }), el("svg:text", { x: izq - 8, y: y(v) + 4, "text-anchor": "end" }, n(v))));
    vals.forEach((v, i) => {
      const x = izq + w * (i + .5), h = Math.max(1, Math.abs(y(v) - y(0))), hoy = i === vals.length - 1;
      svg.append(el("svg:rect", { x: x - b / 2, y: Math.min(y(v), y(0)), width: b, height: h, rx: Math.min(3, h / 2), fill: `var(${v < 0 ? "--m-mal" : "--s-ing"})`, "fill-opacity": hoy ? .5 : 1 }));
      if ((vals.length - 1 - i) % cada === 0) svg.append(el("svg:text", { x, y: H - 4, "text-anchor": "middle" }, hoy ? "hoy" : dia(dias[i]).split(" ")[1]));
      svg.append(el("svg:rect", { class: "zona", x: izq + w * i, y: 0, width: w, height: H, tabindex: 0, "aria-label": dia(dias[i]) + ": " + usd(v, 2), ...P.conGlobo(() => [el("b", {}, dia(dias[i]) + (hoy ? " (hasta ahora)" : "")), (v < 0 ? "Perdiste " : "Te quedaron ") + usd(Math.abs(v), 2)]) }));
    });
    return el("div", { class: "graf" }, svg);
  }
  P.secciones.ganancia = () => {
    const g = P.d.ganancia; if (!g) return falta();
    const x = g.periodos[P.periodo], c = g.costos, k = P.periodo === "7" ? 15 : 31, fijos = c.fijos.map((f) => ({ ...f })), dias = P.d.por_dia.slice(-k).map((d) => d.dia), num = (v, et, max = 100) => el("input", { type: "number", min: 0, max, step: .01, value: v, "aria-label": et });
    const med = Object.entries(c.medios).filter(([id]) => P.d.metodo_dia[id] || g.costos.medios[id].nota !== "Sin cargar.").map(([id, m]) => ({ id, m, p: num(m.pct, "Porcentaje de " + m.nombre), f: num(m.fijo, "Fijo de " + m.nombre) })), im = num(c.impuesto_meta, "Impuestos sobre los anuncios"), lista = el("div", { class: "pila-c" });
    const pf = () => lista.replaceChildren(...fijos.map((f, i) => el("div", { class: "nota-f" }, el("input", { type: "text", value: f.nombre, placeholder: "Ejemplo: diseño", maxlength: 60, "aria-label": "Nombre del gasto", oninput: (e) => { f.nombre = e.target.value; } }), el("input", { type: "number", min: 0, step: .01, value: f.monto, placeholder: "US$ por mes", "aria-label": "US$ por mes", oninput: (e) => { f.monto = +e.target.value; } }), el("button", { class: "b sec", type: "button", onclick: () => { fijos.splice(i, 1); pf(); } }, "Quitar"))));
    pf();
    return [
      el("section", { class: "kpis seis" }, kpi("Te queda de verdad", usd(x.queda), x.anterior != null ? [delta(x.queda, x.anterior), " contra los 7 anteriores"] : "en 30 días", x.queda < 0 ? "mal" : ""), kpi("Por día", usd(x.queda / +P.periodo, 2), "promedio"), kpi("De cada US$ 100 facturados", usd(x.margen, 1), "quedan limpios"), kpi("Por venta", usd(x.ventas ? x.queda / x.ventas : null, 2), "después de todo"), kpi("Se va en comisiones", usd(x.cobro + x.impultienda), pct(x.comision_pct) + " de lo facturado"), kpi("ROAS para no perder", n(g.roas_minimo, 2), "sin contar gastos fijos")),
      el("div", { class: "grid2" }, panel("A dónde va la plata", "Últimos " + P.periodo + " días.", cascada(x, c)), panel("Comisión por forma de cobro", null, tabla(["Forma de cobro", "Cobros:n", "Total:n", "Comisión:n", "%:n"], x.medios.map((m) => [m.nombre, n(m.cobros), usd(m.total, 2), usd(m.comision, 2), pct(m.comision / m.total * 100)])), el("p", { class: "muted" }, "En ventas chicas el cargo fijo pesa más: US$ 0,30 es el 3 % de una venta de US$ 9,90."))),
      panel("Ganancia real por día", null, porDia(g.por_dia.slice(-k), dias), el("details", {}, el("summary", {}, "Ver en tabla"), tabla(["Día", "Te quedó:n"], g.por_dia.slice(-k).map((v, i) => [dia(dias[i]), usd(v, 2)]).reverse()))),
      el("form", { class: "panel", onsubmit: async (e) => { e.preventDefault(); const b = e.submitter; b.disabled = true; try { await guardar("costos", { medios: Object.fromEntries(med.map((q) => [q.id, { pct: +q.p.value || 0, fijo: +q.f.value || 0, ...(+q.p.value !== q.m.pct || +q.f.value !== q.m.fijo ? { nota: "Cargado por vos." } : { nota: q.m.nota }) }])), impuesto_meta: +im.value || 0, fijos: fijos.filter((f) => f.nombre && f.monto) }); await P.recargar(); } catch (x) { b.disabled = false; alert("No se pudo: " + x.message); } } },
        el("h2", {}, "Tus costos"), el("p", { class: "muted" }, "Corregilos con lo que ves en cada cuenta y todo el panel se recalcula."),
        tabla(["Forma de cobro", "% de la venta", "US$ fijos por venta", "De dónde sale"], med.map((q) => [q.m.nombre, q.p, q.f, q.m.nota])),
        el("div", { class: "pares" }, el("div", {}, el("span", {}, "Comisión de Impultienda"), el("b", {}, pct(c.impultienda_pct, 0) + " por venta")), el("div", {}, el("span", {}, "Plan de Impultienda"), el("b", {}, usd(c.plan_mes, 2) + " por mes")), el("div", {}, el("label", {}, "Impuestos sobre los anuncios (% del gasto)"), im)),
        el("h3", {}, "Otros gastos por mes"), fijos.length ? null : el("p", { class: "muted" }, "Todavía no cargaste ninguno. Sumá las herramientas o los servicios que pagues todos los meses."), lista,
        el("div", { class: "acc" }, el("button", { class: "b sec", type: "button", onclick: () => { fijos.push({ nombre: "", monto: "" }); pf(); lista.lastChild.querySelector("input").focus(); } }, "Agregar gasto"), el("button", { class: "b", type: "submit" }, "Guardar costos")))];
  };

  // ================================================================ AVISOS
  let A = null;
  async function accion(a, datos, b) { if (b) b.disabled = true; try { A = await window.panel.pedir("/api/avisos/" + a, { method: "POST", body: JSON.stringify(datos || {}) }); } catch (e) { alert(e.message); } P.pintar(); }
  P.secciones.avisos = () => {
    if (!A) { window.panel.pedir("/api/avisos").then((r) => { A = r; P.pintar(); }).catch(() => { A = { viejo: true }; P.pintar(); }); return [pocos("Cargando…")]; }
    if (A.viejo) { A = null; return falta(); }
    const a = A.ajustes, si = (k, t, s) => el("label", { class: "interruptor" }, el("input", { type: "checkbox", role: "switch", checked: a[k], onchange: (e) => accion("ajustes", { [k]: e.target.checked }) }), el("span", {}, el("b", {}, t), el("small", {}, s))), tok = el("input", { type: "password", placeholder: "Clave del bot", autocomplete: "off", "aria-label": "Clave del bot" });
    return [
      el("div", { class: "grid2" },
        panel("Qué avisar", "Se revisa en cada actualización.", si("ventas", "Cada venta", "Con la tienda, el monto y cuánto va en el día."), si("sin_vender", "Un anuncio gasta y no vende", "Prendido, sin ventas en los últimos 7 días."), el("label", { class: "tilde" }, "Avisar desde US$", el("input", { type: "number", class: "corto", min: 5, max: 200, value: a.limite, onchange: (e) => accion("ajustes", { limite: Math.max(5, +e.target.value || 15) }) }), "gastados"), si("flojo", "Un día flojo", "Desde las 18, si va menos de la mitad de lo habitual a esa hora.")),
        panel("Dónde avisar", "Siempre quedan acá. Con un bot tuyo de Telegram llegan también al celular; esos avisos pasan por los servidores de Telegram.",
          A.telegram ? el("div", { class: "acc" }, chip("ok", "Conectado" + (A.telegram === true ? "" : " con " + A.telegram)), el("button", { class: "b", type: "button", onclick: (e) => accion("probar", {}, e.target) }, "Mandar una prueba"), el("button", { class: "b sec", type: "button", onclick: (e) => { if (confirm("¿Desconectar Telegram?")) accion("telegram-quitar", {}, e.target); } }, "Desconectar"))
            : el("div", { class: "pila-c" }, el("ol", { class: "pasos" }, el("li", {}, "En Telegram, buscá «@BotFather» y mandale «/newbot». Elegí un nombre y te da una clave."), el("li", {}, "Abrí tu bot nuevo y escribile «hola»."), el("li", {}, "Pegá la clave acá y tocá «Conectar».")), el("div", { class: "nota-f" }, tok, el("button", { class: "b", type: "button", onclick: (e) => accion("telegram", { token: tok.value }, e.target) }, "Conectar"))),
          A.llego != null ? el("p", {}, A.llego ? "La prueba llegó a Telegram." : "La prueba no llegó.") : null)),
      panel("Últimos avisos", null, A.ultimos.length ? el("ul", { class: "lista" }, A.ultimos.slice(0, 25).map((x) => el("li", {}, chip(x.nivel === "ok" ? "ok" : "warn", dia(x.cuando) + " " + x.cuando.slice(11)), " ", el("b", {}, x.titulo), " · ", x.texto))) : pocos("Todavía no hubo avisos."))];
  };
  document.addEventListener("pestana", (e) => { if (e.detail === "avisos") A = null; }, true);
})();
