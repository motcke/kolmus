"""Draws the download buttons of the READMEs, and the pictures of what Windows and macOS show at the first start, into this
folder. Needs: pip install playwright, and the fonts of npm's @fontsource/heebo.
Usage: python3 pictures.py <folder of heebo's files>"""
import pathlib, sys
from playwright.sync_api import sync_playwright
fonts, here = pathlib.Path(sys.argv[1]).resolve(), pathlib.Path(__file__).resolve().parent
CSS = "".join("@font-face{font-family:H;font-weight:%d;src:url(%s)format('woff2');unicode-range:%s}" %
    (w, (fonts / f"heebo-{s}-{w}-normal.woff2").as_uri(), r)
    for w in (400, 700) for s, r in (("hebrew", "U+0590-05FF,U+200C-2010"), ("latin", "U+0000-00FF,U+2000-206F"))) + """
*{box-sizing:border-box;margin:0} body{font:16px/1.4 H;color:#1d1a13;background:transparent} #p{width:max-content}
.b{display:flex;align-items:center;gap:20px;border-radius:20px;padding:0 30px;background:#1d1a13;color:#fff;width:330px;height:92px}
.b b{display:block;font-size:23px;line-height:1.2} .b span{font-size:15px;opacity:.8} .b svg{flex:none}
.big{background:#ffcf33;color:#1d1a13;width:680px;height:132px;padding:0 44px;gap:30px} .big b{font-size:42px} .big span{font-size:20px;opacity:.85}
.on{outline:4px solid #e0442f;outline-offset:4px;border-radius:6px}
.w{width:460px;height:290px;background:#1f4e9c;color:#fff;padding:24px 28px;position:relative} .w h1{font-size:22px;margin-bottom:12px;font-weight:400} .w p{font-size:14px;margin-bottom:12px}
.wb{position:absolute;bottom:22px;display:flex;gap:16px} .wb div{border:2px solid #fff;padding:5px 20px;font-size:15px}
.m{width:300px;background:#eceae6;border:1px solid #cfccc4;border-radius:16px;padding:22px;text-align:center} .m b{display:block;margin:10px 0 6px} .m p{font-size:13px;color:#555}
.mb{background:#dcd9d3;border-radius:8px;padding:6px;margin-top:10px;font-size:14px}
.s{width:460px;background:#f4f2ee;border:1px solid #cfccc4;border-radius:14px;padding:18px 22px} .s .r{background:#fff;border-radius:10px;padding:14px 16px;margin-top:12px;display:flex;align-items:center;gap:14px;font-size:14px}
.g{height:9px;border-radius:5px;background:#dedbd3} .btn{background:#e7e4dd;border-radius:7px;padding:5px 14px;white-space:nowrap;margin-inline-start:auto;font-weight:700}
"""
DOWN = lambda c, s: f'<svg width="{s}" height="{s}" viewBox="0 0 24 24" fill="none" stroke="{c}" stroke-width="2.6" stroke-linecap="round" stroke-linejoin="round"><path d="M12 3v12M6.5 10 12 15.5 17.5 10M4 20.5h16"/></svg>'
ICON = '<svg width="48" height="48" viewBox="0 0 108 108"><rect width="108" height="108" rx="26" fill="#ffcf33"/><path d="M34,48V60M44,38V70M54,46V62M64,32V76M74,48V60" stroke="#1d1a13" stroke-width="6" stroke-linecap="round"/></svg>'

def pictures(he):
    t = lambda en, h: h if he else en
    button = lambda big, name, more: f'<div class="b {"big" if big else ""}">{DOWN("#1d1a13" if big else "#ffcf33", 64 if big else 40)}<div><b>{name}</b><span>{more}</span></div></div>'
    return {
        "download-android": button(1, t("Download for Android", "להורדה לאנדרואיד"), t("Android 11 and later", "אנדרואיד 11 ומעלה")),
        "download-windows": button(0, t("For Windows", "להורדה ל-Windows"), t("Windows 10 and 11", "Windows 10 ו-11")),
        "download-mac": button(0, t("For Mac", "להורדה למק"), t("macOS 12 and later", "macOS 12 ומעלה")),
        "windows-1": f'<div class="w"><h1>{t("Windows protected your PC", "Windows הגן על המחשב")}</h1><p>{t("Microsoft Defender SmartScreen prevented an unrecognized app from starting.", "SmartScreen של Microsoft Defender מנע הפעלה של יישום לא מוכר.")}</p><u class="on">{t("More info", "מידע נוסף")}</u><div class="wb" style="inset-inline-end:28px"><div>{t("Don’t run", "אל תפעיל")}</div></div></div>',
        "windows-2": f'<div class="w"><h1>{t("Windows protected your PC", "Windows הגן על המחשב")}</h1><p dir="ltr" style="text-align:{t("left", "right")}">App: Kolmus.exe</p><div class="wb" style="inset-inline-end:28px"><div class="on">{t("Run anyway", "הפעל בכל זאת")}</div><div>{t("Don’t run", "אל תפעיל")}</div></div></div>',
        "mac-1": f'<div class="m">{ICON}<b>{t("“Kolmus” Not Opened", "״Kolmus״ לא נפתח")}</b><p>{t("Apple could not verify “Kolmus” is free of malware.", "Apple לא הצליחה לוודא ש-Kolmus נקי מתוכנות זדוניות.")}</p><div class="mb on" style="border-radius:8px"><b style="margin:0">{t("Done", "סיום")}</b></div><div class="mb">{t("Move to Trash", "העברה לפח")}</div></div>',
        "mac-2": f'<div class="s"><b style="font-size:18px">{t("Privacy &amp; Security", "פרטיות ואבטחה")}</b><div class="r"><div class="g" style="width:190px"></div></div><div class="r"><div class="g" style="width:150px"></div></div><div class="r"><span>{t("“Kolmus” was blocked to protect your Mac.", "״Kolmus״ נחסם כדי להגן על המק.")}</span><span class="btn on">{t("Open Anyway", "פתח בכל זאת")}</span></div></div>',
    }

with sync_playwright() as p:
    page = p.chromium.launch().new_page(device_scale_factor=2, viewport={"width": 900, "height": 600})
    for he in (False, True):
        for name, body in pictures(he).items():
            f = here / "tmp.html"
            f.write_text(f'<meta charset="utf-8"><style>{CSS}</style><div id="p" style="padding:{0 if "download" in name else 8}px" dir="{"rtl" if he else "ltr"}">{body}</div>', encoding="utf8")
            page.goto(f.as_uri()); page.evaluate("document.fonts.ready")
            page.locator("#p").screenshot(path=here / f'{name}{"" if he else "-en"}.png', omit_background=True)
            f.unlink()
