# Pluma — protótipo (Fase 0)

Browser leve com foco em **PCs fracos** e **boa usabilidade**. Este repositório contém
as Trilhas 1 e 2 do projeto:

- **Trilha 1 — núcleo independente do motor (Rust)**, que será ligado ao fork do Chromium depois:
  - `crates/tab-policy` — motor de políticas de ciclo de vida das abas (congelar/dormir), adaptativo à RAM.
  - `crates/memory-probe` — medição de memória (private footprint) por árvore de processos.
  - `crates/shield` — bloqueador de anúncios, rastreadores e pop-ups (adblock-rust + regras extras + neutralizadores próprios), com exceções por site.
- **Trilha 2 — protótipo usável no Windows** (`app/`), sobre WebView2, para validar a UX e o núcleo.

> O protótipo **não é o produto final**: a interface aqui é uma webview (≈45 MB) e o bloqueio
> passa pela thread da interface. No fork, a interface será nativa e o bloqueio ficará no
> serviço de rede. Ver "Limitações".

## O que já funciona

| Área | Recurso |
|---|---|
| Interface | Padrão de mercado (Chrome/Edge): abas no topo integradas à barra de título (botões de janela próprios, arrastar/maximizar/encaixar), barra de ferramentas com voltar/avançar/recarregar, barra de endereço com sugestões (pesquisa, alternar para aba aberta, histórico), escudo do bloqueador na barra de endereço, botão de memória e menu ⋮; menus e painéis flutuam sobre uma captura da página; avisos em barra de informações que empurra a página |
| Abas | Em pílula, soltas na faixa (ativa escura com contorno); prévia ao parar o mouse: título, endereço, estado e miniatura da página, em janela nativa (`src/tab_preview.rs`). Fixadas (compactas), arrastar para reordenar, menu de contexto, fechar com botão do meio, reabrir fechada (Ctrl+Shift+T), "Nova aba" sem motor carregado (Ctrl+T) com atalhos para os sites mais visitados (nome e ícone do site, levam à página inicial; botão direito tira da lista) |
| Espaços | Espaços (workspaces) com nome e ícone, cada um com sua aba ativa; arrastar aba para outro espaço; Ctrl+Shift+1..9. Opções na criação: **contas separadas** (perfil próprio de cookies/logins, como os contêineres do Firefox) e **privado** (InPrivate: sem histórico, cookies ou sessão em disco; remover o espaço apaga tudo) |
| Tela dividida | Duas abas lado a lado (botão na barra, menu da aba ou "Abrir link em tela dividida"); a barra de endereço segue o painel com foco; a política nunca dorme o painel visível |
| Pré-visualização | Shift+clique ou "Pré-visualizar link" no menu do botão direito abre o link num painel sobre a página (mesmo perfil da aba), com "Abrir em nova aba"; Esc/clique fora fecha e libera a memória |
| Modo leitura | Ícone de livro na barra de endereço quando a página é um artigo (ou F9): texto limpo, sem scripts nem anúncios, tema do sistema, A−/A+ |
| Abas que dormiram | Ao reabrir, a foto da página (tirada quando ela saiu de vista) aparece na hora enquanto ela recarrega por trás — sem tela branca (até 20 fotos em memória) |
| Paleta | Ctrl+K: busca abas (de todos os espaços), comandos e web; Ctrl+T abre a paleta em modo "nova aba" (a aba só nasce quando há destino); Ctrl+L/F6/Alt+D edita o endereço |
| Memória | Abas em 2º plano: limites de timers + "memory target low"; congelam (`TrySuspend`) e dormem (descarte) conforme o perfil do PC; proteções (áudio, download, câmera/mic, formulário digitado, "manter acordada"); limite de abas vivas; reação à pressão de memória do sistema com carência; restauração de sessão preguiçosa; limite de processos de renderização em PCs fracos |
| Transparência | Rodapé com memória do Pluma e uso de RAM do sistema; painel "Gerenciador de memória" (Ctrl+Shift+M) com memória **medida** liberada ao dormir abas |
| Bloqueador | 10 listas de fábrica (EasyList, EasyPrivacy, uBlock Origin, AdGuard pt/es, EasyList pt, Peter Lowe) e avisos de cookies opcionais. **Rede** com substitutos inofensivos para scripts de anúncio; **neutralizadores** (`##+js`) injetados antes dos scripts da página, inclusive em iframes de players; **cosmética** por CSS, procedural (`:has-text`, `:upward`…) e espaço vazio recolhido; **pop-ups** barrados por regra e por comportamento (carona no clique, camada invisível, janela sem clique), com botão na barra de endereço para abrir ou permitir; **sites perigosos** barrados antes do pedido sair; **"Bloquear elemento"** no botão direito. Listas renovadas a cada 2 dias em segundo plano, sem nunca ficar sem bloqueio |
| Navegador padrão | Pergunta em faixa abaixo da barra (Tornar padrão / Agora não = 14 dias / Não perguntar mais) e em Configurações › Geral. Registra o Pluma em `HKCU` e abre a tela do Windows, onde a pessoa confirma (o Windows não permite fazer isso sozinho). Link clicado em outro programa abre na janela já aberta |
| Primeiro uso | Boas-vindas com os 4 conceitos (Ctrl+K, abas que dormem, bloqueador, espaços); idioma do sistema por padrão, com seletor "Idioma" no menu ⋮ (pt-BR/en) |
| Busca | 7 buscadores da web (DuckDuckGo, Google, Bing, Brave, Ecosia, Startpage, Perplexity) — um é o padrão — e pesquisa em sites (YouTube, Wikipédia, Mercado Livre), só como atalho ou escolha pontual; seletor sempre visível na barra de endereço e na Nova aba; na página de resultados a barra mostra o termo pesquisado, trocar o buscador refaz a pesquisa e Esc mostra o endereço completo; atalhos `@g`, `@yt`, `@w`…; modos `*` favoritos, `%` abas, `^` histórico (como no Firefox) |
| Favoritos | Como nos outros navegadores: barra com pastas (menus em cascata), » para o que não cabe e "Outros favoritos"; arrastar para reordenar ou pôr em pasta; estrela/Ctrl+D abre a janelinha de nome e pasta; botão direito edita, exclui e cria; importação do Firefox (cópia de segurança diária), Chrome, Edge, Brave, Opera e HTML (`src/bookmarks.rs`) |
| Abertura | Abre na tela de pesquisa (abas fixadas voltam). Se o Pluma caiu, pergunta se restaura as abas; as da vez anterior ficam em Histórico › Restaurar sessão anterior. Em Configurações › Início dá para voltar sempre de onde parou ou abrir uma página |
| Menu ⋮ | Ordem do Firefox: novas aba/janela/janela privativa, Histórico, Favoritos e Espaços (submenus no lugar), Downloads, Senhas, Extensões, Imprimir, Salvar página, Traduzir (abre o Google Tradutor), Procurar, Zoom e tela cheia, Configurações, Mais ferramentas, Ajuda, Sair |
| Senhas | `pluma://passwords`: pergunta ao entrar num site, preenche (só na mesma origem; sozinho apenas com uma conta e conexão segura), sugere senha forte no cadastro, avisa de fracas e repetidas, importa e exporta CSV. Cofre local cifrado pela conta do Windows (`passwords.dat`, DPAPI); ver, copiar e exportar pedem PIN/rosto/digital |
| Downloads | `pluma://downloads` (Ctrl+J) e botão na barra com o andamento: pausar, continuar, cancelar, mostrar na pasta, baixar de novo; programas pedem confirmação antes de abrir |
| Janelas | Ctrl+N (nova) e Ctrl+Shift+P (privativa): outro processo do Pluma sobre o **mesmo** motor (mesmos logins e cache). Favoritos, preferências, senhas e histórico são sincronizados pelos arquivos da pasta de dados; só a janela principal grava a sessão |
| Configurações | `pluma://settings`, nas seções do Firefox e com pesquisa: Início, Pesquisa, Privacidade (rastreamento, somente HTTPS, GPC, SmartScreen, limpar dados, limpar ao fechar), Senhas, Aparência (tema, zoom, barra), Downloads, Abas (memória), Acessibilidade, Idiomas, Permissões e dados de sites, Bloqueador, Favoritos, Sobre, Extensões, Atalhos |
| Extensões | Extensões descompactadas (pasta com manifest.json): carregar, ligar/desligar, remover, abrir popup/opções. Valem no espaço principal |
| Histórico | `pluma://history` (Ctrl+H): por dia, com pesquisa, remover página ou "Esquecer" o site. Local, pesquisável também na paleta e na barra de endereço; limite de 5.000 entradas |
| Outros | Busca/endereço inteligente (domínio, localhost, caminho local, busca), tema claro/escuro do sistema, tela cheia real para vídeos, favicons vindos da própria aba (a interface não acessa a rede), salvar senhas/preenchimento automático (perfil local), sessão salva de forma atômica, pt-BR/en, navegação por teclado e ARIA nas abas e menus |

