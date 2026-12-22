"""App unter Windows testen: abgeschottet starten, bedienen, Screenshots machen (braucht Pillow).

Aufruf:
  python tools/ui-test/win.py start 1280x800 [Fotoordner ...]   App mit eigenem Stand starten
  python tools/ui-test/win.py run <screenshot-ordner> <befehl> ...
  python tools/ui-test/win.py stop                              Test-App beenden

Befehle (Koordinaten in Pixeln des Screenshots, gleiche Schreibweise wie drive.py):
  c:x:y  Linksklick    rc:x:y  Rechtsklick    dc:x:y  Doppelklick    d:x1:y1:x2:y2  ziehen
  k:Taste[:Control+Shift]  z. B. k:Right, k:z:Control, k:BackSpace, k:Escape
  t:text  Text tippen  wheel:x:y:n  Mausrad (n>0 hoch)
  w:sek   warten       s:name  Screenshot <ordner>/<name>.png    close  Fenster schließen

Einstellungen, Fortschritt, Protokoll und Ausgaben liegen in BRS_TEST_DIR (sonst %TEMP%/brs-test),
im Unterordner home. Eine installierte App bleibt unberührt: Gesteuert wird nur der Prozess, den
`start` gestartet hat, über Fensternachrichten. Maus und Tastatur des Nutzers bleiben frei.
Einschränkung: Tooltips sind nicht verlässlich, sie richten sich nach dem echten Mauszeiger.
"""
import ctypes, os, pathlib, subprocess, sys, tempfile, time
from ctypes import wintypes as wt
from PIL import Image

REPO = pathlib.Path(__file__).resolve().parents[2]
EXE = REPO / "target" / "release" / "bilderrahmen-swiper.exe"
OUT = pathlib.Path(os.environ.get("BRS_TEST_DIR") or pathlib.Path(tempfile.gettempdir()) / "brs-test")
PIDFILE = OUT / "app.pid"
u, g, k = ctypes.WinDLL("user32"), ctypes.WinDLL("gdi32"), ctypes.WinDLL("kernel32")
u.SetProcessDpiAwarenessContext.argtypes = [ctypes.c_void_p]
u.SetProcessDpiAwarenessContext(ctypes.c_void_p(-4))
ENUM = ctypes.WINFUNCTYPE(wt.BOOL, wt.HWND, wt.LPARAM)
for f, res, args in [
    (u.GetDC, wt.HDC, [wt.HWND]), (u.ReleaseDC, ctypes.c_int, [wt.HWND, wt.HDC]),
    (u.PrintWindow, wt.BOOL, [wt.HWND, wt.HDC, wt.UINT]),
    (u.PostMessageW, wt.BOOL, [wt.HWND, wt.UINT, wt.WPARAM, wt.LPARAM]),
    (u.GetClientRect, wt.BOOL, [wt.HWND, ctypes.POINTER(wt.RECT)]),
    (u.ClientToScreen, wt.BOOL, [wt.HWND, ctypes.POINTER(wt.POINT)]),
    (u.EnumWindows, wt.BOOL, [ENUM, wt.LPARAM]),
    (u.GetWindowThreadProcessId, wt.DWORD, [wt.HWND, ctypes.POINTER(wt.DWORD)]),
    (u.IsWindowVisible, wt.BOOL, [wt.HWND]), (u.VkKeyScanW, ctypes.c_short, [wt.WCHAR]),
    (g.CreateCompatibleDC, wt.HDC, [wt.HDC]), (g.DeleteDC, wt.BOOL, [wt.HDC]),
    (g.CreateCompatibleBitmap, wt.HBITMAP, [wt.HDC, ctypes.c_int, ctypes.c_int]),
    (g.SelectObject, wt.HGDIOBJ, [wt.HDC, wt.HGDIOBJ]), (g.DeleteObject, wt.BOOL, [wt.HGDIOBJ]),
    (g.GetDIBits, ctypes.c_int, [wt.HDC, wt.HBITMAP, wt.UINT, wt.UINT, ctypes.c_void_p, ctypes.c_void_p, wt.UINT]),
    (k.OpenProcess, wt.HANDLE, [wt.DWORD, wt.BOOL, wt.DWORD]), (k.CloseHandle, wt.BOOL, [wt.HANDLE]),
    (k.QueryFullProcessImageNameW, wt.BOOL, [wt.HANDLE, wt.DWORD, wt.LPWSTR, ctypes.POINTER(wt.DWORD)]),
]:
    f.restype, f.argtypes = res, args


