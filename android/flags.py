"""Ubuntu's framework-res stops at Android 10, so aapt refuses flagInputMethodEditor. This sets it in the compiled XML:
the one value of type 0x11 (hex int) that is exactly 0x40 becomes 0x8040."""
import struct, sys, zipfile
src, dst = sys.argv[1:]
with zipfile.ZipFile(src) as a, zipfile.ZipFile(dst, "w") as b:
    for i in a.infolist():
        d = a.read(i)
        if i.filename == "res/xml/service.xml":
            old, new = (struct.pack("<HBBI", 8, 0, 0x11, v) for v in (0x40, 0x8040))
            assert d.count(old) == 1, d.count(old)
            d = d.replace(old, new)
        b.writestr(i, d, i.compress_type)
