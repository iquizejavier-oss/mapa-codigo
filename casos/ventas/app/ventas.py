from . import models
from .telegram import avisar

def guardar(db, total):
    db.add(models.Venta(total=total))
    avisar(total)
