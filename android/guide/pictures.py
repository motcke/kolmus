"""Draws the pictures of the setup guide (src/il/kolmus/Guide.java) into ../res. They show what Android shows, in its two
likely languages, drawn plainly so that they fit any phone. Needs: pip install playwright pillow, and the fonts of
npm's @fontsource/heebo. Usage: python3 pictures.py <folder of heebo's files>"""
import io, pathlib, sys
from PIL import Image
from playwright.sync_api import sync_playwright
fonts = pathlib.Path(sys.argv[1]).resolve()
res = pathlib.Path(__file__).parent.parent / "res"

faces = "".join("@font-face{font-family:H;font-weight:%d;src:url(%s)format('woff2');unicode-range:%s}" %
    (w, (fonts / f"heebo-{s}-{w}-normal.woff2").as_uri(), r)
    for w in (400, 700) for s, r in (("hebrew", "U+0590-05FF,U+200C-2010,U+20AA,U+25CC,U+FB1D-FB4F"), ("latin", "U+0000-00FF,U+2000-206F")))
CSS = faces + """
*{box-sizing:border-box;margin:0} body{font:17px/1.35 H;color:#1d1a13;background:transparent}
#p{width:340px;background:#eceae4;border-radius:20px;overflow:hidden;position:relative}
.card{background:#fff;border-radius:16px;margin:0 14px;padding:0 16px}
.row{display:flex;align-items:center;gap:12px;min-height:54px;border-bottom:1px solid #eceae4} .row:last-child{border:0}
.head{font-weight:700;font-size:22px;padding:18px 24px 12px}
.bar{height:9px;border-radius:5px;background:#dcd9d0} .ic{width:26px;height:26px;border-radius:50%;background:#dcd9d0;flex:none}
.k{width:34px;height:34px;border-radius:10px;background:#ffcf33;flex:none;display:grid;place-items:center}
.on{outline:4px solid #e0442f;outline-offset:3px;border-radius:12px}
.sw{width:50px;height:28px;border-radius:14px;background:#b07a00;margin-inline-start:auto;position:relative;flex:none}
.sw:after{content:'';position:absolute;inset-inline-end:3px;top:3px;width:22px;height:22px;border-radius:50%;background:#fff}
.dim{background:#8f8c85;padding:22px 20px} .dlg{background:#fff;border-radius:22px;padding:20px}
.btn{text-align:center;padding:11px;border-radius:14px;background:#f1eee6;margin-top:9px}
"""
WAVE = '<svg width="24" height="24" viewBox="28 26 52 56"><path d="M34,48V60M44,38V70M54,46V62M64,32V76M74,48V60" stroke="#1d1a13" stroke-width="6" stroke-linecap="round"/></svg>'
MIC = '<svg width="34" height="34" viewBox="-15 -16 30 32"><rect x="-4.5" y="-13" width="9" height="16" rx="4.5" fill="#ffcf33"/><path d="M-8.7,1.5A9,8.5 0 0 0 8.7,1.5M0,8V13" stroke="#ffcf33" stroke-width="2.6" fill="none" stroke-linecap="round"/></svg>'
bar = lambda w: f'<div class="bar" style="width:{w}px"></div>'
blank = lambda w: f'<div class="row"><div class="ic"></div>{bar(w)}</div>'

