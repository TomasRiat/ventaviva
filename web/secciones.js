// Resumen, Anuncios, Tiendas, Público y Consejos.
(function () {
  const { el, n, cant, usd, pct, dia, delta, panel, chip, tabla, barras, linea, columnas, embudo, SENAL } = P;
  const ir = (t) => document.getElementById("t-" + t).click();
  const pocos = (t) => el("p", { class: "vacio" }, t);

  // ================================================================ RESUMEN
  function objetivo() {
    const o = P.d.ajustes, h = P.d.hoy, prom = P.per().total.ingresos / +P.periodo;
    if (!o.objetivo_dia) return null;
    const p = prom / o.objetivo_dia, L = 2 * Math.PI * 52;
    return el("div", { class: "objetivo" },
      el("svg:svg", { viewBox: "0 0 120 120", role: "img", "aria-label": Math.round(p * 100) + " % del objetivo diario" }, el("svg:circle", { class: "aro", cx: 60, cy: 60, r: 52 }),
        el("svg:circle", { class: "aro lleno", cx: 60, cy: 60, r: 52, "stroke-dasharray": `${Math.min(1, p) * L} ${L}`, transform: "rotate(-90 60 60)" }), el("svg:text", { x: 60, y: 71, "text-anchor": "middle" }, Math.round(p * 100) + "%")),
      el("div", {}, el("span", { class: "muted" }, "Objetivo por día"), el("div", { class: "grande" }, usd(prom), el("small", {}, " de " + usd(o.objetivo_dia))),
        el("span", { class: "muted" }, "Hoy van " + usd(h.ingresos) + ". Presupuesto prendido: " + usd(P.d.presupuesto_dia) + " por día" + (o.tope_dia ? ", tope " + usd(o.tope_dia) : "") + ".")));
  }
  function kpi(t, v, a, b, serie, color, alReves, nota) {
    return el("div", { class: "kpi" }, el("span", { class: "l" }, t), el("span", { class: "v" }, v), el("span", { class: "s" }, delta(a, b, alReves), nota && (b ? " · " : "") + nota), serie && linea(serie, color, 200, 34));
  }
  function kpis() {
    const { total: t, anterior: a } = P.per(), s = P.d.por_dia.slice(-1 - +P.periodo, -1), v = (k) => s.map((x) => x[k] || 0), g = P.d.ganancia && P.d.ganancia.periodos[P.periodo];
    return el("section", { class: "kpis seis" },
      kpi("Facturado", usd(t.ingresos), t.ingresos, a.ingresos, v("ingresos"), "--s-ing"),
      kpi("Gasto en anuncios", usd(t.gasto), null, null, v("gasto"), "--s-gas", false, "antes " + usd(a.gasto)),
      g ? kpi("Te queda de verdad", usd(g.queda), g.queda, g.anterior, P.d.ganancia.por_dia.slice(-1 - +P.periodo, -1).map((x) => Math.max(0, x)), "--s-ing", false, "ya con todo descontado")
        : kpi("Queda después de anuncios", usd(t.ganancia), t.ganancia, a.ganancia, s.map((x) => Math.max(0, x.ingresos - x.gasto)), "--s-ing"),
      kpi("ROAS real", n(t.roas, 2), t.roas, a.roas, s.map((x) => (x.gasto ? x.ingresos / x.gasto : 0)), "--s-ing"),
      kpi("Ventas", n(t.ventas), t.ventas, a.ventas, v("ventas"), "--s-ing", false, "ticket " + usd(t.ticket, 2)),
      kpi("De cada 100 visitas compran", n(t.conversion, 1), t.conversion, a.conversion, s.map((x) => (x.visitas ? x.ventas / x.visitas : 0)), "--s-ing"));
  }
  function hoy() {
    const h = P.d.hoy, a = P.d.ayer, v = P.d.vivo;
    const c = (t, x, s) => el("div", {}, el("span", {}, t), el("b", {}, x), el("small", {}, s));
    return el("div", { class: "panel tira" }, el("h2", {}, "Hoy"),
      c("Facturado", usd(h.ingresos), "ayer cerró en " + usd(a.ingresos)), c("Ventas", n(h.ventas), "ayer " + n(a.ventas)), c("Gasto", usd(h.gasto), "ayer " + usd(a.gasto)),
      c("ROAS", n(h.roas, 2), "ayer " + n(a.roas, 2)), c("Visitas", n(h.visitas), "ayer " + n(a.visitas)),
      el("div", {}, el("span", {}, "Mirando la tienda"), el("b", {}, el("i", { class: "punto" }), n(v.total)), el("small", {}, v.generado ? "a las " + new Date(v.generado).toLocaleTimeString("es-AR", { hour: "2-digit", minute: "2-digit", hour12: false }) : "")));
  }
  function diario() {
    const f = P.d.por_dia.slice(P.periodo === "7" ? -15 : -31), o = P.d.ajustes.objetivo_dia;
    const det = (x, h) => [dia(x.dia) + (h ? " (hasta ahora)" : ""), "Facturado " + usd(x.ingresos, 2) + " · " + n(x.ventas) + " ventas", "Gasto " + usd(x.gasto, 2) + (x.gasto ? " · ROAS " + n(x.ingresos / x.gasto, 2) : ""), n(x.visitas) + " visitas", ...P.textoMarca(marcas[x.dia] || []).filter(Boolean)], marcas = P.marcas(P.d.cambios);
    return panel("Facturado y gasto por día", null,
      columnas(f, [{ k: "ingresos", nombre: "Facturado (US$)", color: "--s-ing" }, { k: "gasto", nombre: "Gasto en anuncios (US$)", color: "--s-gas" }], { meta: o, marcas, parcial: true, etiqueta: "Facturado y gasto por día. Los mismos datos están en la tabla.", eje: (x, h) => (h ? "hoy" : dia(x.dia).split(" ")[1]), detalle: det }),
      el("div", { class: "fila-cab" }, el("p", { class: "muted" }, "El rombo marca los días en que cambiaste algo."), verMas("Ver los cambios", "cambios")),
      el("details", {}, el("summary", {}, "Ver en tabla"), tabla(["Día", "Ventas:n", "Facturado:n", "Gasto:n", "ROAS:n", "Visitas:n"], [...f].reverse().map((x) => [dia(x.dia), n(x.ventas), usd(x.ingresos, 2), usd(x.gasto, 2), x.gasto ? n(x.ingresos / x.gasto, 2) : "—", n(x.visitas)]))));
  }
  const verMas = (t, a) => el("button", { class: "b sec", type: "button", onclick: () => ir(a) }, t);
  function avisos() {
    const a = [...P.d.avisos, ...((P.c && P.c.alertas) || [])], v = (P.c && P.c.vence) || [];
    return el("div", { class: "grid2" },
      panel("Necesita atención", null, a.length ? el("ul", { class: "lista" }, a.map((x) => el("li", {}, chip(x.nivel === "grave" ? "bad" : "warn", x.nivel === "grave" ? "Grave" : "Atención"), " " + x.texto))) : pocos("Nada urgente por ahora.")),
      panel("Para evaluar pronto", null, v.length ? el("ul", { class: "lista" }, v.map((x) => el("li", {}, el("b", {}, dia(x.fecha) + ": "), x.texto))) : pocos("No hay evaluaciones con fecha en los próximos días.")));
  }
  const METODO = { mercadopago: "Mercado Pago", impulpay: "Impul Pay", card: "Tarjeta", paypal: "PayPal", stripe: "Stripe", transfer: "Transferencia" };
  P.secciones.negocio = () => {
    const d = P.d, p = P.per(), ps = P.sumaPaises(+P.periodo).slice(0, 7);
    return [
      el("div", { class: "panel portada" }, el("div", { class: "texto" }, el("h2", {}, "Cómo venimos"), el("p", { class: "neg-resumen" }, (P.c && P.c.resumen) || "Los comentarios del analista llegan con la próxima actualización, si los consejos están prendidos en Ajustes."),
        d.fallas.length ? el("details", { class: "aviso" }, el("summary", {}, "Esta vez faltaron algunos datos (" + d.fallas.length + ")"), el("ul", {}, d.fallas.map((x) => el("li", {}, x)))) : null), objetivo()),
      hoy(), kpis(), avisos(), diario(),
      el("div", { class: "grid3" },
        panel("Tiendas", "Facturado en " + P.periodo + " días", barras(d.tiendas.filter((t) => t.p[P.periodo].ingresos > 0).map((t) => { const x = t.p[P.periodo]; return { t: t.corto, v: x.ingresos, txt: usd(x.ingresos), extra: cant(x.ventas, "venta", "ventas") }; })), verMas("Ver tiendas", "tiendas")),
        panel("Países", "Gasto en anuncios y compras según Meta", barras(ps.map((x) => ({ t: P.pais(x.c), v: x.gasto, txt: usd(x.gasto), extra: cant(x.compras, "compra", "compras") })), "--s-gas"), verMas("Ver el mapa", "mapa")),
        panel("Anuncios que más facturan", "Cobros reales en " + P.periodo + " días", barras([...p.anuncios].sort((a, b) => b.ingresos - a.ingresos).slice(0, 7).map((a) => ({ t: a.nombre, v: a.ingresos, txt: usd(a.ingresos), extra: "ROAS " + n(a.roas, 2) }))), verMas("Ver anuncios", "anuncios"))),
      panel("Últimas ventas", null, tabla(["Cuándo", "Tienda", "Total:n", "Pago", "Tipo", "Campaña"], d.ultimas.slice(0, 12).map((o) => [dia(o.cuando) + " " + o.cuando.slice(11), o.tienda, (o.moneda === "USD" ? "US$ " : o.moneda + " ") + n(o.total, 2), METODO[o.metodo] || o.metodo, o.post ? "Post-compra" : "Venta", o.campana || "—"])),
        el("p", { class: "muted" }, "La campaña de cada venta solo se conoce para las de hoy.")),
    ];
  };

  // ================================================================ ANUNCIOS
  const F = { q: "", senal: "", activos: false, orden: ["gasto", -1], todos: false, abierto: null };
  function dispersion(as) {
    const W = innerWidth < 700 ? 420 : 900, H = 330, L = 52, B = 34, f = as.filter((a) => a.gasto >= 1), mx = Math.max(10, ...f.map((a) => a.gasto)) * 1.08, my = Math.max(10, ...f.map((a) => a.ingresos)) * 1.08;
    const x = (v) => L + Math.sqrt(v / mx) * (W - L - 10), y = (v) => 10 + (H - B - 10) * (1 - Math.sqrt(v / my)), COL = { ganador: "--ok", flojo: "--bad", mirar: "--warn", "pocos-datos": "--muted" };
    const svg = el("svg:svg", { viewBox: `0 0 ${W} ${H}`, role: "img", "aria-label": "Cada punto es un anuncio: gasto contra facturado. Los mismos datos están en la tabla de abajo." });
    const marcas = (m) => [0, 5, 10, 25, 50, 100, 250, 500, 1000, 2500].filter((v) => v <= m);
    marcas(my).forEach((v) => svg.append(el("svg:line", { class: "regla", x1: L, x2: W, y1: y(v), y2: y(v) }), el("svg:text", { x: L - 8, y: y(v) + 4, "text-anchor": "end" }, n(v))));
    marcas(mx).forEach((v) => svg.append(el("svg:text", { x: x(v), y: H - 14, "text-anchor": "middle" }, n(v))));
    [[1, "ROAS 1"], [2, "ROAS 2"]].forEach(([r, t]) => { const g = Math.min(mx, my / r); svg.append(el("svg:line", { class: "meta", x1: x(0), y1: y(0), x2: x(g), y2: y(g * r) }), el("svg:text", { x: x(g) - 4, y: y(g * r) + (r === 2 ? -10 : 26), "text-anchor": "end" }, t)); });
    [...f].sort((a, b) => b.gasto - a.gasto).forEach((a) => svg.append(el("svg:circle", { class: "burbuja", cx: x(a.gasto), cy: y(a.ingresos), r: 5 + Math.min(9, a.ventas * .5), fill: `var(${COL[a.senal]})`, tabindex: 0, role: "button", "aria-label": a.nombre,
      onclick: () => { F.abierto = a.id; F.q = a.nombre; F.senal = ""; F.activos = false; P.pintar(); document.getElementById("lista-anuncios").scrollIntoView({ block: "start" }); },
      ...P.conGlobo(() => [el("b", {}, a.nombre), SENAL[a.senal][1] + " · ROAS " + n(a.roas, 2), "Gastó " + usd(a.gasto, 2) + " y cobró " + usd(a.ingresos, 2), n(a.ventas) + " ventas · frecuencia " + n(a.frecuencia, 1)]) })));
    return el("div", {}, el("div", { class: "leyenda" }, Object.keys(COL).map((k) => el("span", { style: `--c:var(${COL[k]})` }, SENAL[k][1]))), el("div", { class: "graf" }, svg), el("p", { class: "muted" }, "Abajo, el gasto; a la izquierda, lo facturado (US$). Arriba de la línea ROAS 1 recupera lo que gasta. Punto más grande, más ventas."));
  }
  function detalleAnuncio(a) {
    const g = (t, v) => el("div", {}, el("span", {}, t), el("b", {}, v)), d14 = P.d.fechas.D14;
    const dias = a.dias.map((x, i) => { const f = P.fecha(d14); f.setDate(f.getDate() + i); return { d: DIA(f), gasto: x[0], ctr: x[1] ? x[2] / x[1] * 100 : 0, clics: x[2] }; });
    return el("div", { class: "detalle" },
      el("div", { class: "datitos" }, g("Impresiones", n(a.impresiones)), g("CTR", pct(a.ctr, 2)), g("Costo por clic", usd(a.cpc, 2)), g("CPM", usd(a.cpm, 2)), g("Frecuencia", n(a.frecuencia, 2)), g("Llegaron a la página", n(a.landing)), g("Pagos iniciados", n(a.checkout)),
        g("Compras según Meta", n(a.compras)), g("Post-compra", n(a.post_compra)), a.video && g("Vieron la mitad", pct(a.ven_mitad)), a.video && g("Tiempo promedio", n(a.segundos) + " s"), g("Me gusta, comentarios y demás", n(a.interacciones)), g("Creado", a.creado ? dia(a.creado) : "—")),
      el("div", { class: "grid2" }, el("div", {}, el("h3", {}, "Gasto por día, últimos 14"), columnas(dias, [{ k: "gasto", nombre: "Gasto", color: "--s-gas" }], { ancho: 560, alto: 190, eje: (x) => x.d, detalle: (x) => [x.d, "Gasto " + usd(x.gasto, 2), n(x.clics) + " clics · CTR " + pct(x.ctr, 2)] })),
        el("div", {}, el("h3", {}, "Dónde se mostró"), a.paises.length ? barras(a.paises.slice(0, 6).map((p) => ({ t: P.pais(p[0]), v: p[1], txt: usd(p[1], 2), extra: cant(p[4], "compra", "compras") })), "--s-gas") : pocos("Sin datos por país."))),
      P.d.ajustes.cuenta_meta && el("a", { class: "enlace", target: "_blank", rel: "noopener", href: "https://adsmanager.facebook.com/adsmanager/manage/ads?act=" + P.d.ajustes.cuenta_meta + "&selected_ad_ids=" + a.id }, "Abrir en el Administrador de anuncios"));
  }
  const DIA = (f) => f.getDate() + "/" + (f.getMonth() + 1);
  function listaAnuncios(as) {
    const COLS = [["Anuncio", "nombre"], ["Señal", null], ["Gasto:n", "gasto"], ["Ventas:n", "ventas"], ["Facturado:n", "ingresos"], ["ROAS:n", "roas"], ["Queda:n", "ganancia"], ["Costo por venta:n", "cpa"], ["CTR:n", "ctr"], ["Frec.:n", "frecuencia"], ["14 días", null]];
    const caja = el("div", { id: "lista-resultado" });
    function armar() {
      let l = as.filter((a) => (!F.senal || a.senal === F.senal) && (!F.activos || a.activo) && (!F.q || (a.nombre + " " + a.campana + " " + a.conjunto).toLowerCase().includes(F.q.toLowerCase())));
      const [k, s] = F.orden; l.sort((a, b) => (a[k] == null ? 1 : b[k] == null ? -1 : (a[k] > b[k] ? 1 : a[k] < b[k] ? -1 : 0) * s));
      const tot = l.length, suma = (c) => l.reduce((t, a) => t + a[c], 0), sg = suma("gasto"), si = suma("ingresos"), sv = suma("ventas"); if (!F.todos) l = l.slice(0, 15);
      const filas = l.flatMap((a) => {
        const ab = F.abierto === a.id, abrir = () => { F.abierto = ab ? null : a.id; armar(); };
        return [el("tr", { class: "toca" + (ab ? " abierta" : ""), onclick: abrir },
          el("td", {}, el("div", { class: "con-foto" }, P.foto(a), el("div", {}, el("button", { class: "nombre", type: "button", "aria-expanded": String(ab) }, a.nombre), el("small", {}, [a.campana, a.activo ? null : "apagado"].filter(Boolean).join(" · "))))),
          el("td", {}, chip(...SENAL[a.senal]), a.cansado && a.activo ? el("div", {}, chip("warn", a.frecuencia >= 3 ? "Muy repetido" : "CTR en baja")) : null),
          [usd(a.gasto, 2), n(a.ventas), usd(a.ingresos, 2), n(a.roas, 2), usd(a.ganancia), usd(a.cpa, 2), pct(a.ctr, 1), n(a.frecuencia, 1)].map((c) => el("td", { class: "n" }, c)), el("td", { class: "celda-mini" }, linea(a.dias.map((x) => x[0]), "--s-gas", 90, 28))),
        ab && el("tr", { class: "abierta" }, el("td", { colspan: 11 }, detalleAnuncio(a)))].filter(Boolean);
      });
      caja.replaceChildren(el("p", { class: "muted" }, `${tot} anuncios · gastaron ${usd(sg)} · ${n(sv)} ventas · cobraron ${usd(si)} · ROAS ${sg ? n(si / sg, 2) : "—"}`),
        tabla(COLS.map((c) => c[0]), filas, { ordenables: COLS.map((c) => c[1]), orden: [COLS.findIndex((c) => c[1] === F.orden[0]), F.orden[1]], ordenar: (i) => { const c = COLS[i][1]; F.orden = [c, F.orden[0] === c ? -F.orden[1] : c === "nombre" ? 1 : -1]; armar(); } }),
        tot > 15 ? el("button", { class: "b sec", type: "button", onclick: () => { F.todos = !F.todos; armar(); } }, F.todos ? "Ver solo 15" : "Ver los " + tot) : "");
    }
    armar();
    return el("div", { class: "panel", id: "lista-anuncios" }, el("h2", {}, "Todos los anuncios"),
      el("div", { class: "filtros" }, el("input", { type: "search", placeholder: "Buscar por anuncio o campaña", "aria-label": "Buscar anuncio", value: F.q, oninput: (e) => { F.q = e.target.value; armar(); } }),
        el("select", { "aria-label": "Señal", onchange: (e) => { F.senal = e.target.value; armar(); } }, el("option", { value: "" }, "Todas las señales"), Object.entries(SENAL).map(([k, v]) => el("option", { value: k, selected: F.senal === k }, v[1]))),
        el("label", { class: "tilde" }, el("input", { type: "checkbox", checked: F.activos, onchange: (e) => { F.activos = e.target.checked; armar(); } }), "Solo prendidos")),
      caja, el("p", { class: "muted" }, "Ventas y ROAS son cobros reales de Impultienda, no los que dice Meta. Ganador: 5 ventas o más y ROAS de 2 o más. Flojo: gastó US$ 15 o más con ROAS menor a 1,3. Tocá un anuncio para ver el detalle."));
  }
  P.secciones.anuncios = () => {
    const p = P.per(), d = P.d, s = p.sin_anuncio, cuenta = (k) => p.anuncios.filter((a) => a.senal === k), g = (l) => l.reduce((t, a) => t + a.gasto, 0);
    return [
      el("section", { class: "kpis seis" }, ["ganador", "mirar", "flojo", "pocos-datos"].map((k) => { const l = cuenta(k); return el("button", { class: "kpi tocable", type: "button", onclick: () => { F.senal = k; F.q = ""; P.pintar(); document.getElementById("lista-anuncios").scrollIntoView(); } }, el("span", { class: "l" }, chip(...SENAL[k])), el("span", { class: "v" }, n(l.length)), el("span", { class: "s" }, usd(g(l)) + " gastados")); }),
        el("div", { class: "kpi" }, el("span", { class: "l" }, "Presupuesto prendido"), el("span", { class: "v" }, usd(d.presupuesto_dia)), el("span", { class: "s" }, "por día")),
        el("div", { class: "kpi" }, el("span", { class: "l" }, "Ventas sin anuncio"), el("span", { class: "v" }, n(s.ventas)), el("span", { class: "s" }, usd(s.ingresos) + " · directas o sin identificar"))),
      panel("Qué rinde y qué no", null, dispersion(p.anuncios)),
      P.galeria(p.anuncios),
      listaAnuncios(p.anuncios),
      panel("Campañas prendidas", "Presupuesto diario y gasto de los últimos 7 días.", tabla(["Campaña", "Presupuesto por día:n", "Gasto 7 días:n", "Conjuntos", "Último cambio"], d.campanas.map((c) => [el("div", {}, c.nombre, c.futura ? el("small", {}, "Arranca el " + dia(c.inicio)) : c.fin ? el("small", {}, "Termina el " + dia(c.fin)) : null), c.vacia ? "Todo apagado" : usd(c.presupuesto, 2), usd(c.gasto7, 2),
        el("div", {}, c.conjuntos.map((j) => el("small", {}, j.nombre + (j.presupuesto ? " · " + usd(j.presupuesto, 2) : "")))), c.conjuntos.length ? dia(c.conjuntos.map((j) => j.tocado).sort().at(-1)) : "—"]))),
    ];
  };

  // ================================================================ TIENDAS
  function tienda(t) {
    const x = t.p[P.periodo], k = +P.periodo, po = x.post.totales || {}, ca = x.carritos, dias = t.dias.slice(-1 - k, -1);
    const conv = [["Llevan la casilla", pct(x.casilla)], ["Aceptan la oferta post-compra", po.vistas ? pct(po.pagadas / po.vistas * 100) : "—"], ["Ticket con post-compra", usd(x.ticket, 2)]];
    return el("article", { class: "panel tienda" },
      el("div", { class: "fila-cab" }, el("div", {}, el("h2", {}, t.corto), el("a", { class: "muted", href: /^https:\/\//.test(t.url) ? t.url : null, target: "_blank", rel: "noopener" }, t.url.replace("https://", ""))),
        el("div", { class: "acc" }, t.ahora ? chip("ok", t.ahora + " mirando") : null, t.cobra === false ? chip("bad", "No puede cobrar") : null, t.pasarelas.map((p) => chip(p.ok ? "" : "warn", p.nombre)))),
      el("div", { class: "cabeza" }, el("div", {}, el("div", { class: "grande" }, usd(x.ingresos)), el("span", { class: "muted" }, delta(x.ingresos, x.ingresos_ant), " · " + n(x.ventas) + " ventas · hoy " + n(t.dias.at(-1)[0]))), linea(dias.map((y) => y[1]), "--s-ing", 320, 60)),
      embudo([{ t: "Visitas", v: x.visitas }, { t: "Al pago", v: x.checkout }, { t: "Compras", v: x.ventas }]),
      el("dl", { class: "pares" }, conv.map(([a, b]) => el("div", {}, el("dt", {}, a), el("dd", {}, b)))),
      el("details", {}, el("summary", {}, "Productos, pagos y oferta post-compra"),
        x.productos.length ? tabla(["Producto", "Unidades:n", "Facturado:n"], x.productos.map((p) => [p.nombre, n(p.unidades), usd(p.ingresos)])) : null,
        x.metodos.length ? tabla(["Forma de pago", "Cobros:n", "Total:n"], x.metodos.map((m) => [METODO[m.metodo] || m.metodo, n(m.cobros), usd(m.ingresos)])) : null,
        x.post.ofertas.length ? tabla(["Oferta post-compra", "La vieron:n", "Pagaron:n", "Facturado:n"], x.post.ofertas.map((o) => [o.nombre, n(o.vistas), n(o.pagadas), usd(o.facturado)])) : null,
        t.tests.length ? tabla(["Test A/B", "Estado"], t.tests.map((q) => [q.nombre, q.estado])) : null),
      el("details", {}, el("summary", {}, "Dónde se pierden: " + n(ca.sin_comprar) + " llegaron al pago y no compraron"),
        el("p", { class: "muted" }, ca.total ? `${ca.total} dejaron el mail (${usd(ca.monto)} sin cobrar)` + (ca.estados.rechazado ? `; a ${ca.estados.rechazado} les rechazaron el pago.` : ".") : "Nadie dejó el mail sin comprar."),
        ca.origenes.length ? tabla(["Campaña", "Llegaron al pago:n", "Compraron:n", "Se fueron:n"], ca.origenes.map((o) => [o.utm_campaign || "Directo", n(o.sesiones_checkout), n(o.ventas), n(o.sin_comprar)])) : null));
  }
  P.secciones.tiendas = () => {
    const vivas = P.d.tiendas.filter((t) => t.p[P.periodo].ventas >= 3 || t.p[P.periodo].visitas >= 100), resto = P.d.tiendas.filter((t) => !vivas.includes(t)), prod = {};
    for (const t of P.d.tiendas) for (const x of t.p[P.periodo].productos) { const k = x.nombre + "|" + t.corto; prod[k] = { nombre: x.nombre, tienda: t.corto, u: x.unidades, i: x.ingresos }; }
    return [el("div", { class: "grid-tiendas" }, vivas.map(tienda)),
      panel("Productos que más facturan", "Todas las tiendas, " + P.periodo + " días.", barras(Object.values(prod).sort((a, b) => b.i - a.i).slice(0, 12).map((p) => ({ t: p.nombre, sub: p.tienda, v: p.i, txt: usd(p.i), extra: n(p.u) + " u." })))),
      resto.length ? panel("Casi sin movimiento", null, tabla(["Tienda", "Visitas:n", "Al pago:n", "Ventas:n", "Facturado:n"], resto.map((t) => { const x = t.p[P.periodo]; return [t.corto, n(x.visitas), n(x.checkout), n(x.ventas), usd(x.ingresos)]; }))) : null];
  };

  // ================================================================ PÚBLICO Y HORARIOS
  const LUGAR = { feed: "Feed", facebook_reels: "Reels", instagram_reels: "Reels", facebook_stories: "Historias", instagram_stories: "Historias", instream_video: "Video dentro de otro video", marketplace: "Marketplace", video_feeds: "Videos", search: "Buscador", an_classic: "Apps asociadas", rewarded_video: "Video con premio", instagram_explore: "Explorar", instagram_explore_grid_home: "Inicio de Explorar", instagram_profile_feed: "Feed del perfil", instagram_search: "Buscador", messenger_stories: "Historias", facebook_reels_overlay: "Sobre Reels", threads_feed: "Feed", facebook_profile_feed: "Feed del perfil", facebook_notification: "Notificaciones", right_hand_column: "Columna derecha", biz_disco_feed: "Descubrir negocios", status: "Estados" };
  const RED = { facebook: "Facebook", instagram: "Instagram", audience_network: "Audience Network", messenger: "Messenger", threads: "Threads", whatsapp: "WhatsApp" };
  const APAR = { android_smartphone: "Celular Android", iphone: "iPhone", desktop: "Computadora", android_tablet: "Tablet Android", ipad: "iPad", ipod: "iPod", other: "Otros" };
  const GEN = { female: "Mujeres", male: "Varones", unknown: "Sin dato" };
  const medir = (x) => [usd(x.gasto, 2), n(x.clics), n(x.checkout), n(x.compras), usd(x.compras ? x.gasto / x.compras : null, 2), x.gasto ? n(x.valor / x.gasto, 2) : "—"];
  const CAB = ["Gasto:n", "Clics:n", "Pagos iniciados:n", "Compras:n", "Costo por compra:n", "ROAS:n"];
  const CORTA = ["Gasto:n", "Compras:n", "Costo por compra:n", "ROAS:n"], corta = (x) => { const m = medir(x); return [m[0], m[3], m[4], m[5]]; };
  function calor() {
    const m = P.d.calor, max = Math.max(1, ...m.flat()), D = ["Lunes", "Martes", "Miércoles", "Jueves", "Viernes", "Sábado", "Domingo"];
    return el("div", { class: "tabla" }, el("table", { class: "calor" }, el("thead", {}, el("tr", {}, el("th", {}, ""), Array.from({ length: 24 }, (_, h) => el("th", { scope: "col" }, h)))),
      el("tbody", {}, m.map((f, i) => el("tr", {}, el("th", { scope: "row" }, D[i]), f.map((v, h) => el("td", { style: `--q:${v ? 14 + v / max * 86 : 0}%`, class: v / max > .55 ? "alto" : "", ...P.conGlobo(() => [el("b", {}, D[i] + ", " + h + " a " + (h + 1) + " h"), v + (v === 1 ? " venta" : " ventas")]) }, v || "")))))));
  }
  P.secciones.publico = () => {
    const p = P.per(), edades = {}, gen = {};
    for (const x of p.edad) { for (const [o, k] of [[edades, x.edad], [gen, x.genero]]) { const e = o[k] = o[k] || { k, gasto: 0, clics: 0, checkout: 0, compras: 0, valor: 0 }; for (const c of ["gasto", "clics", "checkout", "compras", "valor"]) e[c] += x[c]; } }
    const horas = p.hora.map((h) => ({ ...h })), porDia = {}; P.d.calor.forEach((f, i) => { porDia[i] = f.reduce((a, b) => a + b, 0); });
    const E = Object.values(edades).filter((e) => e.gasto > .5).sort((a, b) => a.k.localeCompare(b.k)), G = Object.values(gen).sort((a, b) => b.gasto - a.gasto);
    return [
      panel("Cuándo compran", "Ventas reales de los últimos 30 días, por día y hora de Argentina.", calor()),
      panel("Gasto y compras por hora", "Según Meta, " + P.periodo + " días, en la hora de tu cuenta publicitaria.",
        el("div", { class: "grid2" }, el("div", {}, el("h3", {}, "Compras"), columnas(horas, [{ k: "compras", nombre: "Compras", color: "--s-ing" }], { ancho: 560, alto: 210, eje: (x) => x.hora, detalle: (x) => [x.hora + " a " + (x.hora + 1) + " h", n(x.compras) + " compras", "Gasto " + usd(x.gasto, 2)] })),
          el("div", {}, el("h3", {}, "Gasto (US$)"), columnas(horas, [{ k: "gasto", nombre: "Gasto", color: "--s-gas" }], { ancho: 560, alto: 210, eje: (x) => x.hora, detalle: (x) => [x.hora + " a " + (x.hora + 1) + " h", "Gasto " + usd(x.gasto, 2), n(x.compras) + " compras"] })))),
      el("div", { class: "grid2" }, panel("Edad", "Según Meta.", tabla(["Edad", ...CORTA], E.map((x) => [x.k === "Unknown" ? "Sin dato" : x.k.replace("-", " a "), ...corta(x)]))), panel("Género", "Según Meta.", tabla(["Género", ...CORTA], G.map((x) => [GEN[x.k] || x.k, ...corta(x)])))),
      panel("Dónde aparece el anuncio", "Según Meta, de mayor a menor gasto.", tabla(["Red", "Lugar", ...CAB], p.ubicacion.filter((x) => x.gasto >= .5).map((x) => [RED[x.red] || x.red, LUGAR[x.lugar] || x.lugar.replaceAll("_", " "), ...medir(x)]))),
      panel("Aparato", "Según Meta.", tabla(["Aparato", ...CAB], p.aparato.map((x) => [APAR[x.aparato] || x.aparato.replaceAll("_", " "), ...medir(x)]))),
    ];
  };

  // ================================================================ CONSEJOS
  const TEMA = { anuncios: "Anuncios", conversion: "Conversión", producto: "Producto", contenido: "Contenido", paises: "Países", otro: "Otro" }, IMP = { alto: ["ok", "Impacto alto"], medio: ["warn", "Impacto medio"], bajo: ["", "Impacto bajo"] };
  async function aTareas(c, b) {
    b.disabled = true;
    try { await window.panel.pedir("/api/col/tareas", { method: "POST", body: JSON.stringify({ grupo: "semana", hecha: false, orden: Date.now(), texto: c.titulo + " · " + c.que_hacer }) }); P.textos.push(c.titulo + " · "); b.textContent = "En tus tareas"; } catch (e) { b.disabled = false; alert("No se pudo: " + e.message); }
  }
  P.secciones.consejos = () => {
    const c = P.c, pt = P.d.puntaje;
    return [
      el("div", { class: "panel" }, el("div", { class: "fila-cab" }, el("div", {}, el("h2", {}, "Qué haría para escalar"), el("p", { class: "muted" }, "Son propuestas: nada se cambia solo en Meta ni en Impultienda." + (c ? " Escritos " + dia(c.generado) + " a las " + c.generado.slice(11, 16) + "." : ""))),
        el("button", { class: "b sec", type: "button", disabled: P.estado.corriendo, onclick: () => P.actualizar(true) }, "Pedir consejos nuevos")),
        c ? el("div", { class: "consejos" }, c.consejos.map((x) => el("article", { class: "consejo" }, el("div", { class: "acc" }, chip(...IMP[x.impacto]), chip("", TEMA[x.tema])), el("h3", {}, x.titulo), el("p", {}, x.que_se_ve), el("p", {}, el("b", {}, "Qué hacer: "), x.que_hacer),
          el("details", {}, el("summary", {}, "Riesgo y vuelta atrás"), el("p", {}, x.riesgo), el("p", {}, "Vuelta atrás: " + x.vuelta_atras)),
          el("div", {}, el("button", { class: "b sec", type: "button", disabled: P.enTareas(x), onclick: (e) => aTareas(x, e.target) }, P.enTareas(x) ? "En tus tareas" : "Pasar a tareas"))))) : pocos("Todavía no hay consejos.")),
      pt.consejos.length ? panel("Lo que sugiere Meta", "Puntaje de la cuenta: " + n(pt.valor) + " de 100. A Meta le conviene que gastes más: tomalo como dato, no como orden.", el("div", { class: "lista" }, [...pt.consejos].sort((a, b) => b.puntos - a.puntos).map((x) => el("div", { class: "fila" }, chip("", "+" + n(x.puntos)), el("div", { class: "txt" }, el("b", {}, x.titulo), el("div", { class: "muted" }, x.texto)), x.link && /^https:\/\/([a-z]+\.)?(facebook|meta)\.com\//.test(x.link) ? el("a", { class: "enlace", href: x.link, target: "_blank", rel: "noopener" }, "Ver") : null)))) : null,
    ];
  };
})();
