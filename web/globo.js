// Globo terráqueo: se arrastra, se acerca y gira solo hasta que lo tocás. Sin librerías.
(function () {
  const { el } = P, G = Math.PI / 180, quieto = matchMedia("(prefers-reduced-motion: reduce)");
  const st = { lon: -62, lat: -8, z: 1, gira: !quieto.matches }, ZMAX = 9;
  const ZONAS = { "América": [-72, 0, 1], "Europa y África": [14, 18, 1], "Asia y Oceanía": [118, 0, 1] };
  let formas = null, redibujar = () => {};
  new MutationObserver(() => redibujar(true)).observe(document.documentElement, { attributes: true, attributeFilter: ["data-theme"] });
  matchMedia("(prefers-color-scheme: dark)").addEventListener("change", () => redibujar(true));

  const nada = (c) => c.replace(/[\d.]+\)$/, "0)");  // el mismo color, transparente
  const vec = (lon, lat) => [Math.cos(lat * G) * Math.cos(lon * G), Math.cos(lat * G) * Math.sin(lon * G), Math.sin(lat * G)];
  function preparar(mundo) {
    return Object.entries(mundo).map(([c, m]) => {
      let x0 = 180, y0 = 90, x1 = -180, y1 = -90;
      const v3 = m.r.map((r) => {
        const v = new Float32Array(r.length / 2 * 3);
        for (let i = 0, j = 0; i < r.length; i += 2, j += 3) {
          const x = r[i] / 100, y = r[i + 1] / 100, c = Math.cos(y * G);
          v[j] = c * Math.cos(x * G); v[j + 1] = c * Math.sin(x * G); v[j + 2] = Math.sin(y * G);
          if (x < x0) x0 = x; if (x > x1) x1 = x; if (y < y0) y0 = y; if (y > y1) y1 = y;
        }
        return v;
      });
      const g = m.r[0]; let a = 1e9, b = -1e9, d = 1e9, e = -1e9;  // tamaño de la parte más grande, en radianes
      for (let i = 0; i < g.length; i += 2) { a = Math.min(a, g[i]); b = Math.max(b, g[i]); d = Math.min(d, g[i + 1]); e = Math.max(e, g[i + 1]); }
      return { c, n: m.n, r: m.r, v: v3, caja: [x0, y0, x1, y1], centro: vec(...m.c), lonlat: m.c, tam: Math.max((b - a) * Math.cos(m.c[1] * G), e - d) / 100 * G };
    });
  }
  function dentro(f, lon, lat) {
    if (lon < f.caja[0] || lon > f.caja[2] || lat < f.caja[1] || lat > f.caja[3]) return false;
    const x = lon * 100, y = lat * 100; let si = false;
    for (const r of f.r) for (let i = 0, j = r.length - 2; i < r.length; j = i, i += 2) if ((r[i + 1] > y) !== (r[j + 1] > y) && x < (r[j] - r[i]) * (y - r[i + 1]) / (r[j + 1] - r[i + 1]) + r[i]) si = !si;
    return si;
  }
  const red = [];  // meridianos y paralelos cada 30°
  for (let k = -180; k < 180; k += 30) { const l = []; for (let q = -90; q <= 90; q += 4) l.push(vec(k, q)); red.push(l); }
  for (let k = -60; k <= 60; k += 30) { const l = []; for (let q = -180; q <= 180; q += 4) l.push(vec(q, k)); red.push(l); }

  /** o: { mundo, color(c) → css o null, ayuda(c, nombre), abrir(c), vivos: {país: personas}, titulo } */
  P.centrarGlobo = (c) => { const f = formas && formas.find((q) => q.c === c); if (f) { st.lon = f.lonlat[0]; st.lat = f.lonlat[1]; st.gira = false; } };
  P.prepararGlobo = (mundo) => { formas = formas || preparar(mundo); };
  P.globoTerraqueo = function (o) {
    P.prepararGlobo(o.mundo);
    const cv = el("canvas", { class: "mapa esfera", tabindex: 0, role: "img", "aria-label": o.titulo }), cx = cv.getContext("2d");
    const capa = el("svg:svg", { class: "capa", "aria-hidden": "true" }), sonda = el("i", { hidden: true });
    const vivos = formas.filter((f) => o.vivos[f.c]).map((f) => { const g = el("svg:g", {}, el("svg:circle", { class: "onda", r: 13 }), el("svg:circle", { class: "vivo", r: 5.5 })); capa.append(g); return { f, g }; });
    let W = 0, H = 0, R = 0, E, N, F, col = null, sobre = null, pend = 0, antes = 0, vuelo = null, inercia = null, encima = false;
    const tmp = new Float32Array(20000);

    function colores() {
      const css = getComputedStyle(cv), v = (k) => css.getPropertyValue(k).trim();
      const real = (c) => { sonda.style.color = c; return getComputedStyle(sonda).color; };
      col = { mar1: v("--g-mar1"), mar2: v("--g-mar2"), halo: v("--g-halo"), red: v("--g-red"), sombra: v("--g-sombra"), linea: v("--g-linea"), fg: v("--fg"), nada: v("--g-nada"), de: {} };
      for (const f of formas) { const c = o.color(f.c); if (c) col.de[f.c] = real(c); }
    }
    function base() {
      const a = st.lon * G, b = st.lat * G;
      E = [-Math.sin(a), Math.cos(a), 0]; N = [-Math.sin(b) * Math.cos(a), -Math.sin(b) * Math.sin(a), Math.cos(b)]; F = vec(st.lon, st.lat);
      R = (Math.min(W, H) / 2 - 16) * st.z;
    }
    const pos = (v) => [W / 2 + R * (v[0] * E[0] + v[1] * E[1]), H / 2 - R * (v[0] * N[0] + v[1] * N[1] + v[2] * N[2]), v[0] * F[0] + v[1] * F[1] + v[2] * F[2]];
    function trazar(f) {  // lo que queda del otro lado se pega al borde del disco
      let algo = false; cx.beginPath();
      for (const v of f.v) {
        let ve = false, k = 0;
        for (let j = 0; j < v.length; j += 3) {
          const a = v[j], b = v[j + 1], c = v[j + 2]; let x = a * E[0] + b * E[1], y = a * N[0] + b * N[1] + c * N[2];
          if (a * F[0] + b * F[1] + c * F[2] < 0) { const h = Math.hypot(x, y) || 1; x /= h; y /= h; } else ve = true;
          tmp[k++] = W / 2 + R * x; tmp[k++] = H / 2 - R * y;
        }
        if (!ve) continue;
        algo = true; cx.moveTo(tmp[0], tmp[1]); for (let i = 2; i < k; i += 2) cx.lineTo(tmp[i], tmp[i + 1]); cx.closePath();
      }
      return algo;
    }
    function dibujar() {
      const dpr = Math.min(2, devicePixelRatio || 1), w = cv.clientWidth, h = cv.clientHeight;
      if (!w || !h) return;
      if (w !== W || h !== H || cv.width !== Math.round(w * dpr)) { W = w; H = h; cv.width = Math.round(w * dpr); cv.height = Math.round(h * dpr); capa.setAttribute("viewBox", `0 0 ${w} ${h}`); }
      if (!col) colores();
      base(); cx.setTransform(dpr, 0, 0, dpr, 0, 0); cx.clearRect(0, 0, W, H);
      const X = W / 2, Y = H / 2, disco = () => { cx.beginPath(); cx.arc(X, Y, R, 0, 7); };
      let g = cx.createRadialGradient(X, Y, R * .97, X, Y, R + 16); g.addColorStop(0, col.halo); g.addColorStop(1, nada(col.halo));
      cx.fillStyle = g; cx.beginPath(); cx.arc(X, Y, R + 16, 0, 7); cx.fill();
      g = cx.createRadialGradient(X - R * .3, Y - R * .35, R * .1, X, Y, R); g.addColorStop(0, col.mar1); g.addColorStop(1, col.mar2);
      cx.fillStyle = g; disco(); cx.fill();
      cx.strokeStyle = col.red; cx.lineWidth = 1; cx.beginPath();
      for (const l of red) { let baja = false; for (const v of l) { const [x, y, z] = pos(v); if (z < 0) { baja = false; continue; } if (baja) cx.lineTo(x, y); else cx.moveTo(x, y); baja = true; } }
      cx.stroke(); cx.lineJoin = "round";
      let marcado = null;
      for (const f of formas) { if (!trazar(f)) continue; cx.fillStyle = col.de[f.c] || col.nada; cx.fill("evenodd"); cx.strokeStyle = col.linea; cx.lineWidth = .7; cx.stroke(); if (f === sobre) marcado = f; }
      g = cx.createRadialGradient(X, Y, R * .72, X, Y, R); g.addColorStop(0, nada(col.sombra)); g.addColorStop(1, col.sombra);
      cx.fillStyle = g; disco(); cx.fill();
      for (const f of formas) {  // los países muy chicos con anuncios se ven como un punto
        if (!col.de[f.c] || f.tam * R > 9) continue;
        const [x, y, z] = pos(f.centro); if (z < .05) continue;
        cx.beginPath(); cx.arc(x, y, f === sobre ? 6 : 4.5, 0, 7); cx.fillStyle = col.de[f.c]; cx.fill(); cx.strokeStyle = f === sobre ? col.fg : col.linea; cx.lineWidth = 1.5; cx.stroke();
      }
      if (marcado) { trazar(marcado); cx.strokeStyle = col.fg; cx.lineWidth = 1.8; cx.stroke(); }
      for (const { f, g: q } of vivos) { const [x, y, z] = pos(f.centro); q.style.display = z > .05 ? "" : "none"; q.setAttribute("transform", `translate(${x.toFixed(1)} ${y.toFixed(1)})`); }
    }
    function cuadro(t) {
      pend = 0; if (!cv.isConnected) return;
      const dt = Math.min(60, t - antes || 16), r = cv.getBoundingClientRect(), aLaVista = r.bottom > 0 && r.top < innerHeight; let sigue = false;
      if (vuelo) {
        const k = Math.min(1, (t - vuelo.t) / 700), s = k < .5 ? 4 * k ** 3 : 1 - (2 - 2 * k) ** 3 / 2;
        st.lon = vuelo.de[0] + vuelo.dl * s; st.lat = vuelo.de[1] + (vuelo.a[1] - vuelo.de[1]) * s; st.z = vuelo.de[2] + (vuelo.a[2] - vuelo.de[2]) * s;
        if (k >= 1) vuelo = null; else sigue = true;
      } else if (inercia) {
        mover(inercia[0] * dt, inercia[1] * dt); inercia = inercia.map((v) => v * Math.exp(-dt / 260)); if (Math.hypot(...inercia) < .01) inercia = null; else sigue = true;
      } else if (st.gira) {
        sigue = true; if (t - antes < 30) { pedir(); return; }  // 30 cuadros por segundo alcanzan
        if (!encima && aLaVista) st.lon += dt * .005; else { antes = t; pedir(); return; }
      }
      antes = t; dibujar(); if (sigue) pedir(); else antes = 0;
    }
    const pedir = () => { if (!pend) pend = requestAnimationFrame(cuadro); };
    redibujar = (tema) => { if (tema) col = null; pedir(); };
    function mover(dx, dy) { st.lon = ((st.lon - dx / R / G + 540) % 360) - 180; st.lat = Math.max(-80, Math.min(80, st.lat + dy / R / G)); }
    function acercar(k) { st.z = Math.max(1, Math.min(ZMAX, st.z * k)); cv.style.touchAction = st.z > 1.05 ? "none" : "pan-y"; pedir(); }
    function volar(a) { frenar(); inercia = null; if (quieto.matches) { [st.lon, st.lat, st.z] = a; return acercar(1); } vuelo = { t: performance.now(), de: [st.lon, st.lat, st.z], a, dl: ((a[0] - st.lon + 540) % 360) - 180 }; cv.style.touchAction = a[2] > 1.05 ? "none" : "pan-y"; pedir(); }
    const bGira = el("button", { type: "button", class: "gira", onclick: () => { st.gira = !st.gira; poner(); pedir(); } });
    const poner = () => { bGira.textContent = st.gira ? "Frenar" : "Girar"; };
    const frenar = () => { st.gira = false; poner(); };

    function pais(e) {
      const r = cv.getBoundingClientRect(), px = e.clientX - r.left, py = e.clientY - r.top, x = (px - W / 2) / R, y = (H / 2 - py) / R, h = x * x + y * y;
      if (!E || h > 1) return null;
      let cerca = null, d0 = 11;  // primero los puntitos, que son difíciles de acertar
      for (const f of formas) if (col.de[f.c] && f.tam * R <= 9) { const [a, b, z] = pos(f.centro), d = Math.hypot(a - px, b - py); if (z > .05 && d < d0) { d0 = d; cerca = f; } }
      if (cerca) return cerca;
      const z = Math.sqrt(1 - h), v = [0, 1, 2].map((i) => x * E[i] + y * N[i] + z * F[i]), lon = Math.atan2(v[1], v[0]) / G, lat = Math.asin(Math.max(-1, Math.min(1, v[2]))) / G;
      return formas.find((f) => dentro(f, lon, lat)) || null;
    }
    const dedos = new Map(); let movio = false, vel = [0, 0], tm = 0, sep = 0;
    cv.addEventListener("pointerdown", (e) => { dedos.set(e.pointerId, [e.clientX, e.clientY]); if (dedos.size === 1) movio = false; vel = [0, 0]; tm = e.timeStamp; sep = 0; inercia = vuelo = null; cv.setPointerCapture(e.pointerId); });
    cv.addEventListener("pointermove", (e) => {
      const d = dedos.get(e.pointerId);
      if (!d) { encima = e.pointerType === "mouse"; const f = pais(e); if (f !== sobre) { sobre = f; dibujar(); } cv.style.cursor = f && col.de[f.c] ? "pointer" : "grab"; return f ? P.globo(e, ...o.ayuda(f.c, f.n)) : P.sinGlobo(); }
      const dx = e.clientX - d[0], dy = e.clientY - d[1];
      if (!movio && dedos.size === 1 && Math.hypot(dx, dy) < 5) return;
      if (!movio) { movio = true; frenar(); P.sinGlobo(); sobre = null; cv.style.cursor = "grabbing"; }
      dedos.set(e.pointerId, [e.clientX, e.clientY]);
      if (dedos.size === 2) { const [a, b] = [...dedos.values()], s = Math.hypot(a[0] - b[0], a[1] - b[1]); if (sep) acercar(s / sep); sep = s; return; }
      const dt = Math.max(1, e.timeStamp - tm); tm = e.timeStamp; vel = [dx / dt, dy / dt].map((v, i) => vel[i] * .5 + v * .5); mover(dx, dy); pedir();
    });
    const soltar = (e) => {
      if (!dedos.delete(e.pointerId)) return; sep = 0; cv.style.cursor = "";
      if (e.type === "pointercancel") return;
      if (!movio) { const f = pais(e); if (f && col.de[f.c]) { P.sinGlobo(); o.abrir(f.c); } else if (f) { frenar(); P.globo(e, ...o.ayuda(f.c, f.n)); } }
      else if (!dedos.size && !quieto.matches && e.timeStamp - tm < 60 && Math.hypot(...vel) > .1) { inercia = vel; pedir(); }
    };
    cv.addEventListener("pointerup", soltar); cv.addEventListener("pointercancel", soltar);
    cv.addEventListener("pointerleave", () => { encima = false; if (!dedos.size) { P.sinGlobo(); if (sobre) { sobre = null; pedir(); } } });
    cv.addEventListener("wheel", (e) => { if (st.z <= 1 && e.deltaY > 0) return; e.preventDefault(); frenar(); acercar(e.deltaY > 0 ? 1 / 1.18 : 1.18); }, { passive: false });
    cv.addEventListener("keydown", (e) => { const m = { ArrowLeft: [40, 0], ArrowRight: [-40, 0], ArrowUp: [0, 40], ArrowDown: [0, -40] }[e.key]; if (m) { e.preventDefault(); frenar(); mover(...m); pedir(); } else if (e.key === "+" || e.key === "-") { frenar(); acercar(e.key === "+" ? 1.3 : 1 / 1.3); } });
    new ResizeObserver(pedir).observe(cv);
    poner(); acercar(1);
    return el("div", { class: "marco cielo" }, el("div", { class: "zonas" }, Object.entries(ZONAS).map(([t, a]) => el("button", { type: "button", onclick: () => volar(a) }, t)), bGira), el("div", { class: "lienzo" }, cv, capa), sonda,
      el("div", { class: "zoom" }, el("button", { type: "button", "aria-label": "Acercar", onclick: () => { frenar(); acercar(1.5); } }, "+"), el("button", { type: "button", "aria-label": "Alejar", onclick: () => { frenar(); acercar(1 / 1.5); } }, "−")));
  };
})();