def test_pid():
    """PID der Test-App, nur wenn dahinter wirklich noch die .exe aus diesem Repo steckt."""
    try:
        pid = int(PIDFILE.read_text())
    except (OSError, ValueError):
        return None
    h = k.OpenProcess(0x1000, False, pid)
    if not h:
        return None
    buf, n = ctypes.create_unicode_buffer(1024), wt.DWORD(1024)
    ok = k.QueryFullProcessImageNameW(h, 0, buf, ctypes.byref(n))
    k.CloseHandle(h)
    return pid if ok and os.path.normcase(buf.value) == os.path.normcase(str(EXE)) else None


def window(pid):
    found = []

    def each(h, _):
        p = wt.DWORD()
        u.GetWindowThreadProcessId(h, ctypes.byref(p))
        r = wt.RECT()
        u.GetClientRect(h, ctypes.byref(r))
        if p.value == pid and u.IsWindowVisible(h) and r.right > 200 and r.bottom > 200:
            found.append(h)
        return True

    u.EnumWindows(ENUM(each), 0)
    return found[0] if found else None


def stop():
    pid = test_pid()
    if pid:
        subprocess.run(["taskkill", "/PID", str(pid), "/F"], capture_output=True)
        time.sleep(0.3)
    PIDFILE.unlink(missing_ok=True)


def start(size, folders):
    if not EXE.exists():
        sys.exit("Erst bauen: cargo build --release")
    stop()
    home = OUT / "home"
    (home / "Pictures").mkdir(parents=True, exist_ok=True)
    env = dict(os.environ, USERPROFILE=str(home), LOCALAPPDATA=str(home / "AppData"),
               BRS_CONFIG=str(home / "einstellungen.ron"), BRS_SIZE=size, BRS_DEBUG="1")
    with open(OUT / "app.log", "wb") as log:
        p = subprocess.Popen([str(EXE), *map(os.path.abspath, folders)], cwd=OUT, env=env,
                             stdin=subprocess.DEVNULL, stdout=log, stderr=log)
    PIDFILE.write_text(str(p.pid))
    for _ in range(60):
        if window(p.pid):
            time.sleep(1.5)
            print(f"läuft (PID {p.pid}), Stand: {home}, Ausgabe: {OUT / 'app.log'}")
            return
        if p.poll() is not None:
            sys.exit(f"App beendet sich sofort (Code {p.returncode}), siehe {OUT / 'app.log'}")
        time.sleep(0.25)
    sys.exit("Kein Fenster gefunden")


def shot(h, path):
    r, o = wt.RECT(), wt.POINT()
    u.GetClientRect(h, ctypes.byref(r))
    u.ClientToScreen(h, ctypes.byref(o))
    w, hh = r.right, r.bottom
    dc = u.GetDC(h)
    mem, bmp = g.CreateCompatibleDC(dc), g.CreateCompatibleBitmap(dc, w, hh)
    old = g.SelectObject(mem, bmp)
    ok = u.PrintWindow(h, mem, 3)  # nur Innenbereich, auch wenn das Fenster verdeckt ist
    g.SelectObject(mem, old)
    head = (ctypes.c_uint32 * 10)(40, w, (-hh) & 0xFFFFFFFF, 1 | 32 << 16)
    buf = ctypes.create_string_buffer(w * hh * 4)
    g.GetDIBits(mem, bmp, 0, hh, buf, head, 0)
    g.DeleteObject(bmp)
    g.DeleteDC(mem)
    u.ReleaseDC(h, dc)
    im = Image.frombuffer("RGB", (w, hh), buf, "raw", "BGRX", 0, 1)
    if not ok or im.getbbox() is None:
        sys.exit("Screenshot ist leer (Fenster minimiert?)")
    path.parent.mkdir(parents=True, exist_ok=True)
    im.save(path)
    print(path)


VK = dict(Left=0x25, Up=0x26, Right=0x27, Down=0x28, BackSpace=8, Tab=9, Return=13, Enter=13, Escape=27,
          space=0x20, Delete=0x2E, Home=0x24, End=0x23, Prior=0x21, Next=0x22, Shift=0x10, Control=0x11, Alt=0x12,
          **{f"F{i}": 0x6F + i for i in range(1, 13)})
EXTENDED = {0x25, 0x26, 0x27, 0x28, 0x2E, 0x24, 0x23, 0x21, 0x22}


