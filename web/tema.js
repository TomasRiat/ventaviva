// Encabezado de cada sección.
(function () {
  const $ = (id) => document.getElementById(id);
  const d = new Date().toLocaleDateString("es-AR", { weekday: "long", day: "numeric", month: "long" });
  $("fecha-larga").textContent = d[0].toUpperCase() + d.slice(1);
  function poner(t) {
    $("titulo-tab").textContent = $("t-" + t).textContent.trim();
    $("t-" + t).scrollIntoView({ block: "nearest", inline: "center" });
  }
  document.addEventListener("pestana", (e) => { poner(e.detail); window.scrollTo(0, 0); });
  poner(document.querySelector('.tabs [aria-selected="true"]').dataset.tab);
})();
