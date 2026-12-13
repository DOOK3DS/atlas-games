# Atlas Games

Lançador de jogos retrô em Rust, com janela nativa (Tauri 2) e tela em React. Feito por **DOOK3DS** a partir do
[ARENA](https://github.com/RafaParise/arena-console), e agora parte dele: o ARENA é a base (servidor, testes,
versão da sala de aula) e o Atlas é a janela nativa e as ideias novas de tela. As duas partes conversam: com o
ARENA aberto no mesmo computador, o Atlas usa a biblioteca e o "Jogar" dele.

O que mudou na 0.2.0, e por quê: [`CHANGELOG.md`](CHANGELOG.md).

## As partes

| Pasta | O que faz |
|---|---|
| `crates/arena-core` | Catálogo dos 30 consoles (`consoles.json`), configuração, banco (favoritos, perfis, sessões), erros com nome |
| `crates/arena-games` | Acha os jogos em qualquer arrumação de pastas, identifica pelo cabeçalho, organiza sem sobrescrever |
| `crates/arena-emulator` | Abre o RetroArch (ou PCSX2, Dolphin, RPCS3, Xenia, xemu, Ryujinx), BIOS por MD5, shaders por nota |
| `crates/arena-hardware` | Lê o computador e dá a nota de 1 a 5 que escolhe o perfil de vídeo |
| `crates/arena-network` | Código de sala da rede local (7 letras), STUN e o servidor de partidas (`arena relay`) |
| `crates/arena-web` | Os serviços (os mesmos para a janela e para o HTTP), a ponte com o ARENA e o servidor em `127.0.0.1:8778` |
| `crates/arena-cli` | `arena` (servidor), `arena jogos`, `arena jogar ID`, `arena relay`, `arena nat` |
| `crates/arena-platform` | O que muda entre Windows e Linux |
| `src-tauri` | A janela: os comandos que a tela chama |
| `ui` | A tela (React, TypeScript, Tailwind, zustand) |

## Compilar

- Servidor e linha de comando: `compilar.bat` (ou `cargo build --release -p arena-cli`).
- Janela: com o Node.js, `cd ui`, `npm install` e `npm run tauri build`.
- Testes: `cargo test --workspace --exclude arena-tauri` e, na tela, `npx tsc --noEmit`.
- A tela com os dados de verdade, num navegador sem janela: `python3 testes/teste_tela.py` (com o ARENA ao lado).
- Para quem trabalha aqui (pessoas e assistentes): [`AGENTS.md`](AGENTS.md) e [`memoria/ESTADO.md`](memoria/ESTADO.md).

## Regras que valem nas duas partes

- Só `127.0.0.1`: nenhum site e nenhum outro computador mexe na biblioteca.
- Nada de ROM ou BIOS no repositório. A BIOS é do console de quem a copiou.
- Na pasta do ARENA, o Atlas grava só em `dados/atlas/`.

## Histórico

### Atlas Games - Tauri 2 Native UI Integration (0.1)

#### ✅ Phase 7 & 8 Complete

##### Core Features Implemented
- **Native UI**: WebView2 (Windows) with full React/Tailwind frontend
- **Tauri 2 Integration**: Complete with all 25+ command handlers
- **HTTP API**: Maintained at 127.0.0.1:8777 for backward compatibility
- **Cross-Platform**: Windows (WebView2), Linux (WebKitGTK), macOS (WebKit)

##### Verification Results
- **Binary**: `target/release/arena-tauri.exe` (27 MB) runs standalone
- **MSI Installer**: `Arena Console_0.1.0_x64_en-US.msi` (9.56 MiB) - Windows installer
- **Window Icons**: Real icons generated (`icon.ico`, `icon.icns`, PNGs) - warning resolved
- **API Endpoints**: All working (`/api/v1/config`, `/api/v1/hardware`, `/api/v1/consoles`, etc.)
- **Frontend**: `npm run build` passes, UI components render correctly
- **Integration**: Native UI communicates with backend via Tauri commands

##### Phase 8 Polish & Deploy
- ✅ Real window icons generated from source SVG
- ✅ `tauri.conf.json` configured with `bundle.icon` array
- ✅ MSI installer created (9.56 MiB)
- ✅ Unused dependencies removed (`arena-platform`, `futures`)
- ✅ Window auto-shows after initialization (fixed `visible: false` bug)
- ⚠️ Minor warnings: `dead_code` for `hardware_detector`, `http_server`, `http_server_addr` fields and `shutdown`/`get_main_window`/`show_main_window` methods (non-blocking)

##### Known Issues
- **Code signing**: Not configured (no certificate) - MSI installer is unsigned
- **Linux/macOS**: Not tested locally (cross-platform build required)

##### Next Steps (Phase 9 - Future)
- Add WebSocket support for real-time events
- Configure code signing for Windows installer
- Test on Linux/macOS
- Remove `dead_code` warnings or utilize unused fields

O aplicativo nativo substitui com sucesso o launcher baseado em navegador, mantendo compatibilidade total com a API REST existente.
