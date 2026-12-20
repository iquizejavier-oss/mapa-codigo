from fastapi import APIRouter
router = APIRouter(prefix="/informes")

@router.get("")
def lista():
    return []
