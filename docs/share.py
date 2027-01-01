"""Draws the picture that is shown when the site is shared (site/img/share.png and share-en.png), and the icon for a phone's
home screen. Needs: pip install playwright. Usage: python3 share.py"""
import pathlib
from playwright.sync_api import sync_playwright
site = pathlib.Path(__file__).resolve().parent.parent / "site"
ICON = (site / "icon.svg").read_text().replace("#ffcf33", "#T").replace("#1d1a13", "#ffcf33").replace("#T", "#1d1a13")
BARS = '<svg viewBox="0 0 290 40" preserveAspectRatio="none">' + (site / "index.html").read_text().split('preserveAspectRatio="none">')[1].split("</svg>")[0] + "</svg>"
CSS = (site / "style.css").read_text().replace("fonts/", (site / "fonts").as_uri() + "/")
PAGE = """<html dir="%s"><style>%s
body{width:1200px;height:630px;background:#ffcf33;color:#1d1a13;padding:64px 76px;display:flex;flex-direction:column;justify-content:space-between}
.name{font-size:52px;gap:20px} .name svg{width:84px;height:84px} h1{font-size:132px;white-space:nowrap} [dir=ltr] h1{font-size:94px} p{font-size:37px;line-height:1.3;max-width:none}
.strip{width:auto;margin:0;box-shadow:none;border-radius:50px;padding:20px 34px;gap:26px} .strip i{width:24px;height:24px} .strip svg{height:52px;stroke-width:9} *{animation:none!important}
</style><body><div class="name">%s%s</div><h1>%s</h1><p>%s</p><div class="strip"><i></i>%s</div></body></html>"""
TEXT = {"share": ("rtl", "קולמוס", "מדברים, וזה נכתב.", "הקלדה קולית בעברית ובאנגלית, לאנדרואיד, ל-Windows ולמק"),
        "share-en": ("ltr", "Kolmus", "Say it, and it’s written.", "Offline dictation for Android, Windows and Mac")}
with sync_playwright() as p:
    b = p.chromium.launch()
    page = b.new_page(viewport={"width": 1200, "height": 630})
    html = site / "share.tmp.html"   # a file, so that the fonts beside it may load
    try:
        for name, (way, app, head, line) in TEXT.items():
            html.write_text(PAGE % (way, CSS, ICON, app, head, line, BARS))
            page.goto(html.as_uri()); page.evaluate("document.fonts.ready")
            page.screenshot(path=site / "img" / f"{name}.png")
        # square: the phone rounds the corners itself
        html.write_text("<body style='margin:0'>" + (site / "icon.svg").read_text().replace('rx="14"', ""))
        page.set_viewport_size({"width": 180, "height": 180}); page.goto(html.as_uri())
        page.screenshot(path=site / "img" / "touch.png")
    finally:
        html.unlink()
    b.close()
