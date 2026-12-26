// Copiar los comandos.
for (const b of document.querySelectorAll(".orden button")) b.addEventListener("click", async () => {
  const c = b.parentElement.querySelector("code");
  try { await navigator.clipboard.writeText(c.textContent); b.textContent = "Copiado"; }
  catch { getSelection().selectAllChildren(c); b.textContent = "Seleccionado"; }
  setTimeout(() => { b.textContent = "Copiar"; }, 2500);
});
