// Países (en el globo de globo.js) y provincias. Los contornos (web/mapa/) salen de Natural Earth, dominio público.
(function () {
  const { el, n, usd, pct, panel, tabla, barras, linea, embudo } = P;
  const CAMPOS = ["gasto", "impresiones", "clics", "landing", "checkout", "compras", "valor"];
  const M = {
    gasto: ["Gasto", (x) => x.gasto, (v) => usd(v)], compras: ["Compras", (x) => x.compras, (v) => n(v)], valor: ["Facturado", (x) => x.valor, (v) => usd(v)],
    roas: ["ROAS", (x) => (x.gasto >= 1 ? x.valor / x.gasto : null), (v) => n(v, 2)], cpa: ["Costo por compra", (x) => (x.compras ? x.gasto / x.compras : null), (v) => usd(v, 2)],
    checkout: ["Pagos iniciados", (x) => x.checkout, (v) => n(v)], clics: ["Clics", (x) => x.clics, (v) => n(v)], ctr: ["CTR", (x) => (x.impresiones >= 200 ? x.clics / x.impresiones * 100 : null), (v) => pct(v, 2)], cpc: ["Costo por clic", (x) => (x.clics ? x.gasto / x.clics : null), (v) => usd(v, 2)],
  };
  const DE_PROVINCIA = ["gasto", "clics", "ctr", "cpc"];
  let mundo = null, metrica = "gasto", pais = null, prov = {}, orden = ["gasto", -1];

  P.sumaPaises = (dias) => Object.entries(P.d.paises).map(([c, f]) => { const o = { c }; CAMPOS.forEach((k, i) => { o[k] = f.slice(30 - dias, 30).reduce((t, x) => t + x[i], 0); }); return o; }).filter((x) => x.impresiones > 0).sort((a, b) => b.gasto - a.gasto);

  function tono(m, v, max) {
    if (v == null) return "var(--m-nada)";
    if (m === "roas") { const t = Math.min(1, Math.abs(Math.log2(Math.max(v, .25))) / 2); return `color-mix(in oklab, var(--m-medio), var(${v >= 1 ? "--m-alto" : "--m-mal"}) ${Math.round(15 + t * 85)}%)`; }
    if (v <= 0) return "var(--m-cero)";
    return `color-mix(in oklab, var(--m-bajo), var(--m-alto) ${Math.round(Math.sqrt(v / max) * 100)}%)`;
  }
  const claves = (x) => ["Gasto " + usd(x.gasto, 2) + " · " + n(x.clics) + " clics", x.checkout != null ? n(x.checkout) + " pagos iniciados · " + n(x.compras) + " compras" : null, x.compras != null ? "Facturado " + usd(x.valor, 2) + (x.gasto ? " · ROAS " + n(x.valor / x.gasto, 2) : "") : null];
  function escala(m, max) {
    const f = M[m][2];
    return el("div", { class: "escala" }, m === "roas" ? [el("span", {}, "Pierde"), el("i", { class: "div" }), el("span", {}, "Gana"), el("span", { class: "muted" }, "El gris es ROAS 1: recupera justo lo que gasta")] : [el("span", {}, "0"), el("i", {}), el("span", {}, f(max))]);
  }
  function selector(ops) {
    return el("div", { class: "metricas", role: "group", "aria-label": "Qué mostrar en el mapa" }, ops.map((k) => el("button", { type: "button", "aria-pressed": String(metrica === k), onclick: () => { metrica = k; P.pintar(); } }, M[k][0])));
  }

  function mapaMundo(ps) {
    const por = Object.fromEntries(ps.map((x) => [x.c, x])), f = M[metrica][1], max = Math.max(1e-9, ...ps.map((x) => f(x) || 0)), vivos = P.d.vivo.paises;
    return P.globoTerraqueo({ mundo, vivos, abrir, titulo: "Globo terráqueo: " + M[metrica][0] + " por país. La tabla de abajo tiene los mismos datos.",
      color: (c) => (por[c] ? tono(metrica, f(por[c]), max) : null),
      ayuda: (c, nombre) => { const x = por[c], q = vivos[c]; return [el("b", {}, x ? P.pais(c) + " · " + M[metrica][0] + " " + M[metrica][2](f(x)) : nombre), ...(x ? claves(x) : ["Sin anuncios en este período"]), q ? q + (q === 1 ? " persona estaba" : " personas estaban") + " mirando la tienda" : null]; } });
  }

  function mapaPais(c, rs) {
    const m = prov[c], met = DE_PROVINCIA.includes(metrica) ? metrica : "gasto", f = M[met][1];
    if (!m) return el("div", { class: "marco vacio" }, m === null ? "No hay mapa de provincias para este país. Los datos están en la lista." : "Cargando el mapa…");
    const max = Math.max(1e-9, ...rs.map((x) => f(x) || 0)), de = {}; [...rs].reverse().forEach((r) => r.en.forEach((i) => { de[i] = r; }));
    const svg = el("svg:svg", { class: "mapa prov", viewBox: `0 0 ${m.w} ${m.h}`, role: "group", "aria-label": "Provincias de " + P.pais(c) + ": " + M[met][0] });
    m.r.forEach((r, i) => { const x = de[i]; svg.append(el("svg:path", { d: r.d, class: x ? "con" : "", style: x ? "fill:" + tono(met, f(x), max) : null, ...P.conGlobo(() => (x ? [el("b", {}, (x.en.length > 1 ? x.region : r.n) + " · " + M[met][0] + " " + M[met][2](f(x))), "Gasto " + usd(x.gasto, 2), n(x.impresiones) + " impresiones · " + n(x.clics) + " clics"] : [el("b", {}, r.n), "Sin anuncios en este período"])) })); });
    return el("div", { class: "marco" }, svg);
  }

  function abrir(c) {
    pais = c; P.centrarGlobo(c);
    if (!DE_PROVINCIA.includes(metrica)) metrica = "gasto";
    if (prov[c] === undefined) fetch(`mapa/regiones/${c}.json`).then((r) => (r.ok ? r.json() : null)).catch(() => null).then((j) => { prov[c] = j; if (pais === c && P.actual() === "mapa") P.pintar(); });
    P.pintar(); window.scrollTo(0, 0);
  }
  P.verPais = abrir;

  function lado(c, x, rs) {
    const dias = P.d.paises[c].slice(30 - +P.periodo, 30), ads = P.per().anuncios.map((a) => ({ a, p: a.paises.find((q) => q[0] === c) })).filter((q) => q.p && q.p[1] > 0).sort((a, b) => b.p[1] - a.p[1]);
    const d = (t, v) => el("div", {}, el("span", {}, t), el("b", {}, v));
    return el("div", { class: "lado-mapa" },
      el("div", { class: "datitos" }, d("Gasto", usd(x.gasto, 2)), d("Facturado", usd(x.valor, 2)), d("ROAS", x.gasto ? n(x.valor / x.gasto, 2) : "—"), d("Compras", n(x.compras)), d("Costo por compra", x.compras ? usd(x.gasto / x.compras, 2) : "—"), d("CTR", pct(x.clics / x.impresiones * 100, 2))),
      el("h3", {}, "Gasto por día"), linea(dias.map((q) => q[0]), "--s-gas", 320, 54),
      el("h3", {}, "Camino hasta la compra"), embudo([{ t: "Clics", v: x.clics }, { t: "Página", v: x.landing }, { t: "Al pago", v: x.checkout }, { t: "Compras", v: x.compras }]),
      el("h3", {}, "Anuncios acá"), ads.length ? barras(ads.slice(0, 6).map(({ a, p }) => ({ t: a.nombre, v: p[1], txt: usd(p[1], 2), extra: P.cant(p[4], "compra", "compras") })), "--s-gas") : el("p", { class: "vacio" }, "Sin detalle por anuncio."));
  }

  let pedido = null;
  const traer = () => (pedido = pedido || fetch("mapa/globo.json").then((r) => r.json()).then((j) => { P.prepararGlobo(j); mundo = j; }).catch((e) => { pedido = null; throw e; }));
  setTimeout(() => (window.requestIdleCallback || setTimeout)(() => traer().catch(() => {})), 2200);  // así el Mapa abre al instante
  P.secciones.mapa = () => {
    if (!mundo) { traer().then(() => { if (P.actual() === "mapa") P.pintar(); }); return [panel("Mapa", "Cargando el mapa…")]; }
    const ps = P.sumaPaises(+P.periodo), x = pais && ps.find((q) => q.c === pais);
    if (x) {
      const rs = P.per().regiones.filter((r) => r.pais === pais).sort((a, b) => b.gasto - a.gasto), met = DE_PROVINCIA.includes(metrica) ? metrica : "gasto";
      return [el("div", { class: "panel" }, el("div", { class: "fila-cab" }, el("div", { class: "acc" }, el("button", { class: "b sec", type: "button", onclick: () => { pais = null; P.pintar(); } }, "← Mundo"), el("h2", {}, P.pais(pais))), selector(DE_PROVINCIA)),
        el("div", { class: "con-lado" }, el("div", {}, mapaPais(pais, rs), escala(met, Math.max(0, ...rs.map((r) => M[met][1](r) || 0)))), lado(pais, x, rs))),
        panel("Provincias o estados", "Meta informa gasto y clics por provincia, pero no las compras.", tabla(["Lugar", "Gasto:n", "Impresiones:n", "Clics:n", "CTR:n", "Costo por clic:n"], rs.slice(0, 40).map((r) => [r.region === "Unknown" ? "Sin dato" : r.region.replace(/ \((state|province|region)\)$/i, ""), usd(r.gasto, 2), n(r.impresiones), n(r.clics), pct(r.clics / r.impresiones * 100, 2), r.clics ? usd(r.gasto / r.clics, 2) : "—"])))];
    }
    pais = null;
    const max = Math.max(0, ...ps.map((q) => M[metrica][1](q) || 0)), COL = [["País", null], ["Gasto:n", "gasto"], ["Compras:n", "compras"], ["Facturado:n", "valor"], ["ROAS:n", "roas"], ["Costo por compra:n", "cpa"], ["Pagos iniciados:n", "checkout"], ["Clics:n", "clics"], ["CTR:n", "ctr"]];
    const val = (q) => { const v = M[orden[0]][1](q); return v == null ? (orden[1] < 0 ? -1 : 1e12) : v; };
    const lista = [...ps].sort((a, b) => (val(a) - val(b)) * orden[1]);
    return [el("div", { class: "panel" }, el("div", { class: "fila-cab" }, el("h2", {}, "Dónde están tus anuncios y tus compras"), selector(Object.keys(M))), mapaMundo(ps),
      el("div", { class: "pie-mapa" }, escala(metrica, max), el("span", { class: "leyenda" }, el("span", { style: "--c:var(--ok)" }, "Gente mirando la tienda en la última actualización"))),
      el("p", { class: "muted" }, "Arrastrá el globo para girarlo. Tocá un país para ver sus provincias, sus anuncios y dónde se pierde la gente. Las compras por país son las que mide Meta: Impultienda no informa el país de cada venta.")),
      panel("Países", ps.length + " países con anuncios en " + P.periodo + " días.", tabla(COL.map((c) => c[0]), lista.map((q) => el("tr", { class: "toca", onclick: () => abrir(q.c) }, el("td", {}, el("button", { class: "nombre", type: "button" }, P.pais(q.c))), COL.slice(1).map(([, k]) => el("td", { class: "n" }, (k === "gasto" || k === "valor" ? usd(M[k][1](q), 2) : M[k][2](M[k][1](q))))))),
        { ordenables: COL.map((c) => c[1]), orden: [COL.findIndex((c) => c[1] === orden[0]), orden[1]], ordenar: (i) => { const k = COL[i][1]; orden = [k, orden[0] === k ? -orden[1] : -1]; P.pintar(); } }))];
  };
  P.cargar(); setInterval(P.cargar, 10000);
})();
