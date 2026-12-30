"""Assemble dist/index.html, un seul fichier : python3 tools/page.py moteur.wasm"""
import base64
import pathlib
import sys

racine = pathlib.Path(__file__).resolve().parent.parent
lire = lambda p: (racine / "web" / p).read_text(encoding="utf-8")
script = "\n".join(p.read_text(encoding="utf-8") for p in sorted((racine / "web" / "js").glob("*.js")))
wasm = pathlib.Path(sys.argv[1]).read_bytes()
page = lire("app.html").replace("__STYLE__", lire("style.css")).replace("__SCRIPT__", script)
page = page.replace("__WASM__", base64.b64encode(wasm).decode("ascii"))
(racine / "dist").mkdir(exist_ok=True)
(racine / "dist" / "index.html").write_text(page, encoding="utf-8")
print(f"moteur {len(wasm) / 1024:.0f} Ko, page {len(page.encode()) / 1024:.0f} Ko")
