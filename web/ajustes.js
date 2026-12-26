// Bienvenida, conexiones y ajustes.
(function () {
  const { el, panel, chip } = P, pedir = window.panel.pedir, $ = (id) => document.getElementById(id);
  let A = null, C = null, cuentas = null, buscando = "";

  async function ejemplo(si, b) {
    if (b) b.disabled = true;
    try { await pedir("/api/ejemplo", { method: "POST", body: JSON.stringify({ activo: si }) }); } catch (e) { if (b) b.disabled = false; return alert(e.message); }
    A = null; P.d = null; P.c = null; await P.recargar(); P.pintar();
    if (si) $("t-negocio").click();
  }
  P.bienvenida = () => el("div", { class: "panel bienvenida" }, el("h2", {}, "Tus ventas y tus anuncios, en un solo lugar"),
    el("p", {}, "Ventaviva junta lo que cobrás en Impultienda con lo que gastás en Meta y te dice cuánto te queda, qué anuncios venden y qué conviene tocar. Solo lee: nunca cambia nada en tus cuentas."),
    el("div", { class: "acc" }, el("button", { class: "b", type: "button", onclick: () => $("t-ajustes").click() }, "Conectar mis cuentas"), el("button", { class: "b sec", type: "button", onclick: (e) => ejemplo(true, e.target) }, "Ver un ejemplo con datos inventados")));

  // ---- conexiones
  const COMO = {
    claude: [el("span", {}, "Instalá Claude Code y entrá con tu cuenta: "), el("a", { class: "enlace", href: "https://code.claude.com/docs/es/setup", target: "_blank", rel: "noopener" }, "guía de instalación")],
    impultienda: "claude mcp add --scope user --transport http impultienda https://mcp.impultienda.ar/mcp", meta: "claude mcp add --scope user --transport http meta-ads https://mcp.facebook.com/ads",
  };
  const DICE = { bien: ["ok", "Conectado"], "sin permiso": ["warn", "Falta autorizar"], "sin comprobar": ["", "Configurado"], falla: ["bad", "No responde"], falta: ["", "Sin conectar"] };
  function conexion(k, nombre, para, estado) {
    const bien = estado === "bien", orden = COMO[k];
    return el("li", { class: "conexion" }, el("div", { class: "fila-cab" }, el("div", {}, el("b", {}, nombre), el("small", { class: "muted" }, para)), chip(...DICE[estado])),
      bien ? null : estado === "sin comprobar" ? el("p", { class: "muted" }, "Claude Code no lo comprueba desde acá. Se prueba al traer los datos.") : k === "claude" ? el("p", { class: "muted" }, COMO.claude) : el("div", { class: "pila-c" },
        estado === "falta" && copiable(orden),
        el("p", { class: "muted" }, (estado === "falta" ? "Pegá esa línea en una terminal. Después abrí " : "Abrí ") + "«claude», escribí /mcp, elegí " + (k === "meta" ? "meta-ads" : "impultienda") + " y autorizá en el navegador.")));
  }
  const copiable = (orden) => el("div", { class: "orden-c" }, el("code", {}, orden), el("button", { class: "b sec", type: "button", onclick: (e) => navigator.clipboard.writeText(orden).then(() => { e.target.textContent = "Copiado"; }) }, "Copiar"));
  const preguntar = () => el("div", { class: "panel" }, el("div", { class: "fila-cab" }, el("h2", {}, "Preguntale a Claude"), C.propio === "falta" ? null : chip("ok", "Agregado")),
    el("p", {}, "Desde Claude Code podés preguntar «¿cuánto me quedó esta semana?» o «¿qué anuncio gasta sin vender?». Lee lo que ya está guardado acá y no puede cambiar nada."),
    C.propio === "falta" ? el("p", { class: "muted" }, "Pegá esta línea en una terminal y abrí Claude Code de nuevo:") : null,
    C.propio === "falta" ? copiable('claude mcp add --scope user ventaviva "' + C.programa + '" mcp') : null);
  function comprobar() { C = null; buscando = "conexiones"; P.pintar(); pedir("/api/conexiones").then((r) => { C = r; }, () => { C = { claude: null, impultienda: "falla", meta: "falla" }; }).finally(() => { buscando = ""; ver(); }); }
  const ver = () => { if (P.actual() === "ajustes") P.pintar(); };

  function formulario() {
    const campo = (t, i, nota) => el("label", { class: "campo" }, t, i, nota && el("small", {}, nota));
    const txt = (k, a = {}) => el("input", { type: "text", name: k, value: A[k], ...a }), nro = (k, a = {}) => el("input", { type: "number", min: 0, step: 1, name: k, value: A[k] || "", ...a });
    const op = (k, l) => el("select", { name: k }, l.map(([v, t]) => el("option", { value: v, selected: String(A[k]) === String(v) }, t)));
    const cta = txt("cuenta_meta", { inputmode: "numeric", placeholder: "Vacío si no hacés anuncios" });
    const elegir = cuentas && el("div", { class: "acc" }, cuentas.length ? cuentas.map((c) => el("button", { class: "b sec", type: "button", onclick: () => { cta.value = c.id; } }, c.nombre + (c.empresa ? " · " + c.empresa : ""))) : "Meta no devolvió ninguna cuenta.");
    return el("form", { class: "panel ajustes", onsubmit: async (e) => {
      e.preventDefault(); const b = e.submitter, primera = !A.listo, d = Object.fromEntries(new FormData(e.target)); d.consejos = !!d.consejos; d.listo = true; b.disabled = true;
      try { A = await pedir("/api/ajustes", { method: "POST", body: JSON.stringify(d) }); } catch (x) { b.disabled = false; return alert(x.message); }
      if (primera) { await P.actualizar(false); $("t-negocio").click(); } else { await P.recargar(); P.pintar(); $("aviso").hidden = false; $("aviso").textContent = "Ajustes guardados."; setTimeout(() => { $("aviso").hidden = true; }, 2500); }
    } }, el("h2", {}, "Tu negocio"),
      el("div", { class: "campos" }, campo("Nombre", txt("negocio", { maxlength: 60, required: true })), campo("Cuenta publicitaria de Meta", cta, "El número, sin «act_»."),
        campo("Objetivo de facturación por día (US$)", nro("objetivo_dia")), campo("Tope de gasto en anuncios por día (US$)", nro("tope_dia"))),
      el("div", { class: "acc" }, el("button", { class: "b sec", type: "button", disabled: !!buscando || P.estado.ejemplo, onclick: () => { buscando = "cuentas"; A = { ...A, ...Object.fromEntries(new FormData(document.querySelector(".ajustes"))) }; ver(); pedir("/api/cuentas", { method: "POST" }).then((r) => { cuentas = r; }, (x) => alert(x.message)).finally(() => { buscando = ""; ver(); }); } }, buscando === "cuentas" ? "Buscando…" : "Buscar mis cuentas de Meta")), elegir,
      el("h3", {}, "Actualización"),
      el("div", { class: "campos" }, campo("Traer los datos solo", op("cada_minutos", [[0, "No, lo hago yo"], [15, "Cada 15 minutos"], [30, "Cada 30 minutos"], [60, "Cada hora"], [120, "Cada 2 horas"]]), "Mientras el programa esté prendido."), campo("Desde las", nro("desde", { max: 23, value: A.desde })), campo("Hasta las", nro("hasta", { max: 24, value: A.hasta }))),
      el("label", { class: "interruptor" }, el("input", { type: "checkbox", role: "switch", name: "consejos", checked: A.consejos }), el("span", {}, el("b", {}, "Consejos automáticos"), el("small", {}, "Dos veces por día, a la mañana y a la noche. Le manda a Claude los números ya resumidos, sin datos de tus compradores."))),
      el("p", { class: "muted" }, "Cada actualización usa el plan o el saldo de tu cuenta de Claude. Con 14 tiendas, cada 15 minutos y con consejos, medimos el equivalente a unos US$ 3 por día. Con menos tiendas o menos seguido, baja."),
      el("h3", {}, "Para que los consejos te conozcan"),
      campo("Contá cómo trabajás", el("textarea", { name: "contexto", rows: 5, maxlength: 8000, placeholder: "Qué vendés, qué estás probando y hasta cuándo, qué no querés tocar." }, A.contexto)),
      el("details", {}, el("summary", {}, "Opciones de anuncios"), el("div", { class: "campos" },
        campo("Estilos para comparar", el("textarea", { name: "estilos", rows: 3, placeholder: "reto = Reto\ntestimonio = Testimonio" }, A.estilos), "Uno por línea: si el nombre del anuncio tiene esa palabra, va a ese estilo. Sin reglas, compara videos contra imágenes."),
        campo("Carpeta con tus videos", txt("videos", { placeholder: "C:\\Videos\\Anuncios" }), "Opcional. Meta no siempre entrega el video del anuncio: si está ahí, lo busca y lo muestra. Necesita ffmpeg."))),
      el("div", {}, el("button", { class: "b", type: "submit" }, A.listo ? "Guardar" : "Guardar y traer mis datos")));
  }

  P.secciones.ajustes = () => {
    if (!A) { pedir("/api/ajustes").then((r) => { A = r; ver(); }); return [panel("Cargando…")]; }
    if (P.estado.ejemplo) return [el("div", { class: "panel" }, el("h2", {}, "Estás viendo un negocio inventado"), el("p", {}, "Las tiendas, los anuncios y las ventas no existen. Tus datos, si ya los conectaste, están guardados aparte."), el("div", {}, el("button", { class: "b", type: "button", onclick: (e) => ejemplo(false, e.target) }, "Salir del ejemplo y conectar mis cuentas")))];
    if (!C && !buscando) { setTimeout(comprobar); }
    return [
      el("div", { class: "panel" }, el("div", { class: "fila-cab" }, el("h2", {}, "Conexiones"), el("button", { class: "b sec", type: "button", disabled: !!buscando, onclick: comprobar }, "Volver a comprobar")),
        el("p", { class: "muted" }, "Los datos llegan a través de tu Claude Code, con los permisos que vos le das. Ventaviva no ve ni guarda tus contraseñas."),
        C ? el("ul", { class: "lista" }, conexion("claude", "Claude Code", "Trae los datos y escribe los consejos", C.claude ? "bien" : "falta"), conexion("impultienda", "Impultienda", "Ventas, tiendas y carritos. Su conector pide el plan Max o Unlimited", C.claude ? C.impultienda : "falta"), conexion("meta", "Meta Ads", "Gasto y resultados de los anuncios. Opcional", C.claude ? C.meta : "falta")) : el("p", { class: "vacio" }, "Comprobando… tarda unos segundos.")),
      formulario(),
      C && C.claude && C.programa && preguntar(),
      el("p", { class: "muted" }, "¿Querés mostrarle el panel a alguien sin mostrar tus números? ", el("button", { class: "enlace boton", type: "button", onclick: (e) => ejemplo(true, e.target) }, "Ver el ejemplo con datos inventados"))].filter(Boolean);
  };
  document.addEventListener("pestana", (e) => { if (e.detail === "ajustes") { A = null; cuentas = null; } }, true);
})();