def pictures(he):
    t = (lambda en, h: h if he else en)
    k = f'<div class="k">{WAVE}</div><b>{"קולמוס"}</b>'
    keys = "".join('<div style="display:flex;gap:5px;justify-content:center;margin-top:7px">' + '<div style="width:27px;height:36px;border-radius:6px;background:#fff"></div>' * n + "</div>" for n in (10, 9, 8))
    return {
        "guide_mic": f'<div class="dim"><div class="dlg"><div style="text-align:center;font-weight:700;margin-bottom:14px">{t("Allow קולמוס to record audio?", "לאפשר לאפליקציה קולמוס להקליט אודיו?")}</div>'
            f'<div class="btn on"><b>{t("While using the app", "בזמן השימוש באפליקציה")}</b></div><div class="btn">{t("Only this time", "רק הפעם")}</div><div class="btn">{t("Don’t allow", "אין אישור")}</div></div></div>',
        "guide_list": f'<div class="head">{t("Accessibility", "נגישות")}</div><div class="card">{blank(130)}{blank(96)}</div><div style="height:16px"></div>'
            f'<div class="card on" style="border-radius:16px"><div class="row"><div class="ic"></div><b>{t("Installed apps", "אפליקציות מותקנות")}</b></div></div><div style="height:22px"></div>',
        "guide_switch": f'<div class="head">{t("Installed apps", "אפליקציות מותקנות")}</div><div class="card">{blank(120)}<div class="row" style="min-height:64px">{k}<div class="sw on" style="border-radius:14px"></div></div>{blank(90)}</div><div style="height:20px"></div>',
        "guide_denied": f'<div class="dim"><div class="dlg"><b style="font-size:19px">{t("App was denied access", "הגישה של האפליקציה נדחתה")}</b><div style="display:grid;gap:9px;margin:16px 0 20px">{bar(250)}{bar(236)}{bar(150)}</div>'
            f'<div style="display:flex;justify-content:flex-end"><b class="on" style="color:#8a5f00;padding:4px 12px">{t("Close", "סגירה")}</b></div></div></div>',
        "guide_menu": f'<div style="display:flex;align-items:center;padding:16px 20px 8px"><b style="font-size:20px">{t("App info", "פרטי האפליקציה")}</b><div class="on" style="margin-inline-start:auto;padding:2px 10px;font-weight:700;font-size:24px;line-height:1.1">⋮</div></div>'
            f'<div style="display:flex;justify-content:flex-end;padding:8px 18px 0"><div class="on" style="background:#fff;border-radius:14px;padding:14px 18px;box-shadow:0 3px 12px #0003"><b>{t("Allow restricted settings", "אפשר הגדרות מוגבלות")}</b></div></div>'
            f'<div style="display:flex;gap:12px;align-items:center;padding:16px 24px 18px">{k}</div><div class="card">{blank(110)}{blank(140)}</div><div style="height:18px"></div>',
    } | ({} if he else {
        # the same in every language
        "guide_bubble": '<div dir="rtl"><div style="padding:18px 16px 12px"><div style="background:#fff;border-radius:22px;padding:12px 18px;width:300px">נפגש מחר בשמונה<span style="border-inline-start:2px solid #b07a00;margin-inline-start:2px"></span></div></div>'
            f'<div style="position:absolute;right:16px;top:78px;width:58px;height:58px;border-radius:50%;background:#1d1a13;display:grid;place-items:center" class="on2">{MIC}</div>'
            f'<div style="background:#d5d2c9;margin-top:68px;padding:6px 10px 16px">{keys}<div style="display:flex;justify-content:center;margin-top:7px"><div style="width:170px;height:36px;border-radius:6px;background:#fff"></div></div></div></div><style>.on2{{outline:4px solid #e0442f;outline-offset:4px}}</style>',
    })

with sync_playwright() as p:
    page = p.chromium.launch().new_page(device_scale_factor=2, viewport={"width": 360, "height": 900})
    for he in (False, True):
        out = res / ("drawable-iw-nodpi" if he else "drawable-nodpi"); out.mkdir(exist_ok=True)
        for name, body in pictures(he).items():
            html = pathlib.Path(out / "tmp.html"); html.write_text(f'<meta charset="utf-8"><style>{CSS}</style><div id="p" dir="{"rtl" if he else "ltr"}">{body}</div>', encoding="utf8")
            page.goto(html.resolve().as_uri()); page.evaluate("document.fonts.ready")
            Image.open(io.BytesIO(page.locator("#p").screenshot(omit_background=True))).save(out / f"{name}.webp", quality=85, method=6)
            html.unlink()
