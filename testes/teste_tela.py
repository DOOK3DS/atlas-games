# -*- coding: utf-8 -*-
"""Teste da tela do Atlas com os dados de verdade do Rust.

Uso (da pasta do Atlas): cargo build -p arena-cli; (cd ui && npx vite build); python3 testes/teste_tela.py
Precisa do ARENA ao lado (../arena-console, ou ARENA_PASTA): o navegador sem janela vem de testes/tela_sem_janela.py
de lá. As fotos ficam numa pasta temporária, cujo caminho aparece no fim.

Abre a tela montada (ui/dist) num navegador sem janela. As chamadas do Tauri (invoke) vao, por um repasse na
mesma origem, ao servidor HTTP do Atlas (arena-cli, os mesmos Servicos da janela), sobre uma pasta de teste com
arquivos inventados (nenhum jogo de verdade). Confere cada pagina, os botoes principais e tira fotos.
"""
import http.server
import json
import os
import shutil
import socketserver
import subprocess
import sys
import threading
import time
import urllib.request

import tempfile

ATLAS = os.path.dirname(os.path.dirname(os.path.abspath(__file__)))
DIST = os.path.join(ATLAS, "ui", "dist")
ALVO = os.environ.get("CARGO_TARGET_DIR") or os.path.join(ATLAS, "target")
CLI = os.path.join(ALVO, "debug", "arena" + (".exe" if os.name == "nt" else ""))
TEMPORARIA = tempfile.mkdtemp(prefix="atlas-tela-")
PASTA = os.path.join(TEMPORARIA, "pasta")  # jogos inventados: nenhum jogo de verdade
FOTOS = os.path.join(TEMPORARIA, "fotos")
ARENA = os.environ.get("ARENA_PASTA") or os.path.join(os.path.dirname(ATLAS), "arena-console")
sys.path.insert(0, os.path.join(ARENA, "testes"))
from tela_sem_janela import Navegador  # noqa: E402

PORTA_TELA, PORTA_ATLAS = 8931, 8778
problemas = []


def conferir(nome, ok, detalhe=""):
    print(("OK   " if ok else "FALHA"), nome, detalhe if not ok else "")
    if not ok:
        problemas.append(f"{nome}: {detalhe}")


def montar_pasta():
    shutil.rmtree(PASTA, ignore_errors=True)
    for i in range(1, 56):
        caminho = os.path.join(PASTA, "jogos", "nes", f"Teste {i:02d} (Brasil).nes")
        os.makedirs(os.path.dirname(caminho), exist_ok=True)
        with open(caminho, "wb") as f:
            f.write(b"NES\x1a" + bytes(16))
    for console, nome, ext in [("snes", "Corrida Teste (USA)", "sfc"), ("gba", "Aventura Teste (Europe)", "gba"),
                               ("genesis", "Plataforma Teste (Japan)", "md")]:
        caminho = os.path.join(PASTA, "jogos", console, f"{nome}.{ext}")
        os.makedirs(os.path.dirname(caminho), exist_ok=True)
        with open(caminho, "wb") as f:
            f.write(bytes(64))
    # Uma capa (PNG de 1 ponto) ao lado do jogo.
    png = bytes.fromhex("89504e470d0a1a0a0000000d4948445200000001000000010806000000"
                        "1f15c4890000000d49444154789c6360f8cfc0000003010100c9fe92ef0000000049454e44ae426082")
    with open(os.path.join(PASTA, "jogos", "snes", "Corrida Teste (USA).png"), "wb") as f:
        f.write(png)


