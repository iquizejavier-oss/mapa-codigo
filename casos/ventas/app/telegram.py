import httpx
def avisar(total):
    httpx.post(f"https://api.telegram.org/bot{total}/sendMessage")
