from fastapi import APIRouter
from fastapi.responses import HTMLResponse
from .. import models, ventas
from ..web import render

router = APIRouter()

def _pagina(request):
    return render(request, "vender.html")

@router.get("/vender", response_class=HTMLResponse)
def vender(request):
    return _pagina(request)

@router.post("/api/ventas")
def crear(request, db=None):
    return ventas.guardar(db, 10)

@router.get("/venta/{venta_id}")
def ver(venta_id: int, db=None):
    return db.get(models.Venta, venta_id)

@router.api_route("/salir", methods=["GET", "POST"])
def salir():
    return "x"

@router.post("/api/ventas/{venta_id}/anular")
def anular(venta_id: int):
    return RedirectResponse(f"/venta/{venta_id}?ok=1")

@router.post("/api/ventas/{venta_id}/revisada")
def revisada(venta_id: int):
    return "x"
