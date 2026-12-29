"""Usa o Kon num Windows de verdade: atalhos, tela cheia, OCR, área de transferência, Ajustes, bandeja e consumo.
Roda no GitHub Actions com o OpenGL por software do Mesa ao lado do exe. Uso: windows.py <kon.exe> <pasta das fotos>"""
import ctypes, json, os, subprocess, sys, tempfile, time
from ctypes import wintypes as W
import psutil
from PIL import Image, ImageGrab, ImageDraw, ImageFont
u = ctypes.WinDLL("user32", use_last_error=True); ctypes.windll.shcore.SetProcessDpiAwareness(2)
u.FindWindowW.restype = W.HWND; u.GetForegroundWindow.restype = W.HWND
for f in ("IsWindowVisible", "SetForegroundWindow", "GetWindowRect", "PostMessageW"): getattr(u, f).argtypes = {"GetWindowRect": [W.HWND, ctypes.POINTER(W.RECT)], "PostMessageW": [W.HWND, W.UINT, W.WPARAM, W.LPARAM]}.get(f, [W.HWND])
exe, out = os.path.abspath(sys.argv[1]), os.path.abspath(sys.argv[2]); os.makedirs(out, exist_ok=True)
fails, notes = [], []
def ok(c, msg): print(("ok   " if c else "FALHA ") + msg, flush=True); (None if c else fails.append(msg)); return c
SW, SH = u.GetSystemMetrics(0), u.GetSystemMetrics(1)
def grab(): return ImageGrab.grab(include_layered_windows=True)
def shot(n): grab().save(os.path.join(out, n + ".png"))
def win(t): return u.FindWindowW(None, t)
def vis(h): return bool(h and u.IsWindowVisible(h))
def rect(h): r = W.RECT(); u.GetWindowRect(h, ctypes.byref(r)); return r.left, r.top, r.right, r.bottom
def move(x, y): u.SetCursorPos(int(x), int(y)); time.sleep(.06)
def btn(d): u.mouse_event(2 if d else 4, 0, 0, 0, 0); time.sleep(.05)
def click(x, y): move(x, y); time.sleep(.25); btn(1); btn(0); time.sleep(.35)
def key(*ks):
    for k in ks: u.keybd_event(k, 0, 0, 0); time.sleep(.02)
    for k in reversed(ks): u.keybd_event(k, 0, 2, 0); time.sleep(.02)
    time.sleep(.1)
def typ(s):
    class KI(ctypes.Structure): _fields_ = [("vk", W.WORD), ("sc", W.WORD), ("fl", W.DWORD), ("t", W.DWORD), ("x", ctypes.POINTER(ctypes.c_ulong)), ("pad", ctypes.c_ubyte * 8)]
    class IN(ctypes.Structure): _fields_ = [("ty", W.DWORD), ("ki", KI)]
    for c in s:
        for fl in (4, 6): i = IN(1, KI(0, ord(c), fl, 0, None)); u.SendInput(1, ctypes.byref(i), ctypes.sizeof(IN))
        time.sleep(.02)
CTRL, ALT, ESC, ENTER, UP = 0x11, 0x12, 0x1B, 0x0D, 0x26
def wait(f, s=6):
    t = time.time()
    while time.time() - t < s:
        if f(): return True
        time.sleep(.1)
    return False
