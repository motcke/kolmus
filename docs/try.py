"""Draws the moving picture at the top of the READMEs, which leads to the site (try.png and try-en.png, animated PNGs): the
first screen of the site, with its sentence being written. Its words are the site's own.
Needs: pip install playwright pillow. Usage: python3 try.py"""
import io, pathlib, re
from PIL import Image
from playwright.sync_api import sync_playwright
here = pathlib.Path(__file__).resolve().parent
site = here.parent / "site"
ICON = (site / "icon.svg").read_text().replace("#ffcf33", "#T").replace("#1d1a13", "#ffcf33").replace("#T", "#1d1a13")
CSS = (site / "style.css").read_text().replace("fonts/", (site / "fonts").as_uri() + "/")
STYLE = """html{background:none} body{background:none;width:1200px} .card{background:#ffcf33;color:#1d1a13;border-radius:44px;padding:44px 60px 52px}
.head{display:flex;align-items:center;justify-content:space-between} .name{font-size:54px;gap:20px} .name svg{width:84px;height:84px} h1{font-size:92px;white-space:nowrap} [dir=ltr] h1{font-size:72px}
.sheet{margin-top:38px;height:310px;padding:34px 48px;font-size:60px;line-height:1.4;border-radius:22px;overflow:hidden} .caret{width:6px}
.strip{width:auto;height:132px;margin:-66px 40px 0;border-radius:66px;padding:0 48px;gap:30px;font-size:52px;box-shadow:0 0 0 11px #ffcf33;background:#1d1a13} .strip i{width:42px;height:42px} .strip svg{height:70px;stroke-width:9}
*{animation:none!important;color-scheme:light}"""
LABEL = {"try": "לנסות עכשיו, בדפדפן", "try-en": "Try it now, in your browser"}
BARS = 15

def wave(k):   # k: the frame, or None at rest
    h = [[5, 11, 7, 16, 9, 18, 12, 6, 15, 10, 17, 8, 13, 6, 9][i] * (1 if k is None else .3 + .7 * ((k * (3 + i % 4) + i * 5) % 7) / 6) for i in range(BARS)]
    return '<path d="%s"/>' % "".join(f"M{6 + i * 278 / (BARS - 1):.0f} {20 - v:.1f}v{2 * v:.1f}" for i, v in enumerate(h))

with sync_playwright() as p:
    page = p.chromium.launch().new_page(viewport={"width": 1200, "height": 700})
    for name, path in (("try", "index.html"), ("try-en", "en/index.html")):
        html = (site / path).read_text()
        pick = lambda r: re.search(r, html, re.S).group(1)
        tmp = site / "try.tmp.html"   # a file, so that the fonts beside it may load
        tmp.write_text(f'<html dir="{pick("<html[^>]* dir=.([a-z]+)") if "dir=" in html[:60] else "ltr"}"><style>{CSS}{STYLE}</style><body><div class="card"><div class="head"><h1>{pick("<h1>(.*?)</h1>")}</h1><div class="name">{ICON}</div></div>'
            f'<div class="sheet">{pick(r"<div class=.sheet.[^>]*>(.*?)</div>")}</div><div class="strip"><i></i><span>{LABEL[name]}</span><svg viewBox="0 0 290 40" preserveAspectRatio="none"></svg></div></div></body></html>', encoding="utf8")
        page.goto(tmp.as_uri()); page.evaluate("document.fonts.ready"); tmp.unlink()
        last = max(map(int, re.findall(r"--n:(\d+)", html)))
        def shot(n, k):   # the words up to n
            page.evaluate("""([n, wave]) => { document.querySelector('.strip svg').innerHTML = wave
                for (const s of document.querySelectorAll('.sheet [style]')) s.style.display = s.className !== 'caret' && +s.style.getPropertyValue('--n') > n ? 'none' : '' }""", [n, wave(k)])
            return Image.open(io.BytesIO(page.locator(".card").screenshot(omit_background=True))).convert("RGBA")
        full = shot(last, None)   # first too: it is all that some apps show
        frames, times = [full], [1600]
        for k in range(3 * (last + 2)):
            frames.append(shot(k // 3 - 1, k)); times.append(130)
        frames.append(full); times.append(3000)
        full.save(here / f"{name}.png", save_all=True, append_images=frames[1:], duration=times, loop=3, optimize=True)