class Repasse(http.server.SimpleHTTPRequestHandler):
    """Serve a tela e repassa /api/v1 ao Atlas (mesma origem: o Atlas nao tem CORS, de proposito)."""

    def __init__(self, *a, **k):
        super().__init__(*a, directory=DIST, **k)

    def log_message(self, *a):
        pass

    def _repassar(self, metodo):
        corpo = self.rfile.read(int(self.headers.get("Content-Length") or 0)) if metodo == "POST" else None
        pedido = urllib.request.Request(f"http://127.0.0.1:{PORTA_ATLAS}{self.path}", data=corpo, method=metodo,
                                        headers={"Content-Type": "application/json"})
        try:
            with urllib.request.urlopen(pedido, timeout=10) as r:
                status, dados, tipo = r.status, r.read(), r.headers.get("Content-Type", "application/json")
        except urllib.error.HTTPError as e:
            status, dados, tipo = e.code, e.read(), "application/json"
        self.send_response(status)
        self.send_header("Content-Type", tipo)
        self.send_header("Content-Length", str(len(dados)))
        self.end_headers()
        self.wfile.write(dados)

    def do_GET(self):
        if self.path.startswith("/api/v1/"):
            return self._repassar("GET")
        if not os.path.exists(os.path.join(DIST, self.path.lstrip("/").split("?")[0])) or self.path == "/":
            self.path = "/index.html"  # rotas da tela (/library, /game/...)
        return super().do_GET()

    def do_POST(self):
        return self._repassar("POST")


# O invoke do Tauri, trocado por chamadas ao servidor do Atlas. Cada comando usa a mesma funcao dos Servicos.
PONTE = r"""
(() => {
  const erros = [];
  window.__erros = erros;
  const q = o => new URLSearchParams(Object.entries(o || {}).filter(([, v]) => v !== undefined && v !== null && v !== '')).toString();
  const get = async u => { const r = await fetch(u); const j = await r.json(); if (!r.ok) throw j.erro || JSON.stringify(j); return j; };
  const post = async (u, b) => { const r = await fetch(u, { method: 'POST', headers: { 'Content-Type': 'application/json' }, body: JSON.stringify(b || {}) }); const j = await r.json(); if (!r.ok) throw j.erro || JSON.stringify(j); return j; };
  const comandos = {
    get_games: a => get('/api/v1/jogos?' + q(a)),
    get_library_numbers: () => get('/api/v1/jogos/numeros'),
    get_recent_games: () => get('/api/v1/jogos/recentes'),
    get_game_details: a => get('/api/v1/jogos/' + encodeURIComponent(a.game_id)),
    toggle_favorite: async a => (await post('/api/v1/jogos/' + encodeURIComponent(a.game_id) + '/favorito')).favorite,
    get_settings: async () => ({ config: await get('/api/v1/config'), hardware: await get('/api/v1/hardware'), arena: await get('/api/v1/arena') }),
    get_hardware_info: () => get('/api/v1/hardware'),
    update_settings: a => post('/api/v1/config', a.request.config),
    get_consoles: () => get('/api/v1/consoles'),
    get_available_cores: () => get('/api/v1/cores'),
    scan_games: async () => (await post('/api/v1/escanear')).total,
    get_relay_session: async () => null,
    is_fullscreen: async () => false,
  };
  window.__chamadas = [];
  window.__TAURI_INTERNALS__ = {
    transformCallback: () => 0,
    invoke: async (cmd, args) => {
      window.__chamadas.push(cmd);
      const f = comandos[cmd];
      if (!f) { erros.push('comando sem ponte no teste: ' + cmd); throw 'sem ponte: ' + cmd; }
      try { return await f(args || {}); } catch (e) { erros.push(cmd + ': ' + e); throw e; }
    },
  };
  window.addEventListener('error', e => erros.push('erro: ' + e.message));
  window.addEventListener('unhandledrejection', e => erros.push('promessa: ' + (e.reason && e.reason.message || e.reason)));
})();
"""


