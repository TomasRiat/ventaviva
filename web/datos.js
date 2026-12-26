// Tareas, ideas y notas: una base chica contra el servidor de esta PC. Avisa sola cuando algo cambia.
(function () {
  async function pedir(url, opciones) {
    const r = await fetch(url, { headers: { "Content-Type": "application/json" }, ...opciones });
    if (!r.ok) { let t = await r.text(); try { t = JSON.parse(t).detail || t; } catch (e) {} throw new Error(t); }
    return r.json();
  }
  const subs = [];
  const sinMeta = (d) => { const { id, _v, _act, ...resto } = d; return resto; };

  async function avisar(s) {
    try {
      if (s.tipo === "col") {
        const docs = await pedir("/api/col/" + s.col);
        s.cb({ docs: docs.map((d) => ({ id: d.id, data: () => sinMeta(d) })) });
      } else {
        const r = await pedir("/api/doc/" + s.col + "/" + encodeURIComponent(s.id));
        s.cb({ exists: r.exists, data: () => r.data });
      }
    } catch (e) { if (s.err) s.err(e); }
  }
  let pendiente = null;
  function refrescar() {
    clearTimeout(pendiente);
    pendiente = setTimeout(() => subs.forEach(avisar), 30);
  }
  // si otra cosa cambió la base (una actualización, otra pestaña), se recarga sola
  let firma = null;
  setInterval(async () => {
    try { const f = (await pedir("/api/cambios")).firma; if (firma && f !== firma) refrescar(); firma = f; } catch (e) {}
  }, 4000);

  const tras = async (p) => { const r = await p; refrescar(); return r; };
  const db = {
    collection: (col) => ({
      onSnapshot(cb, err) { const s = { tipo: "col", col, cb, err }; subs.push(s); avisar(s); },
      add: (data) => tras(pedir("/api/col/" + col, { method: "POST", body: JSON.stringify(data) })),
    }),
    doc: (ruta) => {
      const i = ruta.indexOf("/"), col = ruta.slice(0, i), id = ruta.slice(i + 1);
      const url = "/api/doc/" + col + "/" + encodeURIComponent(id);
      return {
        onSnapshot(cb, err) { const s = { tipo: "doc", col, id, cb, err }; subs.push(s); avisar(s); },
        set: (d) => tras(pedir(url, { method: "PUT", body: JSON.stringify(d) })),
        update: (d) => tras(pedir(url, { method: "PATCH", body: JSON.stringify(d) })),
        delete: () => tras(pedir(url, { method: "DELETE" })),
      };
    },
  };
  window.panel = { pedir, refrescar, db };
})();