class Driver:
    def __init__(self, h):
        self.h = h

    def post(self, msg, wp, lp):
        u.PostMessageW(self.h, msg, wp, lp)

    def mouse(self, msg, x, y, wp=0):
        self.post(msg, wp, (y & 0xFFFF) << 16 | x & 0xFFFF)

    def click(self, x, y, right=False, n=1):
        # Bewegen und Klicken in einem Zug, sonst meldet Windows dazwischen „Maus nicht im Fenster“
        down, up, flag = (0x204, 0x205, 2) if right else (0x201, 0x202, 1)
        for _ in range(n):
            self.mouse(0x200, x, y)
            self.mouse(down, x, y, flag)
            self.mouse(0x200, x, y, flag)
            self.mouse(up, x, y)
            time.sleep(0.08)

    def drag(self, x1, y1, x2, y2, steps=15):
        self.mouse(0x200, x1, y1)
        self.mouse(0x201, x1, y1, 1)
        for i in range(1, steps + 1):
            self.mouse(0x200, x1 + (x2 - x1) * i // steps, y1 + (y2 - y1) * i // steps, 1)
            time.sleep(0.016)
        self.mouse(0x200, x2, y2, 1)
        self.mouse(0x202, x2, y2)

    def key(self, name, mods=()):
        vk = VK.get(name) or u.VkKeyScanW(name) & 0xFF
        state = (ctypes.c_ubyte * 256)()
        me, app = k.GetCurrentThreadId(), u.GetWindowThreadProcessId(self.h, None)
        # Umschalttasten liest die App aus dem Tastaturzustand ihres Threads
        attached = bool(mods) and u.AttachThreadInput(me, app, True)
        if attached:
            u.GetKeyboardState(state)
            for m in mods:
                state[VK[m.removesuffix("_L")]] = 0x80
                state[{"Shift": 0xA0, "Control": 0xA2, "Alt": 0xA4}[m.removesuffix("_L")]] = 0x80
            u.SetKeyboardState(state)
        lp = 1 | u.MapVirtualKeyW(vk, 0) << 16 | (1 << 24 if vk in EXTENDED else 0)
        self.post(0x100, vk, lp)
        time.sleep(0.08)
        self.post(0x101, vk, lp | 0xC0000000)
        time.sleep(0.08)
        if attached:
            u.SetKeyboardState((ctypes.c_ubyte * 256)())
            u.AttachThreadInput(me, app, False)

    def wheel(self, x, y, n):
        o = wt.POINT(x, y)
        u.ClientToScreen(self.h, ctypes.byref(o))
        for _ in range(abs(n)):
            self.mouse(0x200, x, y)
            self.mouse(0x20A, o.x, o.y, ((120 if n > 0 else -120) & 0xFFFF) << 16)
            time.sleep(0.03)


def run(shots, cmds):
    pid = test_pid()
    h = pid and window(pid)
    if not h:
        sys.exit("Test-App läuft nicht, erst `start` aufrufen")
    d = Driver(h)
    for c in cmds:
        op, *a = c.split(":")
        if op == "c": d.click(int(a[0]), int(a[1]))
        elif op == "rc": d.click(int(a[0]), int(a[1]), right=True)
        elif op == "dc": d.click(int(a[0]), int(a[1]), n=2)
        elif op == "d": d.drag(*map(int, a[:4]))
        elif op == "k": d.key(a[0], tuple(a[1].split("+")) if len(a) > 1 and a[1] else ())
        elif op == "t":
            for ch in c[2:]: d.post(0x102, ord(ch), 1)
        elif op == "wheel": d.wheel(*map(int, a[:3]))
        elif op == "w": time.sleep(float(a[0]))
        elif op == "s":
            time.sleep(0.6)
            shot(h, pathlib.Path(shots) / f"{a[0]}.png")
        elif op == "close":
            d.post(0x10, 0, 0)
            for _ in range(40):
                if not test_pid(): break
                time.sleep(0.25)
            else: sys.exit("App hat sich nicht beendet")
        else: sys.exit(f"Unbekannter Befehl: {c}")


if __name__ == "__main__":
    sys.stdout.reconfigure(encoding="utf-8")
    match sys.argv[1:]:
        case ["start", size, *folders]: start(size, folders)
        case ["run", shots, *cmds]: run(shots, cmds)
        case ["stop"]: stop()
        case _: sys.exit(__doc__)
