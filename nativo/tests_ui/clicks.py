#!/usr/bin/env python3
"""Teste de cliques reais no Kon nativo (Linux + Xvfb): abre o painel, clica em cada botão da barra,
confere pelo log que cada página abriu, abre Ajustes e Perguntar, e falha se o app cair."""
import os, subprocess, sys, time, re
BIN = sys.argv[1] if len(sys.argv) > 1 else "target/debug/kon"
import tempfile
tmp = tempfile.mkdtemp()  # ajustes zerados a cada teste
import base64, json
os.makedirs(tmp + "/kon-nativo", exist_ok=True)
# chave de mentira: o Traduzir com IA já travou o app inteiro uma vez, então o teste passa por esse caminho
json.dump({"onboarded": True, "gemini_key_enc": "test:" + base64.b64encode(("AIza" + "x" * 35).encode()).decode()}, open(tmp + "/kon-nativo/settings.json", "w"))
json.dump([{"id": i, "text": f"tarefa {i}", "done": False} for i in range(1, 15)], open(tmp + "/kon-nativo/tasks.json", "w"))
env = dict(os.environ, DISPLAY=":9", KON_DEBUG="1", KON_DEMO="painel", KON_PAGE="home", TMPDIR=tmp, KON_WINPOS="20,600")
xv = subprocess.Popen(["Xvfb", ":9", "-screen", "0", "1200x1200x24"], stdout=subprocess.DEVNULL, stderr=subprocess.DEVNULL)
time.sleep(1)
log = open("/tmp/kon-clicks.log", "w")
app = subprocess.Popen([BIN], env=env, stderr=log, stdout=subprocess.DEVNULL)
time.sleep(3)
def x(*a): subprocess.run(["xdotool", *map(str, a)], env=env, check=False)
def key(k, name="KonNativo"):
    w = subprocess.run(["xdotool", "search", "--name", name], env=env, capture_output=True, text=True).stdout.split()
    if w: x("windowfocus", w[0]); time.sleep(0.1)
    x("key", k)
def click(px, py): x("mousemove", px, py); time.sleep(0.15); x("click", 1); time.sleep(0.45)
def shot(name): subprocess.run(["import", "-window", "root", "-crop", "660x480+270+0", f"/tmp/clk_{name}.png"], env=env)
fails = []
# barra: y = 278 - 26; percorre da esquerda para a direita
seen = []; settings_ok = False
for px in range(330, 925, 7):
    if app.poll() is not None: fails.append(f"o app fechou ao clicar em x={px}"); break
    before = open("/tmp/kon-clicks.log").read()
    click(px, 252)
    after = open("/tmp/kon-clicks.log").read()[len(before):]
    for m in re.findall(r"view=(\w+)/(\w+)", after):
        if m not in seen: seen.append(m)
    if "settings=open" in after and not settings_ok:  # engrenagem: abriu a janela de Ajustes; passa por todas as seções
        settings_ok = True; time.sleep(0.8)
        for k in range(10): click(20 + 100, 600 + 74 + 17 + k * 38)
        if app.poll() is not None: fails.append("a janela de Ajustes derrubou o app"); break
        subprocess.run(["import", "-window", "root", "-crop", "760x560+20+600", "/tmp/clk_ajustes.png"], env=env)
        key("Escape", "Ajustes do Kon"); time.sleep(0.5); click(600, 20); time.sleep(0.8)
    elif "settings=open" in after:  # mesma engrenagem de novo: a ilha fica fechada, sem reabrir por cima dos Ajustes
        time.sleep(0.6)
        if not [l for l in open("/tmp/kon-clicks.log").read().splitlines() if l.startswith("view=")][-1].startswith("view=Compact"): fails.append("a ilha reabriu por cima dos Ajustes")
        key("Escape", "Ajustes do Kon"); time.sleep(0.5); click(600, 20); time.sleep(0.8)
    if "Ask" in after:
        shot("perguntar"); key("Escape"); time.sleep(0.4); click(600, 20); time.sleep(0.6)
# lembrete falado: pede pelo Perguntar e espera o cartão aparecer sozinho
click(900, 252); time.sleep(0.6)
w = subprocess.run(["xdotool", "search", "--name", "KonNativo"], env=env, capture_output=True, text=True).stdout.split()
if w: x("windowfocus", w[0]); time.sleep(0.2)
x("type", "--delay", "25", "me lembra daqui a 3 seg de testar o Kon"); x("key", "Return"); time.sleep(0.8)
shot("lembrete_combinado"); key("Escape"); time.sleep(4)
shot("lembrete_cartao")
logtxt = open("/tmp/kon-clicks.log").read()
if "view=Remind" not in logtxt: fails.append("o lembrete não apareceu na hora")
else:
    click(600 + 470 // 2 - 40, 12 + 42 - 12)  # botão Ok, à direita do cartão
    time.sleep(0.8)
    views = [l for l in open("/tmp/kon-clicks.log").read().splitlines() if l.startswith("view=")]
    if not views or not views[-1].startswith("view=Compact"): fails.append("o botão Ok não fechou o lembrete")
pages = ["home"] + [p for v, p in seen if v == "Panel"]
want = ["home", "files", "clip", "music", "weather", "focus", "todo", "claude", "quick", "system", "water", "sleep", "lock"]
for w in want:
    if w not in pages: fails.append(f"a página {w} não abriu pelo clique")
if not settings_ok: fails.append("a engrenagem não abriu a janela de Ajustes")
if not any(v == "Ask" for v, _ in seen): fails.append("a busca não abriu Perguntar")
# Traduzir com chave de IA (Tab no Perguntar): o app precisa continuar respondendo
env2 = dict(env, KON_DEMO="traduzir")
app2 = subprocess.Popen([BIN], env=env2, stderr=open("/tmp/kon-tr.log", "w"), stdout=subprocess.DEVNULL); time.sleep(2.5)
app.terminate(); app.wait(); time.sleep(0.3)
w = subprocess.run(["xdotool", "search", "--name", "KonNativo"], env=env, capture_output=True, text=True).stdout.split()
if w: x("windowfocus", w[0]); time.sleep(0.2)
x("type", "--delay", "25", "bom dia"); time.sleep(3)
def cpu(pid): f = open(f"/proc/{pid}/stat").read().split(); return int(f[13]) + int(f[14])
a = cpu(app2.pid); shot("traduzir"); x("mousemove", 500, 100); time.sleep(0.4); x("mousemove", 700, 60); time.sleep(0.6)
if cpu(app2.pid) == a: fails.append("Traduzir com chave de IA travou o app")
key("Escape"); time.sleep(0.6)
if "view=Compact" not in open("/tmp/kon-tr.log").read(): fails.append("Traduzir não respondeu ao Esc (travado)")
app, alive = app2, app2.poll() is None
app.terminate(); xv.terminate()
if not alive: fails.append("o app não está mais rodando")
print("visto:", seen)
if fails: print("FALHOU:\n- " + "\n- ".join(fails)); sys.exit(1)
print("OK: todas as páginas, Ajustes, Perguntar e o lembrete funcionaram com cliques reais")
