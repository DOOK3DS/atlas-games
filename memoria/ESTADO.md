# Estado do Atlas Games

Ramo de trabalho: **`versao-0.2.0`** (garfo `RafaParise/atlas-games`; o PR vai para `DOOK3DS/atlas-games`).
Regras de quem faz o quê: `AGENTS.md`.

## Quem está trabalhando

`vez ver .` (arquivo `memoria/VEZ.json`). Regras de cada um: `AGENTS.md`.

## Feito (12/12/2026)

- 0.2.0 pronta: tudo o que estava quebrado na 0.1 foi corrigido, sem mudar a essência (Tauri, React, Axum). Lista
  completa no `CHANGELOG.md`.
- Testes: 29 do Rust (`cargo test --workspace --exclude arena-tauri`), a tela conferida com os dados de verdade
  (`testes/teste_tela.py`, 23 pontos), a janela compila para Windows (`x86_64-pc-windows-gnullvm`).
- Ligado ao ARENA: com o ARENA aberto, o Atlas usa a biblioteca e o "Jogar" dele; nunca grava nos dados dele.

## Próximo passo (e quem pode fazer)

| # | Tarefa | Quem |
|---|---|---|
| 1 | Acompanhar o PR no `DOOK3DS/atlas-games`: responder as perguntas do aluno, corrigir o que ele pedir | Claude Code (o professor decide o que entra) |
| 2 | Compilar e abrir a janela no Windows (`cd ui && npm install && npm run tauri build`) e testar: biblioteca, favoritar, jogar, configurações | Claude Code no Windows, ou o professor |
| 3 | Testar `download_core` com internet (Configurações, Emuladores, "Baixar core" do NES) | Claude Code |
| 4 | Revisar os textos da tela (`ui/src/pages/*.tsx`): português claro, sem promessa do que o programa não faz | claude-livre (só editar texto; anotar aqui o que mudou) ou Claude Duet |
| 5 | Tema claro e o idioma inglês (hoje só o tema escuro em português; ver `CHANGELOG.md`) | Claude Code, depois de o aluno aceitar a 0.2.0 |
| 6 | Explicar o projeto, achar onde algo está, rodar `estado`, `historico`, `testes` | Hermes e Qwen (`projetos.py rodar atlas ...`) |

## Sem testar

- A janela compilada e aberta (Windows e Linux): só a compilação da parte Rust foi conferida.
- `download_core` com internet.
