"""Makes the pictures of the package, and the one for the Store's page, out of the Mac icon, which is the largest we have.
Needs: pip install pillow. Usage: python3 logos.py"""
import pathlib
from PIL import Image
here = pathlib.Path(__file__).resolve().parent
icon = Image.open(here / "../../mac/kolmus.icns").icns.getimage((512, 512, 2))  # 1024 pixels
icon = icon.crop(icon.getbbox())  # without the margins of a Mac icon

(here / "logos").mkdir(exist_ok=True)

def save(name, size, part=1.0):
    n = round(size * part)
    out = Image.new("RGBA", (size, size))
    out.paste(icon.resize((n, n), Image.LANCZOS), ((size - n) // 2,) * 2)
    out.save(here / name, optimize=True)

for scale in (100, 200, 400):
    save(f"logos/StoreLogo.scale-{scale}.png", 50 * scale // 100)
    save(f"logos/Square44x44Logo.scale-{scale}.png", 44 * scale // 100)
    save(f"logos/Square150x150Logo.scale-{scale}.png", 150 * scale // 100, 0.6)  # a tile of the Start menu in Windows 10
for size in (16, 20, 24, 30, 32, 36, 40, 48, 64, 256):
    save(f"logos/Square44x44Logo.targetsize-{size}.png", size)
save("page-logo.png", 300)
