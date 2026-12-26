// Animaciones del panel: entrada de cada sección, números que cuentan, guía del menú y luz que sigue al mouse.
(function () {
  const quieto = matchMedia("(prefers-reduced-motion: reduce)"), NUM = /\d[\d.]*(?:,\d+)?/, CUENTAN = ".kpi .v, .tira b, .grande, .objetivo text, .embudo b";
  const fondo = document.createElement("div"); fondo.className = "fondo"; fondo.setAttribute("aria-hidden", "true"); fondo.append(...[1, 2, 3].map(() => document.createElement("i"))); document.body.prepend(fondo);

  // ---- números
  const valor = (s) => Number(s.replaceAll(".", "").replace(",", "."));
  const nodo = (e) => [...e.childNodes].find((k) => k.nodeType === 3 && NUM.test(k.data));
  function contar(e, desde) {
    const t = nodo(e); if (!t) return;
    const fin = t.data, m = fin.match(NUM)[0], a = valor(m), dec = (m.split(",")[1] || "").length; if (a === desde || !isFinite(a)) return;
    let t0 = 0;
    const paso = (t1) => {
      if (!t.isConnected) return;
      t0 = t0 || t1; const k = Math.min(1, (t1 - t0) / 420), v = desde + (a - desde) * (1 - (1 - k) ** 4);
      t.data = k < 1 ? fin.replace(NUM, v.toLocaleString("es-AR", { minimumFractionDigits: dec, maximumFractionDigits: dec })) : fin;
      if (k < 1) requestAnimationFrame(paso);
    };
    requestAnimationFrame(paso);
  }

  // ---- entrada de una sección
  const reloj = new WeakMap();
  function entrar(raiz) {
    if (quieto.matches || !raiz) return;
    [...raiz.children].forEach((c, i) => c.style.setProperty("--i", i));
    raiz.querySelectorAll(".kpis, .grid3, .grid-tiendas, .consejos").forEach((g) => [...g.children].forEach((c, j) => c.style.setProperty("--j", j)));
    raiz.querySelectorAll(".graf svg").forEach((s) => s.querySelectorAll("path").forEach((p, k) => p.style.setProperty("--k", k)));
    raiz.classList.remove("entra"); void raiz.offsetWidth; raiz.classList.add("entra");
    clearTimeout(reloj.get(raiz)); reloj.set(raiz, setTimeout(() => raiz.classList.remove("entra"), 900));
  }
  const pintar = P.pintar; let clave = "";
  P.pintar = function () {
    const t = P.actual(), raiz = document.getElementById("p-" + t), antes = P.secciones[t] ? [...raiz.querySelectorAll(CUENTAN)].map((e) => { const x = nodo(e); return x ? valor(x.data.match(NUM)[0]) : null; }) : [];
    pintar();
    if (!P.secciones[t] || !P.d) return;
    const nueva = t + P.periodo, abre = nueva !== clave; clave = nueva;
    if (abre) entrar(raiz);
    if (quieto.matches) return;
    const ahora = [...raiz.querySelectorAll(CUENTAN)];
    ahora.forEach((e, i) => {
      if (abre) return contar(e, 0);
      const x = nodo(e); if (antes.length !== ahora.length || antes[i] == null || !x || antes[i] === valor(x.data.match(NUM)[0])) return;
      contar(e, antes[i]); e.classList.add("cambio");
    });
  };

  // ---- guía del menú
  const nav = document.querySelector(".lado .tabs"), guia = document.createElement("i"); guia.className = "guia"; guia.setAttribute("aria-hidden", "true"); nav.prepend(guia);
  function guiar() { const b = nav.querySelector('[aria-selected="true"]'); if (!b) return; guia.style.width = b.offsetWidth + "px"; guia.style.height = b.offsetHeight + "px"; guia.style.transform = `translate(${b.offsetLeft}px, ${b.offsetTop}px)`; }
  new ResizeObserver(guiar).observe(nav); document.fonts && document.fonts.ready.then(guiar);
  document.addEventListener("pestana", (e) => { guiar(); if (!P.secciones[e.detail]) { clave = ""; entrar(document.getElementById("p-" + e.detail)); } });

  // ---- luz que sigue al mouse
  if (matchMedia("(hover: hover)").matches) {
    let ult = null, pend = 0;
    addEventListener("pointermove", (e) => { ult = e; if (!pend) pend = requestAnimationFrame(() => { pend = 0; const c = ult.target.closest && ult.target.closest(".kpi"); if (!c) return; const r = c.getBoundingClientRect(); c.style.setProperty("--mx", ult.clientX - r.left + "px"); c.style.setProperty("--my", ult.clientY - r.top + "px"); }); }, { passive: true });
  }
})();
