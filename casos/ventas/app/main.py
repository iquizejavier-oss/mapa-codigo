"""Arranca el sistema de ventas y junta las rutas."""
from fastapi import FastAPI
from . import rutas
from .informes import router as informes_router

app = FastAPI()

@app.get("/robots.txt")
def robots():
    return "x"

@app.middleware("http")
async def medir(request, call_next):
    return await call_next(request)

for modulo in rutas.TODAS:
    app.include_router(modulo.router)
app.include_router(informes_router, prefix="/admin")
