# Mudanças do Atlas Games

## 0.2.0 (12/12/2026): revisão do professor, com tudo funcionando

O Atlas continua o mesmo: Rust em partes (`crates/`), janela Tauri 2, tela em React com Tailwind, servidor
Axum. Esta versão corrige o que foi testado e não funcionava, e liga o Atlas ao ARENA (as duas partes de uma
coisa só: o ARENA é a base, com o servidor e os testes; o Atlas é a janela nativa e as ideias novas de tela).
Cada correção tem teste (29 testes do Rust e 23 conferências da tela com os dados de verdade).

### O que não funcionava e agora funciona

| Onde | Na 0.1 | Na 0.2.0 |
|---|---|---|
| Tela x Rust | A tela esperava `name`, `platform`, `config.games`; o servidor mandava outros nomes. Com jogos na lista, as páginas ficavam em branco | Os formatos são os mesmos dos dois lados (`ui/src/stores/useStore.ts` = `crates/arena-core`) |
| Comandos | A tela chamava 6 comandos que não existiam: `add_game_path`, `create_relay_session`, `join_relay_session`, `download_core`, `remove_game`, `toggle_favorite` | Todos existem, e mais: `leave_relay_session`, `set_game_settings`, `get_library_numbers`, `test_network`, `backup_data`, `reset_settings`, `clear_database`, `install_bios` |
| Nomes dos argumentos | O Tauri 2 espera `gameId`; a tela mandava `game_id`, e favoritar falhava | `rename_all = "snake_case"` nos comandos: a tela continua com `game_id` |
| Avisos | Cada componente tinha a própria lista de avisos: o `<Toaster />` nunca recebia nada e nenhum aviso aparecia | Uma lista só para a tela toda (zustand) |
| Salvar configurações | Formato diferente apagava a configuração inteira (`unwrap_or_default`) | Configuração tipada e conferida (porta, nota de 1 a 5); se o arquivo estragar, ele é guardado como `config.json.estragado` |
| Favoritos | Só mudavam na tela (`TODO: Persist to backend`) | Gravados no banco, com os números atualizados |
| Biblioteca | Página sempre "1"; a ordem valia só para os 50 jogos da tela; `/library/snes` não filtrava | Paginação de verdade; busca, console e ordem vão juntos ao Rust |
| Números da tela inicial | Contavam os 8 jogos carregados | Contados no Rust sobre a biblioteca toda |
| Capas | Apontavam para a porta 8777 (que é a do ARENA) | `http://127.0.0.1:8778/api/v1/capa/<id>` |
| Página do jogo | As escolhas de core e shader não salvavam; recarregava a cada mudança da lista | Perfil por jogo salvo (core, tela cheia, shader); a aba BIOS mostra o que falta |
| Botão "Tela cheia" | Era ignorado | Vale para aquela vez (o perfil do jogo não muda) |
| Painel de hardware | Ficava em "Detectando..." para sempre | Lido uma vez e guardado (a leitura levava 0,23 s a cada pedido) |
| Linux | `arena-emulator` não compilava (faltava um `mut`) e só procurava `.dll` e `retroarch.exe` | Compila no Linux e no Windows; procura `.dll`, `.so` e `.dylib` |
| Núcleos | PS1, Saturn, PC Engine e WonderSwan usavam `beetle_*`; os arquivos se chamam `mednafen_*` | Nomes reais do libretro, num catálogo só (`crates/arena-core/consoles.json`, 30 consoles) |
| Identificar o jogo | Um Game Boy derrubava o programa (lia a posição 62 de um cabeçalho de 32 bytes) | Toda leitura confere o tamanho antes |
| Organizar | Jogo com o mesmo nome era **sobrescrito**; toda `.iso` virava PS1 | Nunca sobrescreve (mostra os repetidos); `.iso` só vai para um console quando o conteúdo diz qual |
| Indexar | Só achava o jogo dentro de uma pasta própria | Acha em qualquer arrumação; `.cue`, `.gdi` e `.m3u` escondem as faixas |
| NAT | `NatTraversal::new()` sempre quebrava (nome de site lido como número) | Procura o nome; lê a resposta STUN com segurança |
| Servidor de partidas | O cliente não guardava o código sorteado; mandava 20 KB num pacote UDP | O servidor sorteia o código, só apresenta os dois computadores (o jogo vai direto entre eles), no máximo 10.000 salas, 30 s de validade. Na rede local, código de 7 letras sem servidor nenhum |
| BIOS | Marcas MD5 do Saturn e do Dreamcast inventadas: a BIOS certa seria recusada | Marcas reais (as do RetroArch); BIOS de qualquer região aceita |
| Vídeo | Som `alsa` e controle `udev` (do Linux) forçados também no Windows | O Atlas não força mais esses drivers (cada sistema usa o padrão do RetroArch); as opções vão por `--appendconfig`, sem mexer no `retroarch.cfg` da pessoa |
| Segurança | Aceitava pedido de **qualquer site** (`CorsLayer::permissive`) e qualquer `Host`: uma página aberta no navegador lia os caminhos dos jogos e mudava a configuração | Só `127.0.0.1`, sem CORS, `Host` conferido. A CSP da janela não tem mais `unsafe-eval` |
| Janela | O estado era montado depois da janela aparecer ("state not managed"); a caixa de pasta travava a janela | Estado pronto antes; caixa de pasta sem segurar thread; ao fechar, solta a porta, fecha o jogo e junta o banco |
| Atualizador | Configurado com campos da versão 1 e um endereço que não existe | Tirado (volta quando houver onde publicar as versões assinadas) |