# papel de parede próprio, para conferir o Vidro
wp = os.path.join(tempfile.mkdtemp(), "papel.bmp"); im = Image.new("RGB", (SW, SH))
for y in range(SH):
    ImageDraw.Draw(im).line([(0, y), (SW, y)], fill=(230 - 160 * y // SH, 120, 90 + 150 * y // SH))
im.save(wp); u.SystemParametersInfoW(20, 0, wp, 3)
u.keybd_event(0x5B, 0, 0, 0); u.keybd_event(0x44, 0, 0, 0); u.keybd_event(0x44, 0, 2, 0); u.keybd_event(0x5B, 0, 2, 0); time.sleep(1.5)
data = tempfile.mkdtemp(); kd = os.path.join(data, "KonNativo"); os.makedirs(kd)
json.dump({"onboarded": True, "auto_update": False, "clipboard_on": True, "sys_alerts": False}, open(os.path.join(kd, "settings.json"), "w"))
json.dump([{"id": i, "text": f"Tarefa de teste {i}", "done": False} for i in range(1, 12)], open(os.path.join(kd, "tasks.json"), "w"))
log = os.path.join(out, "kon-stderr.txt")
def start(**e): return subprocess.Popen([exe], env=dict(os.environ, APPDATA=data, KON_PORTABLE="1", KON_CI="1", KON_DEBUG="1", GALLIUM_DRIVER="llvmpipe", **e), stderr=open(log, "a"), stdout=subprocess.DEVNULL)
def last(): t = [l for l in open(log, errors="replace").read().splitlines() if l.startswith("view=")]; return t[-1] if t else ""
move(SW // 2, SH - 200)
p = start(); K = "KonNativo"
if not ok(wait(lambda: vis(win(K)) and "view=" in open(log, errors="replace").read(), 25), "a ilha abre e desenha"):
    e = os.path.join(kd, "erro.log"); print(open(e, errors="replace").read() if os.path.exists(e) else "sem erro.log"); shot("falha_inicial"); sys.exit(1)
def styles(): e = u.GetWindowLongW(win(K), -20) & 0xffffffff; return bool(e & 0x80) and not e & 0x40000 and bool(e & 0x08000000)
def drawn(): q = grab().getpixel((SW // 2 - 60, 12)); return max(q) < 130 and q[0] > q[1]
time.sleep(4); shot("01_fechada"); ok(styles(), "fora do Alt+Tab e da barra de tarefas, sem roubar o foco")
l, t, r, b = rect(win(K)); ok(abs((l + r) / 2 - SW / 2) <= 2 and t == 0, f"centralizada no topo ({l},{t},{r},{b})")
px = grab().getpixel((SW // 2 - 60, 12)); ok(max(px) < 130 and px[0] > px[1] and max(px) > 24, f"Vidro: papel de parede escurecido atrás da ilha (cor {px})")
c = psutil.Process(p.pid); c.cpu_percent(); time.sleep(8); cpu = c.cpu_percent(); mem = c.memory_info().rss / 1e6
print(f"parado: CPU {cpu:.1f}% de um núcleo, {mem:.0f} MB")
# passar o mouse abre; sair fecha
move(SW // 2, 10); ok(wait(lambda: last() == "view=Panel/home"), "passar o mouse abre o painel"); time.sleep(1); shot("02_inicio")
move(SW // 2, SH - 200); ok(wait(lambda: last().startswith("view=Compact")), "tirar o mouse fecha")
# programa de teste para foco e tela cheia
APP = "import tkinter as tk,sys\nr=tk.Tk();r.title('Teste');r.geometry('900x500+60+260')\nif len(sys.argv)>1: r.attributes('-fullscreen',True)\ne=tk.Text(r,font=('Segoe UI',28));e.pack(fill='both',expand=1);e.insert('1.0','Memorial descritivo da obra\\nConcreto fck 30 MPa');e.focus_force();r.lift();r.mainloop()"
def app(*a): return subprocess.Popen([sys.executable, "-c", APP, *a])
a = app(); wait(lambda: vis(win("Teste"))); time.sleep(.8); click(400, 600); T = win("Teste"); ok(u.GetForegroundWindow() == T, "programa de teste em primeiro plano")
# atalhos globais
key(CTRL, ALT, 0x45); ok(wait(lambda: last().startswith("view=Panel")), "Ctrl+Alt+E abre o painel"); key(CTRL, ALT, 0x45); wait(lambda: last().startswith("view=Compact"))
key(CTRL, ALT, 0x20); ok(wait(lambda: last().startswith("view=Ask")), "Ctrl+Alt+Espaço abre o Perguntar"); time.sleep(.6)
ok(u.GetForegroundWindow() == win(K), "o Perguntar recebe o teclado"); typ("10 kN em kgf="); time.sleep(.8); shot("03_perguntar")
key(ESC); ok(wait(lambda: last().startswith("view=Compact")), "Esc fecha o Perguntar"); time.sleep(.5); ok(u.GetForegroundWindow() == T, "o foco volta para o programa em que você estava")
key(CTRL, ALT, 0x20); wait(lambda: last().startswith("view=Ask")); time.sleep(.5); click(400, 600); ok(wait(lambda: last().startswith("view=Compact"), 3), "clicar fora fecha o Perguntar vazio")
# área de transferência: texto comum e CNPJ entram, senha não
def copy(s): subprocess.run(["powershell", "-NoProfile", "-Command", "Set-Clipboard -Value '" + s + "'"]); time.sleep(1.3)
copy("Revisar a planilha da obra"); copy("11.222.333/0001-81"); copy("Xk9#mPq2$vLw")
clips = [x["text"] for x in json.load(open(os.path.join(kd, "clipboard.json"), encoding="utf8"))]
ok("Revisar a planilha da obra" in clips and "11.222.333/0001-81" in clips, "guarda o que você copia, inclusive CNPJ"); ok("Xk9#mPq2$vLw" not in clips, "ignora o que parece senha")
# texto selecionado (Ctrl+Alt+R) não estraga a área de transferência
copy("antes"); click(400, 600); key(CTRL, 0x41); key(CTRL, ALT, 0x52); ok(wait(lambda: last().startswith("view=TextAct"), 5), "Ctrl+Alt+R abre as ações"); time.sleep(.8); shot("04_texto")
got = subprocess.run(["powershell", "-NoProfile", "-Command", "Get-Clipboard -Raw"], capture_output=True, text=True).stdout.strip(); ok(got == "antes", f"devolve a área de transferência ({got!r})")
sel = open(log, errors="replace").read(); key(CTRL, ALT, 0x45); time.sleep(.4); key(CTRL, ALT, 0x45); time.sleep(.6)
# Smart OCR: o recorte precisa continuar vivo enquanto você arrasta
key(CTRL, ALT, 0x54); ok(wait(lambda: vis(win("Kon OCR")), 6), "Ctrl+Alt+T abre o recorte"); time.sleep(1.2); ok(rect(win("Kon OCR"))[2:] == (SW, SH), "o recorte cobre a tela inteira")
move(80, 300); btn(1)
for i in range(12): move(80 + i * 60, 300 + i * 10)
time.sleep(.4); shot("05_recorte"); g = grab(); btn(0)
ok(wait(lambda: last().startswith("view=Ocr"), 8), "soltar o mouse lê o texto"); time.sleep(3); shot("06_ocr"); ok(not vis(win("Kon OCR")), "o recorte fecha"); key(ESC); time.sleep(.6)
# o menu Iniciar cobre a tela, mas não é um programa em tela cheia
key(0x5B); time.sleep(2); ok(vis(win(K)), "o menu Iniciar não esconde a ilha"); shot("06b_iniciar"); key(ESC); time.sleep(.8)
# tela cheia: some e VOLTA
f = app("cheia"); wait(lambda: rect(win("Teste"))[2] >= SW, 8); time.sleep(.6); click(SW // 2, SH // 2)
ok(wait(lambda: not vis(win(K)), 8), "some quando um programa entra em tela cheia"); key(CTRL, ALT, 0x45); ok(wait(lambda: vis(win(K)) and last().startswith("view=Panel"), 5), "o atalho traz a ilha por cima da tela cheia"); shot("07_sobre_tela_cheia"); key(CTRL, ALT, 0x45); time.sleep(1.5)
ok(wait(lambda: not vis(win(K)), 6), "volta a se esconder"); f.kill(); ok(wait(lambda: vis(win(K)), 6), "REAPARECE quando a tela cheia acaba"); time.sleep(1); ok(drawn(), "e volta desenhada"); ok(styles(), "os estilos da janela continuam certos")
time.sleep(.6); n = len(open(log, errors="replace").read()); move(SW // 2, 10); ok(wait(lambda: last().startswith("view=Panel")), "e continua respondendo ao mouse")
# lembrete vencendo com um programa em tela cheia: a ilha tem que aparecer por cima
move(SW // 2, SH - 200); time.sleep(1.2); key(CTRL, ALT, 0x20); wait(lambda: last().startswith("view=Ask")); time.sleep(.5); typ("me lembra em 12 seg de testar"); key(ENTER); time.sleep(.6); key(ESC); t0 = time.time()
f = app("cheia"); wait(lambda: rect(win("Teste"))[2] >= SW, 8); click(SW // 2, SH // 2); ok(wait(lambda: not vis(win(K)), 6), "escondida antes do lembrete")
ok(wait(lambda: vis(win(K)) and last().startswith("view=Remind"), 16), "o lembrete aparece por cima da tela cheia"); time.sleep(.8); shot("07b_lembrete"); f.kill(); time.sleep(1); click(SW // 2 + 200, 42); ok(wait(lambda: not last().startswith("view=Remind"), 4), "Ok fecha o lembrete"); move(SW // 2, SH - 200); time.sleep(1.2)
# páginas e Ajustes
L = SW // 2 - 330; move(SW // 2, 10); wait(lambda: last().startswith("view=Panel")); time.sleep(.6)
click(L + 553, 259); S = "Ajustes do Kon"; ok(wait(lambda: vis(win(S)), 6), "a engrenagem abre a janela de Ajustes"); time.sleep(1.2); shot("08_ajustes"); ok(last().startswith("view=Compact"), "a ilha não cobre os Ajustes"); ok(u.GetForegroundWindow() == win(S), "os Ajustes abrem na frente, com o teclado")
if vis(win(S)):
    x0, y0, x1, y1 = rect(win(S)); cy = y0 + (y1 - y0 - 560)
    for k in range(10): click(x0 + 110, cy + 74 + 17 + 38 * k); (shot(f"09_ajustes_{k}") if k in (1, 2) else None)
    ok(p.poll() is None and vis(win(S)), "todas as seções dos Ajustes abrem"); click(x0 + 300, y0 + 14); key(ESC); ok(wait(lambda: not vis(win(S)), 4), "Esc fecha os Ajustes")
for vk, name in ((0x56, "clip"),): key(CTRL, ALT, vk); ok(wait(lambda: last() == "view=Panel/" + name), "Ctrl+Alt+V abre os copiados"); time.sleep(.6); shot("10_copiados"); key(CTRL, ALT, 0x45); time.sleep(.6)
# bandeja: clique esquerdo abre; "Sair" sai
EP = ctypes.WINFUNCTYPE(W.BOOL, W.HWND, W.LPARAM); tray = []
def cb(h, _):
    b_ = ctypes.create_unicode_buffer(80); u.GetClassNameW(h, b_, 80); q = W.DWORD(); u.GetWindowThreadProcessId(h, ctypes.byref(q))
    if q.value == p.pid and "tray" in b_.value.lower(): tray.append(h)
    return True
u.EnumWindows(EP(cb), 0); move(SW // 2, SH - 200); time.sleep(1)
if ok(bool(tray), "o ícone perto do relógio existe"):
    u.PostMessageW(tray[0], 6002, 0, 0x0202); ok(wait(lambda: last().startswith("view=Panel"), 4), "clique no ícone abre o painel"); time.sleep(5)
    # abrir o menu e desistir não pode congelar a ilha
    u.PostMessageW(tray[0], 6002, 0, 0x0204); time.sleep(1.5); move(SW // 2 - 200, SH - 150); move(SW // 2 - 260, SH - 130); time.sleep(.6); key(ESC); time.sleep(.5); move(SW // 2, 10)
    ok(wait(lambda: last().startswith("view=Panel"), 4), "depois de abrir o menu e desistir, a ilha continua viva"); move(SW // 2, SH - 200); time.sleep(1.5)
    u.PostMessageW(tray[0], 6002, 0, 0x0204); time.sleep(1); shot("11_menu"); menus = []
    def cm(h, _):
        b_ = ctypes.create_unicode_buffer(80); u.GetClassNameW(h, b_, 80); q = W.DWORD(); u.GetWindowThreadProcessId(h, ctypes.byref(q))
        if b_.value == "#32768" and q.value == p.pid and u.IsWindowVisible(h): menus.append(h)
        return True
    u.EnumWindows(EP(cm), 0); mr = rect(menus[0]) if menus else (0, 0, 0, 0); print("menu:", mr, len(menus))
    ok(bool(menus), "clique direito abre o menu"); click((mr[0] + mr[2]) // 2, mr[3] - 14); time.sleep(.5); print("bandeja:", [l for l in open(log, errors="replace").read().splitlines() if l.startswith("tray=")]); ok(wait(lambda: p.poll() is not None, 6), "\"Sair do Kon\" sai de verdade")
if p.poll() is None: p.kill()
# acabamento Preto
s = json.load(open(os.path.join(kd, "settings.json"), encoding="utf8")); s["finish"] = "preto"; json.dump(s, open(os.path.join(kd, "settings.json"), "w")); p = start(); wait(lambda: vis(win(K)), 15); time.sleep(2); move(SW // 2, 10); time.sleep(1.8); shot("12_preto"); p.kill(); a.kill()
el = os.path.join(kd, "erro.log"); ok(not os.path.exists(el), "nenhum erro registrado"); os.path.exists(el) and print(open(el, errors="replace").read())
print("---- kon.log"); print("\n".join(open(os.path.join(kd, "kon.log"), errors="replace").read().splitlines()[-25:]))
print(f"\n{'TUDO CERTO' if not fails else 'FALHAS: ' + '; '.join(fails)}"); sys.exit(1 if fails else 0)
