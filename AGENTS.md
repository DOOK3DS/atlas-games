# Como trabalhar no Atlas Games (pessoas e assistentes)

O Atlas é a janela nativa do [ARENA](https://github.com/RafaParise/arena-console): as duas partes de uma coisa só.
Vale para todo assistente (Claude Code no computador, no celular ou na nuvem, Codex, Hermes, Qwen e outros).
Antes de começar, leia este arquivo e o `memoria/ESTADO.md`.

## Um lugar só para se encontrar: o GitHub

Mais de um computador e mais de um assistente mexem aqui. O GitHub é a cópia central:

1. **Ao começar:** `git pull --ff-only`. Se recusar, os dois lados mudaram: pare e avise, não force.
2. **A vez:** `vez ver .` mostra quem está trabalhando e em quê (arquivo `memoria/VEZ.json`, que vai junto com o git).
   Antes de mexer: `vez pegar AGENTE "o que vai fazer" --partes tela,docs .` (recusa se outro está nas mesmas partes);
   no fim, `vez soltar AGENTE .`. Partes deste projeto: `rust`, `janela`, `tela`, `docs`, `testes` (`*` = tudo).
   Os limites de cada um saem de `vez limites AGENTE` (agentes: `claude`, `claude-livre`, `duet`, `univo`).
3. **Ao terminar:** escreva no `memoria/ESTADO.md` o que fez, o que ficou sem testar e o próximo passo, faça o
   commit e envie.
4. **Ramos:** o trabalho principal fica no ramo indicado no `ESTADO.md`. O Claude Duet (nuvem) trabalha num ramo
   `duet/...` e abre pull request; quem junta é o Claude do PC, depois de conferir. Nunca `git push --force`.
5. **Commit:** só os arquivos que você mudou (nunca `git add -A` nem `git add .`: outro pode estar no meio de um
   trabalho). Mensagem em português, dizendo o que mudou e por quê.

## O que cada um pode fazer

| Quem | Pode | Não pode |
|---|---|---|
| Claude Code no PC (ou no celular pelo `/remote-control`, que é a mesma sessão) | Tudo o que está abaixo, testar e enviar ao GitHub | Abrir PR no repositório do aluno ou publicar versão sem o professor pedir |
| Claude Duet (nuvem) | Código, testes e textos num ramo `duet/...`, com pull request | Push no ramo de trabalho, mexer no PR do aluno |
| claude-livre (`continuar-projeto --esperar` ou o `revezamento-claude`, quando o limite do Claude acaba) | Ler e editar arquivos de texto; anotar no `ESTADO.md` o que fez e o que ficou sem testar | Shell, testes, git, apagar arquivo |
| Hermes (PC), pelo `projetos.py` | Ler, buscar, rodar os comandos liberados (`estado`, `historico`, `testes`); editar só na cópia de trabalho dele, que o Claude revisa antes de entrar | Commit, push, mexer nesta pasta direto |
| Qwen (celular) | Ler pelos mapas e responder; mudança vira pedido para o Claude | Editar, commit, push |
| Todos | | Pôr ROM, BIOS, save, banco, senha, token ou e-mail no repositório (ele é público) |

## Regras do projeto

- Português do Brasil em tudo: comentários, mensagens da tela, commits.
- Só `127.0.0.1`: nenhum site e nenhum outro computador mexe na biblioteca (sem CORS, `Host` conferido).
- Na pasta do ARENA, o Atlas grava só em `dados/atlas/`. Nunca apagar jogo, BIOS ou save.
- Mudança na tela: `ui/src/stores/useStore.ts` tem os mesmos formatos do Rust (`crates/arena-core`). Mudou um, mude o outro.
- Antes do commit: `cargo test --workspace --exclude arena-tauri` e, em `ui/`, `npx tsc --noEmit`.
  A tela com os dados de verdade: `python3 testes/teste_tela.py` (precisa do ARENA ao lado, para o navegador sem janela).