### Textos que prometiam o que o programa não faz

- "66+ consoles": são 30 (o número agora vem da lista).
- "Conexão criptografada end-to-end" e "código expira em 24 h": não existiam. A tela diz o que acontece de verdade.
- Tema claro, outros idiomas, UPnP, NAT-PMP, "pré-carregar shaders" e "resolução": opções que não mudavam nada.
  Saíram da tela; o texto diz que o tema claro e os idiomas ficam para depois.
- O link "Documentação" apontava para `github.com/atlasgames/arena`; agora é este repositório.

### Junto com o ARENA

- Com o ARENA aberto no mesmo computador (porta 8777), o Atlas mostra a biblioteca do ARENA, com os mesmos
  ids de jogo, e o "Jogar" é o do ARENA (chave em Configurações, Biblioteca). Sem o ARENA, tudo funciona sozinho.
- Na pasta do ARENA, o Atlas grava só em `dados/atlas/`: nunca toca no banco, nas BIOS ou nos saves do ARENA.
- O ARENA ganhou, vindas do Atlas: a página do jogo, a ficha do console, lista ou grade e os números na abertura
  (créditos no `CREDITOS.md` do ARENA), e o servidor nativo dele passou a usar Axum e tokio, como o Atlas.

### Para quem já usava a 0.1

- Os dados da 0.1 (`dados/arena.db`, `dados/saves`) são copiados uma vez para `dados/atlas/`, sem apagar os antigos.
- O `arena.exe` e o `dados/arena.db` saíram do repositório (o programa se compila com o `compilar.bat`; o banco é
  de cada computador). O banco publicado estava vazio. Se o seu tiver dados, o `git pull` avisa antes de mexer.
- Plugins do Tauri que a tela não usava saíram (shell, fs, store, process, http, global-shortcut, updater),
  e do npm também o `@tanstack/react-query`.

### O que ainda não foi testado

- A janela compilada e aberta no Windows (a parte do Rust compila para `x86_64-pc-windows-gnullvm`; o
  `npm run tauri build` não foi rodado). No Linux falta o WebKitGTK da máquina de teste.
- O download de núcleo (`download_core`) não foi testado com internet.

## 0.1.0

Primeira versão, do DOOK3DS: projeto em partes, janela Tauri 2, tela em React, instalador MSI. Os relatórios das
fases estão em `PHASE1_REPORT.md`, `PHASE1_REVERSE_ENGINEERING_REPORT.md` e `PHASE8_FINAL_REPORT.md`.
