"""Draws the icon and the feature graphics of the Google Play page, out of the app's own mark (../res/drawable/ic_fg.xml)
and colors. The sizes are Google's: icon.png 512x512 with alpha, feature-*.png 1024x500 without. Needs: pip install
playwright pillow, and the fonts of npm's @fontsource/heebo. Usage: python3 pictures.py <folder of heebo's files>"""
import io, pathlib, re, sys
from PIL import Image
from playwright.sync_api import sync_playwright
fonts = pathlib.Path(sys.argv[1]).resolve()
here = pathlib.Path(__file__).resolve().parent
SUN, INK = "#ffcf33", "#1d1a13"

path = re.search(r'pathData="([^"]+)"', (here / "../res/drawable/ic_fg.xml").read_text(encoding="utf8"))[1]
mark = lambda box, size: f'<svg {size} viewBox="{box}"><path d="{path}" stroke="{INK}" stroke-width="6" stroke-linecap="round"/></svg>'
faces = "".join("@font-face{font-family:H;font-weight:%d;src:url(%s)format('woff2');unicode-range:%s}" %
    (w, (fonts / f"heebo-{s}-{w}-normal.woff2").as_uri(), r)
    for w in (400, 800) for s, r in (("hebrew", "U+0590-05FF"), ("latin", "U+0000-00FF,U+2000-206F")))
CSS = faces + f"""
*{{box-sizing:border-box;margin:0}} body{{background:{SUN};color:{INK};font-family:H;overflow:hidden}} svg{{display:block}}
#f{{width:1024px;height:500px;display:flex;flex-direction:column;align-items:center;justify-content:center}}
#n{{display:flex;align-items:center;gap:34px;font-weight:800;font-size:168px;line-height:1}}
#c{{width:9px;height:150px;border-radius:5px;background:{INK};margin-inline-start:-14px}}
p{{font-size:44px;line-height:1.2;margin-top:26px}}
"""
# what the app does, in the order of reading: a voice, words, and the cursor they are typed at
def feature(way, name, line):
    return f'<div id="f" dir="{way}"><div id="n">{mark("31 29 46 50", "height=176")}<span>{name}</span><div id="c"></div></div><p>{line}</p></div>'

PICTURES = {
    # the part of the adaptive icon that a phone shows; Google Play rounds the corners by itself
    "icon": (512, 512, mark("18 18 72 72", "width=512 height=512")),
    "feature-he": (1024, 500, feature("rtl", "קולמוס", "מדברים, והטקסט נכתב")),
    "feature-en": (1024, 500, feature("ltr", "Kolmus", "Talk, and it is typed")),
}
with sync_playwright() as p:
    browser = p.chromium.launch()
    for name, (wide, high, body) in PICTURES.items():
        page = browser.new_page(viewport={"width": wide, "height": high})
        html = here / "tmp.html"; html.write_text(f'<meta charset="utf-8"><style>{CSS}</style>{body}', encoding="utf8")
        page.goto(html.as_uri()); page.evaluate("document.fonts.ready")
        Image.open(io.BytesIO(page.screenshot())).convert("RGBA" if name == "icon" else "RGB").save(here / f"{name}.png", optimize=True)
        html.unlink()
