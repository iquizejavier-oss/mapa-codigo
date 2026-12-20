async function enviar() { await fetch("/api/ventas", { method: "POST" }); document.title = "x"; }
Cola.guardar("venta", "/api/ventas", {});
const anular = (id) => "/api/ventas/" + id + "/anular";