def main():
    montar_pasta()
    os.makedirs(FOTOS, exist_ok=True)
    env = dict(os.environ, ATLAS_PASTA=PASTA, ARENA_PORTA="1")  # ARENA_PORTA=1: nenhum ARENA ao lado
    atlas = subprocess.Popen([CLI], env=env, stdout=subprocess.DEVNULL, stderr=subprocess.DEVNULL)
    socketserver.TCPServer.allow_reuse_address = True
    tela = socketserver.ThreadingTCPServer(("127.0.0.1", PORTA_TELA), Repasse)
    threading.Thread(target=tela.serve_forever, daemon=True).start()
    try:
        for _ in range(50):
            try:
                urllib.request.urlopen(f"http://127.0.0.1:{PORTA_ATLAS}/api/v1/jogos/numeros", timeout=1)
                break
            except OSError:
                time.sleep(0.2)
        base = f"http://127.0.0.1:{PORTA_TELA}"
        with Navegador() as nav:
            nav.antes_de_cada_pagina(PONTE)
            txt = lambda: nav.avaliar("document.body.innerText")
            todos_os_erros = []
            abrir_original = nav.abrir

            def abrir(url, **k):
                # Antes de trocar de pagina, guarda os erros da anterior.
                try:
                    todos_os_erros.extend(nav.avaliar("window.__erros || []") or [])
                except Exception:
                    pass
                return abrir_original(url, **k)
            nav.abrir = abrir

            nav.abrir(base + "/home", espera=3)
            t = txt()
            conferir("inicio: numeros da biblioteca toda (58 jogos, 4 consoles)", "58" in t and "Jogos na biblioteca" in t, t[:300])
            conferir("inicio: sem a promessa de 66+ consoles", "66+" not in t)
            conferir("inicio: 30 consoles", "30 Consoles" in t, t[:400])
            nav.foto(os.path.join(FOTOS, "1-inicio.png"))

            nav.abrir(base + "/library", espera=3)
            t = txt()
            conferir("biblioteca: total certo", "58 jogo(s) na biblioteca" in t, t[:200])
            conferir("biblioteca: paginas", "Página 1 de 2" in t, t[-300:])
            n_cartoes = nav.avaliar("document.querySelectorAll('[role=listitem]').length")
            conferir("biblioteca: 50 cartoes na pagina 1", n_cartoes == 50, str(n_cartoes))
            capa = nav.avaliar("[...document.images].map(i => i.src + ' ' + i.naturalWidth).join('|')")
            conferir("biblioteca: a capa vem da 8778 e carrega", "8778/api/v1/capa/" in capa and " 1" in capa, capa)
            nav.avaliar("[...document.querySelectorAll('button')].find(b => b.textContent.trim() === 'Próxima').click()")
            nav.esperar(1.5)
            t = txt()
            conferir("biblioteca: pagina 2 abre com os 8 restantes", "Página 2 de 2" in t and
                     nav.avaliar("document.querySelectorAll('[role=listitem]').length") == 8, t[-200:])
            nav.foto(os.path.join(FOTOS, "2-biblioteca.png"))

            nav.abrir(base + "/library/snes", espera=3)
            t = txt()
            conferir("console pelo endereco: so o SNES", "1 jogo(s) para SNES" in t, t[:200])

            nav.abrir(base + "/library", espera=3)
            nav.avaliar("document.querySelector('[role=listitem] button[aria-label*=favoritos]').click()")
            nav.esperar(1.5)
            t = txt()
            conferir("favoritar: o aviso aparece (Toaster)", "Adicionado aos favoritos" in t, t[-300:])
            numeros = json.loads(urllib.request.urlopen(f"http://127.0.0.1:{PORTA_ATLAS}/api/v1/jogos/numeros").read())
            conferir("favoritar: gravado no banco do Atlas", numeros.get("favorites") == 1, str(numeros))

            primeiro = json.loads(urllib.request.urlopen(f"http://127.0.0.1:{PORTA_ATLAS}/api/v1/jogos?search=Corrida").read())["games"][0]
            nav.abrir(base + "/game/" + primeiro["id"], espera=3)
            t = txt()
            conferir("pagina do jogo abre", "Corrida Teste" in t and "Jogar" in t, t[:300])
            nav.avaliar("[...document.querySelectorAll('[role=tab]')].find(b => b.textContent.includes('BIOS')).click()")
            nav.esperar(0.5)
            conferir("pagina do jogo: aba BIOS", "Este console não precisa de BIOS" in txt() or "BIOS do console" in txt())
            nav.avaliar("[...document.querySelectorAll('[role=tab]')].find(b => b.textContent.includes('Configurações')).click()")
            nav.esperar(0.5)
            opcoes = nav.avaliar("[...document.querySelectorAll('select option')].map(o => o.textContent).join('|')")
            # So os filtros com arquivo no RetroArch (a pasta de teste nao tem RetroArch: sobram os dois sem arquivo).
            detalhes = json.loads(urllib.request.urlopen(f"http://127.0.0.1:{PORTA_ATLAS}/api/v1/jogos/" + primeiro["id"]).read())
            conferir("pagina do jogo: shaders do Rust", all(s["nome"] in opcoes for s in detalhes["shaders"]) and "CRT Royale" not in opcoes, opcoes)
            nav.foto(os.path.join(FOTOS, "3-jogo.png"))

            nav.abrir(base + "/settings", espera=3)
            t = txt()
            conferir("configuracoes abrem", "Pastas da Biblioteca" in t, t[:300])
            conferir("configuracoes: chave do ARENA", "usar a biblioteca e o Jogar do ARENA" in t)
            nav.avaliar("[...document.querySelectorAll('button')].find(b => b.textContent.includes('Emuladores')).click()")
            nav.esperar(0.8)
            nucleos = nav.avaliar("[...document.querySelectorAll('select option')].map(o => o.value).join('|')")
            conferir("configuracoes: cores de verdade do libretro", "snes9x" in nucleos and "mednafen_saturn" in nucleos, nucleos[:300])
            # Salvar sem mexer: a configuracao tem que continuar igual (na 0.1 salvar apagava tudo).
            antes = urllib.request.urlopen(f"http://127.0.0.1:{PORTA_ATLAS}/api/v1/config").read()
            nav.avaliar("[...document.querySelectorAll('button')].find(b => b.textContent.includes('Salvar alterações')).click()")
            nav.esperar(1.5)
            depois = urllib.request.urlopen(f"http://127.0.0.1:{PORTA_ATLAS}/api/v1/config").read()
            conferir("salvar: a configuracao continua inteira", json.loads(antes) == json.loads(depois), depois[:200])
            conferir("salvar: aviso aparece", "Configurações salvas" in txt(), txt()[-200:])
            nav.foto(os.path.join(FOTOS, "4-configuracoes.png"))

            nav.abrir(base + "/netplay", espera=3)
            t = txt()
            conferir("rede: sem promessa de criptografia", "criptografada" not in t.replace("não é criptografado", ""), t)
            conferir("rede: lista de jogos para hospedar", nav.avaliar("document.querySelectorAll('select option').length") > 50)
            nav.avaliar("[...document.querySelectorAll('[role=tab]')].find(b => b.textContent.includes('Entrar')).click()")
            nav.esperar(0.5)
            conferir("rede: entrar pede o jogo", "Jogo (o mesmo de quem hospeda)" in txt())
            nav.foto(os.path.join(FOTOS, "5-rede.png"))

            nav.abrir(base + "/library", largura=412, altura=915, espera=3)
            nav.foto(os.path.join(FOTOS, "6-estreita.png"))
            todos_os_erros.extend(nav.avaliar("window.__erros || []") or [])
            conferir("sem erro de JavaScript em nenhuma pagina", not todos_os_erros, str(todos_os_erros))
    finally:
        tela.shutdown()
        atlas.terminate()
        atlas.wait(5)
    shutil.rmtree(PASTA, ignore_errors=True)
    print("\n" + ("TUDO CERTO" if not problemas else f"{len(problemas)} PROBLEMA(S)") + f"  (fotos em {FOTOS})")
    return 1 if problemas else 0


if __name__ == "__main__":
    sys.exit(main())