## Resultados de memória

Medido nesta máquina (Ryzen 7 5700X, 16 GB, Windows 11), mesmos 10 sites ao vivo, perfis limpos, memória privada de toda a árvore de processos (2ª rodada; a 1ª deu a mesma ordem):

| Browser | Processos | Memória privada |
|---|---|---|
| **Pluma — 10 abas carregadas** | 19 | **1.225 MiB** |
| **Pluma — inativas dormindo** (estado estável da política) | 9 | **442 MiB** |
| Edge 159 | 36 | 1.919 MiB |
| Chrome 140 | 77 | 2.853 MiB |

Ressalvas: sites ao vivo variam; Chrome/Edge sem bloqueador (o bloqueio faz parte da proposta do Pluma); o Edge também dorme abas, mas só após 2 h por padrão; o Pluma usa o mesmo motor do Edge (WebView2), então a diferença vem das políticas e do bloqueio, não de um motor mais leve.

## Requisitos

- Windows 10/11 x64 com **WebView2 Runtime** (já vem no Windows 11).
- Rust (stable) com toolchain MSVC e Visual Studio Build Tools (C++).
- Node 22+ (só para os scripts de teste/benchmark).

## Baixar

O programa pronto está em [Releases](https://github.com/MuriloMFS/pluma/releases/latest): um `Pluma.exe` só, sem instalador. Os dados (sessão, histórico, senhas cifradas, preferências, listas do bloqueador) ficam em `pluma-data`, ao lado do executável (modo portátil); apagar essa pasta volta ao primeiro uso. **Nunca envie a `pluma-data` a ninguém: ela guarda os seus logins.** Como uma versão é publicada: `docs/PUBLICACAO.md`.

O código está aqui para consulta; a licença ainda não foi definida. Avisos de terceiros: `THIRD_PARTY_NOTICES.md`.

Para gerar de novo:

```powershell
cargo build --release -p pluma; Copy-Item (Join-Path (cargo metadata --format-version 1 --no-deps | ConvertFrom-Json).target_directory 'release\pluma.exe') dist\Pluma.exe -Force
```

## Compilar, testar, rodar

```powershell
cargo test --workspace
```

```powershell
cargo build --release -p pluma
```

```powershell
cargo run --release -p pluma -- https://pt.wikipedia.org
```

> O projeto precisa ficar num caminho curto (o ligador da Microsoft não aceita caminhos com mais de 260 caracteres).

Teste ponta a ponta (abre o protótipo com depuração e tempos acelerados; 18 verificações: proteção de rascunho, ciclo congelar→dormir, acordar aba, travamento e recuperação, tela dividida, pré-visualização, espaço privado, medição de memória):

```powershell
$env:PLUMA_DATA_DIR = "$env:TEMP\pluma-e2e"; $env:PLUMA_BROWSER_ARGS = "--remote-debugging-port=9222"; $env:PLUMA_POLICY_SPEED = "60"; Remove-Item -Recurse -Force $env:PLUMA_DATA_DIR -ErrorAction SilentlyContinue; Start-Process (Join-Path (cargo metadata --format-version 1 --no-deps | ConvertFrom-Json).target_directory 'debug\pluma.exe'); Start-Sleep 5; node scripts\e2e.mjs
```

Variáveis de ambiente úteis:

| Variável | Efeito |
|---|---|
| `PLUMA_DATA_DIR` | Pasta de dados (padrão: `pluma-data` ao lado do executável — modo portátil). |
| `PLUMA_POLICY_SPEED` | Divide todos os tempos da política (ex.: `60` → vê o ciclo congelar/dormir em segundos). Só para QA. |
| `PLUMA_BROWSER_ARGS` | Argumentos extras do motor (ex.: `--remote-debugging-port=9222` para testes via CDP). |
| `PLUMA_DEBUG` | Habilita DevTools e menu de contexto na interface. |

## Benchmark de memória

```powershell
cargo build --release -p pluma; cargo build --release -p memory-probe --examples
```

```powershell
.\scripts\bench.ps1 -Wait 60
```

Abre os mesmos 10 sites no Pluma, Chrome e Edge (perfis temporários isolados), mede a memória
privada da árvore de processos e grava um CSV. Sites ao vivo variam: rode 3 vezes e use a mediana.

## Estrutura

```
app/
  src/main.rs       janela Win32, laço de mensagens, inicialização
  src/browser.rs    controlador: abas ↔ webviews, política, shield, layout, sessão
  src/features.rs   parte do controlador: preferências, senhas, downloads, histórico, dados, zoom, janelas
  src/views.rs      criação/configuração das webviews e registro de eventos WebView2
  src/events.rs     fila de eventos (callbacks só enfileiram; sem reentrância)
  src/model.rs      modelo puro de abas/espaços/sessão (testado)
  src/omnibox.rs    texto digitado → URL ou busca (testado)
  src/shortcuts.rs  atalhos de teclado (testado)
  src/storage.rs    pasta de dados, sessão/JSON atômicos, carga do shield em 2º plano
  src/history.rs    histórico local pesquisável (testado)
  src/passwords.rs  cofre de senhas cifrado (testado); src/auth.rs: confirmação pelo Windows
  src/downloads.rs  lista de downloads (testado)
  ui/               interface (HTML/CSS/JS): faixa de abas, barra de ferramentas, menus, paleta e painéis
  content/inject.js script mínimo injetado nas páginas (dados digitados, classes p/ bloqueio cosmético)
  content/page.js   bloqueador dentro da página (CSS e filtros procedurais), montado por documento
  content/logins.js campos de login: preencher, oferecer contas, perceber login enviado
  content/popup-guard.js, picker.js   pop-ups de carona; "Bloquear elemento"
  src/default_browser.rs  registro como navegador padrão
crates/tab-policy   crates/memory-probe   crates/shield
scripts/bench.ps1   benchmark de memória vs Chrome/Edge
scripts/e2e.mjs     testes ponta a ponta via CDP
scripts/e2e-bookmarks.mjs  testes dos favoritos
scripts/e2e-session.mjs  testes de abertura e restauração depois de uma queda
scripts/e2e-keys.mjs     testes dos atalhos com teclas de verdade (a janela vem para a frente; usa keys.ps1)
scripts/e2e-search.mjs   testes da barra de endereço numa pesquisa (usa a internet)
scripts/e2e-downloads.mjs testes dos downloads: painel, aba fechada no meio, vários arquivos, menu e fechar a janela
scripts/e2e-links.mjs     testes de link em aba nova: botão do meio e Ctrl+clique abrem atrás
scripts/e2e-float.mjs     menus por cima da página viva e silenciar aba
scripts/e2e-crash.mjs     queda do motor: interface e abas voltam sozinhas
scripts/e2e-youtube.mjs   bloqueador no YouTube como uma pessoa usa (usa a internet; ver as opções no começo do arquivo)
scripts/e2e-disk.mjs      disco lento, duas janelas e textos vazios
scripts/e2e-usage.mjs     zoom por site, downloads, idiomas e aba com som
scripts/test-youtube-net.mjs  rede de segurança do YouTube, sem internet
scripts/simbolos.py       traduz a pilha do lentidao.log (arquivo e linha) com o .pdb da mesma versão, guardado em dist/simbolos/<versão>

Os testes abrem o Pluma com PLUMA_OFFSCREEN=1: a janela fica fora da tela, sem botão na barra de
tarefas e sem pegar o foco. A exceção é o e2e-keys, que precisa da janela na frente.
scripts/e2e-menu.mjs  testes do menu, Configurações, senhas, downloads, histórico e janelas
scripts/test-json-path.mjs  editor de JSON dos neutralizadores (formas usadas nas listas)
scripts/e2e-shield.mjs  testes do bloqueador, pop-ups e navegador padrão (servidor local, abre o próprio Pluma)
scripts/cdp.mjs     avalia JS na interface/abas (diagnóstico)
```

## Limitações conhecidas (protótipo)

1. **Interface em webview** (~45 MB): no produto final será nativa (lacuna #1/B2 do plano).
2. **Bloqueio na thread da interface** (`WebResourceRequested` para todas as requisições) adiciona
   latência por requisição; no fork, o bloqueio fica no serviço de rede.
3. **Aba que dormiu recarrega** ao voltar: a foto evita a tela branca, mas a rolagem e o estado de JS se perdem.
4. Sem favoritos próprios (abas fixadas fazem esse papel), sem tela de downloads própria (usa o diálogo
   do WebView2), sem janela privada separada (use um espaço privado), uma janela só, sem atualizador, sync ou crash reports.
5. Atalhos de teclado testados por unidade (mapeamento), não ponta a ponta automatizado.
6. Bloqueador: opções `$csp`, `$replace`, `$header` e `$removeparam`, e neutralizadores raros (`trusted-create-html` e outros poucos; `cargo run -p shield --example lists` mostra quais) ainda não são atendidos — as regras que dependem deles são ignoradas. O registro de neutralizadores por página depende de `AddScriptToExecuteOnDocumentCreated` em `NavigationStarting`.
7. Proteção contra phishing/malware vem do SmartScreen do WebView2; no fork é a lacuna #11 (Web Risk API).

## Decisões pendentes (do dono do produto)

- **Licença do projeto** (nenhuma definida ainda).
- **Mecanismo de busca padrão** (protótipo usa DuckDuckGo; impacta receita).
- Registro da marca "Pluma" (busca de anterioridade).
