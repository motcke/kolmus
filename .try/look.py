import re, subprocess as S, time, xml.etree.ElementTree as E
def sh(*a, ok=True):
    r = S.run(['adb', *a], capture_output=True, timeout=180); o = (r.stdout + r.stderr).decode('utf-8', 'replace')
    if ok and r.returncode: print('!', a, o)
    return o
def s(c): return sh('shell', c, ok=False)
def shot(n): open(f'out/{n}.png', 'wb').write(S.run(['adb', 'exec-out', 'screencap', '-p'], capture_output=True).stdout); print('shot', n)
def dump():
    for _ in range(5):
        s('uiautomator dump /sdcard/u.xml'); x = s('cat /sdcard/u.xml')
        try: return [(n.get('text'), [int(v) for v in re.findall(r'\d+', n.get('bounds'))], n.get('class')) for n in E.fromstring(x[x.index('<?xml'):]).iter('node')]
        except Exception as e: print('dump', e); time.sleep(2)
def find(t): return next((b for (x, b, c) in dump() if x and t in x), None)
def tap(b): s(f'input tap {(b[0]+b[2])//2} {(b[1]+b[3])//2}'); time.sleep(1.5)
def prefs(mic):
    s('am force-stop il.kolmus'); d = '/data/data/il.kolmus/shared_prefs'
    u = s('stat -c %U /data/data/il.kolmus').strip()
    x = f'<?xml version="1.0" encoding="utf-8" standalone="yes" ?><map><boolean name="agreed" value="true" /><boolean name="guided" value="true" /><boolean name="updates" value="false" /><string name="mic">{mic}</string></map>'
    open('/tmp/p.xml', 'w').write(x); s(f'mkdir -p {d}'); sh('push', '/tmp/p.xml', f'{d}/kolmus.xml'); s(f'chown -R {u}:{u} {d}; chmod 771 {d}; chmod 660 {d}/kolmus.xml; restorecon -R {d}')
def service(on): s(f'settings put secure enabled_accessibility_services {"il.kolmus/il.kolmus.BubbleService" if on else "null"}; settings put secure accessibility_enabled {int(on)}'); time.sleep(3)
def row():
    for _ in range(12):
        b = find(ROW)
        if b: return b
        s('input swipe 500 1700 500 900 400'); time.sleep(1)
sh('root'); time.sleep(4); sh('wait-for-device')
print(s('getprop ro.product.cpu.abilist'))
print(sh('install', '-g', 'android/build/Kolmus.apk'))
print(s('dumpsys package il.kolmus | grep -A12 "requested permissions"'))
for lang, ROW in (('he-IL', 'מיקרופון:'), ('en-US', 'Microphone:'), ('ar-EG', 'الميكروفون:')):
    prefs(''); s(f'cmd locale set-app-locales il.kolmus --locales {lang}')
    s('am start -W -n il.kolmus/.MainActivity'); time.sleep(4)
    b = row(); print(lang, b); s('input swipe 500 1500 500 1200 600'); time.sleep(1); b = row(); shot(f'1-settings-{lang}')
    tap(b); print([x for x, _, _ in dump() if x]); shot(f'2-list-{lang}')
    items = [(x, b) for x, b, c in dump() if c == 'android.widget.CheckedTextView']
    if len(items) > 1: tap(items[1][1])
    print('chosen', find(ROW) and [x for x, _, _ in dump() if x and ROW in x]); shot(f'3-chosen-{lang}')
    print(s('cat /data/data/il.kolmus/shared_prefs/kolmus.xml'))
s('cmd locale set-app-locales il.kolmus --locales he-IL'); s('settings put secure show_ime_with_hard_keyboard 1')
for name, mic in (('system', ''), ('phone', 'phone'), ('gone', 'bluetooth:Galaxy Buds2')):
    service(False); prefs(mic); service(True); s('logcat -c')
    s('am force-stop com.android.settings.intelligence; am start -W -a android.settings.APP_SEARCH_SETTINGS'); time.sleep(7)
    d = s('dumpsys window windows'); k = [p for p in re.split(r'(?=  Window #\d+ )', d) if 'package=il.kolmus' in p and 'MainActivity' not in p.split(chr(10))[0]]
    print(name, 'overlay', len(k)); shot(f'4-bubble-{name}')
    m = k and re.search(r'frame=\[(-?\d+),(-?\d+)\]\[(-?\d+),(-?\d+)\]', k[0])
    if not m: open(f'out/windows-{name}.txt', 'w').write(d); print('no bubble'); continue
    b = [int(v) for v in m.groups()]; print(b)
    b = [b[0], b[3] - 100, b[2], b[3] - 20]
    for turn in (1, 2):   # the note about a missing microphone comes only the first time
        tap(b); shot(f'5-dictating-{name}-{turn}')
        a = s('dumpsys audio'); i = a.find('RecordActivityMonitor'); print(a[i:i+1200]); time.sleep(2)
        tap([900, b[1], 1060, b[3]]); time.sleep(1.5); shot(f'6-after-{name}-{turn}'); time.sleep(6); shot(f'7-later-{name}-{turn}')
    print(s('logcat -d -s Kolmus AndroidRuntime:E'))
open('out/audio.txt', 'w').write(s('dumpsys media.audio_policy')); open('out/log.txt', 'w').write(s('logcat -d'))
