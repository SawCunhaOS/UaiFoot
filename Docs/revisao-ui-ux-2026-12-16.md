# Revisão de UI/UX do `game/` (16/12/2026)

Avaliação somente leitura, feita com a skill `game-ui-ux`, para a seção 5 de `Docs/pendencias.md` (inclusive o item 6, pedidos de 16/12/2026). Nenhum código foi alterado.

**Como foi feita.** O binário `game/target/debug/uaifoot-game` (build de 16/12, 08:13) rodou pelo roteiro `UAIFOOT_SCRIPT`, com `XDG_DATA_HOME` numa pasta temporária para não tocar nos saves reais. Foram tiradas screenshots em 1900×1000, 1000×620 e 360×640: título, assistente, Propostas, Início, "+1 dia", Avançar, pré-jogo, ao vivo, Caixa, Elenco, Tática, Competições e Calendário. Elas ficaram em `game/target/shots/` (descartáveis). Depois o código foi lido: `game/src/ui.rs`, `main.rs`, `screens.rs`, `screens/*.rs` e `audio.rs`, além do protótipo `Docs/prototipo-final-uaifoot.html`.

**Para reproduzir:**

```bash
XDG_DATA_HOME=/tmp/uf UAIFOOT_SIZE=1900x1000 UAIFOOT_SCRIPT="w:3 k:Enter w:1 L k:Enter k:Enter k:Enter k:Enter w:3 K w:3 k:H w:2 s:hub k:Space w:0.3 s:avanco q" cargo run --manifest-path game/Cargo.toml
```

**O que já está bom e deve ficar:**

- Há um mecanismo único de retorno: `Game::done`/`ok`/`fail` (`main.rs:771-785`), e quase toda ação já gera toast.
- O erro fica na tela até ser fechado.
- Toda ação frequente tem atalho, e o atalho aparece no próprio botão.
- O botão Avançar muda de rótulo conforme o contexto ("Avançar", "Apito inicial", "Ir para o jogo").
- O clube do usuário aparece destacado nas tabelas.
- As cores das zonas aparecem na classificação.
- Existe o tema claro, o tamanho de fonte e a redução de movimento.
- No celular há a barra inferior.
- O "Renovar" já está na linha do Elenco (2 cliques).

---

## 1. Os achados, por impacto

Legenda de impacto: **A** atrapalha toda sessão ou esconde informação; **M** atrito frequente; **B** acabamento.

### 1.1 Ritmo do avanço (pedido 6: "modal de mudança de dia mais lento")

| # | Imp | Tela | Onde | Problema | Impacto no jogador | Correção |
|---|---|---|---|---|---|---|
| R1 | A | Modal "Avançando…" | `main.rs:2056-2098` (`advance_days` → `advance_frame` com orçamento de 12 ms), `main.rs:534` (`ADV_LINGER = 1.2`) | O avanço roda quantos dias couberem em 12 ms **por quadro**. Medido: com Espaço em 02/01, o jogo estava no pré-jogo de 11/01 em menos de 0,3 s. O modal nem chega a aparecer, só pisca. Ele fica 1,2 s depois de parar. | Os resultados, as lesões e as propostas dos dias intermediários passam sem que o jogador veja. O modal "Avançando…" vira um flash e o mundo vivo não aparece. | Trocar o orçamento de tempo por um **relógio por dia**, descrito na seção 2. Manter o modo "instantâneo" (o orçamento de hoje) para os testes de `jornadas.rs:101` e para quem escolher. |
| R2 | M | "+1 dia" | `main.rs:815-833` (`open_advance`/`advance_stopped`), `screens.rs:1244-1260` | Um único dia abre o modal com o título "Avanço parado" e um fundo que captura cliques (`Action::Dismiss`). O primeiro clique nos 1,2 s seguintes é "comido" pelo fundo. | É confuso: "parado" depois de um passo pedido. Além disso, um clique se perde. | No "+1 dia", mostrar o resumo do dia num toast (ou num cartão no topo do Início), sem modal. |
| R3 | M | Modal | `screens.rs:1264` (`width: px(600)`) | A largura é fixa. Em 360×640 o modal encosta nas bordas da tela. | Fica feio no celular, e o texto encosta na borda. | Usar `width: 100%`, `max_width: 600` e uma margem de 12 px. |
| R4 | B | Modal | `screens.rs:1245` (`SHOWN = 6`) | A lista de dias só aparece de uma vez: não há data grande, progresso até o jogo nem entrada animada. | O jogador não sente a passagem dos dias. | Mostrar a data em destaque, uma barra "faltam N dias para o próximo jogo" e cada dia novo entrando por cima (com fade de 150 ms, ou sem animação com movimento reduzido). |

### 1.2 Escala e adaptação (pedido 6: "layout que se adapta, não só escala")

| # | Imp | Tela | Onde | Problema | Impacto | Correção |
|---|---|---|---|---|---|---|
| E1 | A | Todas | `main.rs:2318-2349` (`DESIGN = 1366×800`, `s = min(w/1366, h/800).clamp(0.917, 4.0)`) | A escala cresce sem limite com a janela. Em 1900×1000 o fator é **1,25**: o corpo do texto vai de 17 a 21 px e uma linha do Elenco a ~59 px. Só cabem 10 dos 23 jogadores. Em 2560×1440 o fator seria 1,8. | Em tela grande se vê **menos** informação, quando deveria ser mais. É o contrário da densidade do Brasfoot. | Limitar o `UiScale` a no máximo **1,10**. A largura extra vira conteúdo: em 1900×1000 sobram ~1727×909 px lógicos. Veja a seção 3. |
| E2 | A | Todas | `ui.rs:184-201` (label 15, body 17, heading 26), `ui.rs:286-288` (padding do card 18), `ui.rs:236-240` (padding do botão 18×11) | Os tamanhos base são ~25 % maiores que os do protótipo, que usa 12-14 px no corpo e 11,5 px nos controles da partida. | Há pouca densidade em qualquer tamanho de tela. | Usar tokens de densidade: label 13, body 14, strong 14, heading 22, overline 11, padding do card 14, botão 14×8, chip 8×5. `font_pct` continua como multiplicador. |
| E3 | A | Casca (todas) | `screens.rs:672-690` (barra lateral com `width: px(220)` e `flex_shrink` padrão 1) | A **largura da barra lateral muda de tela para tela**. Em 1900×1000 ela mede 275 px no Início, 250 na Caixa e 240 em Competições. Os itens quebram linha ("Caixa de / entrada", "Treinos & / Base"). | O menu "pula" a cada navegação, e o jogador perde a referência espacial. | Pôr `flex_shrink: 0.0` e `min_width` igual à largura na barra lateral. |
| E4 | A | Casca | `screens.rs:666-930` (a barra lateral não rola; "Salvar e sair" fica em `:924`) | Em 1900×1000, "Configurações" aparece cortado e "Salvar e sair" fica **fora da tela**. Com a escala de E1, a altura lógica é só de 800 px. | O jogador não acha como sair. | Dar `overflow: scroll_y` à barra lateral e levar "Salvar e sair" para o rodapé fixo da barra. E1 já resolve a maior parte. |
| E5 | M | Ao vivo, 1000×620 | `screens.rs:5717-5740` (narração) | A narração vaza do cartão e invade o "Rodada". A última linha passa por cima da borda e a Rodada fica cortada. | A leitura da partida fica confusa. | Dar à narração `overflow: clip` (ou rolagem) e `max_height`, e deixar a Rodada em aba ou rolagem própria no arranjo compacto. |
| E6 | A | Ao vivo, 360×640 | `screens.rs:5786` e seguintes | Os botões de postura e de formação ficam **por cima do campo** e o placar sai cortado à direita. Já está registrado na pendência P1. | No celular a partida ao vivo não dá para jogar. | No celular: placar numa linha com o tempo, o campo e depois os controles em faixa rolável na horizontal, e as estatísticas e a narração em abas. |
| E7 | M | Pré-jogo e listas, 360×640 | `ui.rs:298-314` (`row()` quebra linha sempre que `PHONE`) | Toda linha quebra no celular, inclusive a de jogador: a etiqueta "GOL" fica numa linha e o nome na de baixo. | As listas ficam com altura irregular e difíceis de ler. | Fazer a quebra opcional (`row_wrap()`), sem quebra nas linhas de tabela e de jogador. |
| E8 | B | Início, 360×640 | `next_match_card` (`screens.rs:2800` e seguintes) | Os escudos ficam empilhados um sobre o outro, com o "vs" solto à direita. | O cartão principal fica com o dobro da altura. | Manter os escudos numa linha, em tamanho menor (40 px). |
| E9 | B | Assistente | `screens.rs:1831-1836` | O `pack_id` (hash de 64 caracteres) vaza pela borda direita do cartão. | Fica com cara de bug. | Mostrar nome e versão, e o hash cortado com "…" e por inteiro numa dica. |

### 1.3 Rolagem (pedido 6: "rolagem visível")

| # | Imp | Tela | Onde | Problema | Impacto | Correção |
|---|---|---|---|---|---|---|
| S1 | A | Todas as que transbordam: Início (feed cortado), Elenco (10 de 23), Caixa, Competições, Calendário | `screens.rs:425-436` (área com `Overflow::scroll_y` sem barra) | Não há barra de rolagem nem degradê. O conteúdo é cortado rente ao rodapé, no meio de uma linha. | O jogador acha que a tela acabou: o Elenco parece ter 10 jogadores e o feed, 5 itens. | Uma barra fina (6 px, polegar `BORDER` e `MUTED` no hover) **e** um degradê de 24 px na borda que ainda tem conteúdo. Bevy 0.20 tem `bevy_ui_widgets::Scrollbar`/`scrollarea`, mas a feature `bevy_ui_widgets` não está ligada em `game/Cargo.toml:26-40`. Outra opção é desenhar o polegar a partir de `ComputedNode::content_size()`, que já é lido em `main.rs:1914`. O degradê sai de `BackgroundGradient` (`bevy_ui/src/gradients.rs`). |
| S2 | M | Telas com duas áreas roláveis (busca sobre a tela, ao vivo, Tática) | `main.rs:1890-1918` (`wheel`) | Um único `game.scroll` é aplicado a **todas** as entidades `Scrollable` de uma vez, sem olhar onde está o ponteiro. | Rolar a lista da busca rola também a tela de trás, e a posição de uma lista "vaza" para a outra. | Rolar só o `Scrollable` sob o ponteiro (`HoverMap`), com a posição em cada `ScrollPosition`. O `game.scroll` fica só para a área principal. |
| S3 | B | Tabelas longas | Elenco, Competições | O título das colunas rola junto com as linhas. | Na linha 15 já não se sabe qual coluna é qual. | Deixar o cabeçalho da tabela fora da área rolável. |

### 1.4 Retorno de cada ação e clicáveis

| # | Imp | Tela | Onde | Problema | Impacto | Correção |
|---|---|---|---|---|---|---|
| F1 | A | Caixa | `screens.rs:3082-3134` | As propostas de patrocínio aparecem, mas as abas dizem "Todas (0) / Pendentes (0)" e no fim da tela aparece "Nada por aqui ainda." | É uma contradição, e o contador da barra lateral não avisa das propostas. | Contar as propostas de patrocínio nas abas e no selo da barra, e só mostrar o estado vazio quando não houver nada. |
| F2 | A | Elenco | `screens.rs:4050` com `ui.rs:262-266` | Num botão de um caractere que não é letra, o código troca para `fonts.mono`. A Noto Sans Mono não tem "⋯" (U+22EF), então a coluna Mercado mostra um **retângulo vazio** em todas as linhas. | O botão fica sem significado. | Escolher a fonte pelo glifo (setas na mono, símbolos na Symbols 2) ou, melhor, trocar por ícone (seção 1.7). |
| F3 | M | Todas | Não há `CursorIcon` em nenhum lugar de `game/src` | O cursor nunca vira mãozinha. | Não dá para saber o que é clicável. Os nomes de clube e de jogador em negrito parecem texto. | Pôr `CursorIcon::System(SystemCursorIcon::Pointer)` na janela quando `Hovered` cair em uma entidade com `Action` (`bevy_window/src/cursor`). |
| F4 | M | Todas | `ui.rs:128-133` (`BtnStyle` só com `idle` e `hover`), `ui.rs:460-464` | Não há estado de pressionado, e o hover só muda a cor de fundo. | O clique não dá retorno imediato. O resultado só aparece depois da reconstrução da tela. | Acrescentar `pressed` (fundo mais escuro e 1 px de deslocamento), como o `:active` do protótipo. Com movimento reduzido, só a cor. |
| F5 | M | Tabelas, ficha, feed | `browse.rs:332-355` (`link`/`small_link`), `screens.rs:3520-3533` | Os links ficam iguais ao texto em repouso e só ganham fundo no hover. | Nada indica que dá para clicar: falta "parecer clicável". | Em repouso, cor `INFO` ou sublinhado de 1 px. No hover, o fundo de hoje mais o cursor. |
| F6 | M | Toast | `screens.rs:122-149` (toast com `GlobalZIndex(10)` e `Action::Dismiss`), `main.rs:931-940` | (a) O toast fica **embaixo** do modal de avanço (`GlobalZIndex(15)`). (b) Clicar no toast dispara `Dismiss`, que também fecha diálogos e **para o avanço**. | O toast some atrás do modal, e um clique no aviso cancela outra coisa. | Dar ao toast um z acima de tudo e uma ação própria (`CloseToast`). |
| F7 | M | Ações com efeito adiado (camisa, mercado, treino, curso) | `main.rs:1362-1365`, `mercado.rs:426-434` | O toast diz "vale a partir do próximo dia", mas a linha só às vezes mostra o estado pendente. | O jogador repete a ação ou acha que não funcionou. | Toda linha com um pedido na fila mostra a etiqueta "na fila: amanhã", como o mercado já faz. |
| F8 | M | Elenco | `mercado.rs:390-406` (`renovar_chip`) | O chip "Renovar" envia o pedido com o salário exigido **sem mostrar o valor e sem confirmação**. É uma ação cara. | Gasto de folha às cegas. Contraria a regra "ações caras pedem confirmação" (seção 5, item 2). | Chip "Renovar · R$ 11,0 mil/mês", e no clique uma confirmação em linha com salário, anos e o impacto na folha (Confirmar/Cancelar). A ficha já mostra o valor (`mercado.rs:446`). |
| F9 | B | Toasts | `main.rs:1554` ("Resposta enviada."), `:1612` e seguintes ("Substituição feita.") | As mensagens são genéricas. | O jogador não confirma *o que* aconteceu. | Nomear o objeto: "Patrocínio Pequi Telecom aceito: R$ 40 mil/mês por 24 meses", "Saiu Dassu, entrou Velres". |
| F10 | B | Início, feed | `hub` (`screens.rs:2618` e seguintes) | Há quatro linhas iguais de "Marca faz proposta ao Grêmio Bagadal." | É ruído, e o feed ocupa espaço à toa. | Agrupar eventos iguais do mesmo dia ("4 propostas de patrocínio → Caixa"). |
| F11 | B | Diálogos | Já está na pendência (NFR-5) | Com diálogo aberto, o foco do teclado ainda passa pelos botões de trás. | O teclado e o controle se perdem. | Prender o foco no modal (a skill pede: foco ao abrir, foco preso, foco devolvido ao fechar). |

### 1.5 Telas "chapadas" (pedido 6)

| # | Imp | Tela | Onde | Problema | Impacto | Correção |
|---|---|---|---|---|---|---|
| H1 | M | Todas | `ui.rs:283-296` (`card()`: `SURFACE` com borda de 1 px e sem sombra), paleta em `ui.rs:24-37` | Há só um nível de elevação, e o fundo (#0F1512) é quase igual ao cartão (#17201B). Não há `BoxShadow`, embora o protótipo use `--shadow: 0 12px 32px rgba(0,0,0,.45)`. | Tudo pesa o mesmo e o olho não sabe por onde começar. | Usar três níveis: tela `BG`; cartão `SURFACE` com sombra leve; destaque e modais `ELEVATED` com a sombra do protótipo (`BoxShadow` existe em `bevy_ui` 0.20). |
| H2 | M | Início | `hub` | "Próximo compromisso", "Confiança", "Sua posição" e "Feed" têm o mesmo peso. | A decisão do dia (o jogo, as pendências) não se destaca. | Fazer do próximo jogo um cartão herói (faixa nas cores dos dois clubes, data grande, botão "Ir para o jogo") e pôr um cartão "Decisões pendentes" logo abaixo (veja a seção 4). |
| H3 | M | Caixa | `screens.rs:3080-3140` e `gestao::sponsor_offers` | Cada proposta é um parágrafo de 2 linhas e uma fileira de botões, sem divisória nem cartão. As 4 propostas parecem um bloco só. | Fica difícil comparar e é fácil clicar na linha errada. | Um cartão por item, com etiqueta do tipo, prazo em destaque ("vence 16/01"), valores em colunas (mensal, meses, bônus, multa) e ações à direita. |
| H4 | M | Elenco e tabelas | `standing_row` (`screens.rs:2950` e seguintes) | As linhas usam só uma divisória fina: não há zebra nem hover de linha. | Num salto de 10 colunas, o olho perde a linha. | Usar zebra (`SURFACE`/`ELEVATED` com alfa de 0,4) e hover na linha inteira. Separar as colunas por grupo (identidade / condição / contrato / ações). |
| H5 | B | Barra lateral | `screens.rs:545-610` (`nav`) | O item ativo só tem fundo `SUBTLE`. | O ativo se confunde com o hover. | Barra de 3 px `ACCENT` à esquerda e ícone em `ACCENT` no item ativo. |
| H6 | B | Cabeçalhos | `screens.rs:174` (`title_mono` com mono 26) | O título da tela em mono grande ("Painel do Técnico — …") toma espaço e repete o nome do clube que já está na barra de cima. | Sobra pouco espaço vertical para o conteúdo. | Usar título de 22 px numa linha e o subtítulo na mesma linha. |

### 1.6 Sons

O que existe: `game/assets/sfx/` está **vazia**. `audio.rs:9-15` sintetiza 5 sons em código (apito, intervalo, fim, gol, cartão), tocados no desktop por um processo externo (`paplay`/`afplay`/PowerShell, `audio.rs:148-172`) e no navegador pelo Web Audio. O volume vai de 0 a 100 em escala linear (Configurações: 0/30/60/100).

| # | Imp | Problema | Correção |
|---|---|---|---|
| A1 | M | Não há som de interface, de notificação nem do mundo: só a partida tem som. | Gerar a lista da seção 5.2. |
| A2 | M | No desktop, um processo novo por som dá 50-300 ms de atraso, o que não serve para clique de interface. | Para os sons de interface: ou ligar o `bevy_audio` (traz ALSA ao build, que o `audio.rs` evitou de propósito) ou tocar os sons de interface só no wasm e no desktop via o `rodio` que já está no Cargo.lock, se estiver. É uma decisão em aberto: registrar na seção 4 das pendências. |
| A3 | B | O volume linear soa "tudo ou nada". | Mapear o controle para dB (−∞, −18, −9, 0 dB), como recomenda a skill `audio-design`, e separar "Partida" de "Interface". |

### 1.7 Ícones

O que existe: a barra lateral usa glifos Unicode da Noto Sans Symbols 2 (☖ ✉ ▦ ⚇ ◫ ⚽ ⚡ ♛ ★ …), com pesos e tamanhos desiguais. O "⋯" vira um retângulo vazio (F2) e o "▶" não tem fonte no wasm (pendência P2). O web tem `icon-192.png`/`icon-512.png` provisórios ("UF" verde num quadrado). O ícone de 512 é declarado `"any maskable"` em `web/manifest.webmanifest`, mas a borda fica fora da zona segura e é cortada. Não há `favicon.ico`, ícone 180 da Apple nem **ícone de janela** no desktop (não há chamada de `set_window_icon`).

| # | Imp | Problema | Correção |
|---|---|---|---|
| I1 | M | Os glifos são inconsistentes e falham por fonte. | Um conjunto próprio de ícones lineares em SVG, exportados em PNG branco de 48 px. Pintar com a cor do texto (`ImageNode` com `color`), num único `IconSet` em `ui.rs`. |
| I2 | M | Falta a identidade do jogo (janela, favicon, atalho). | Fazer um ícone mestre de 1024 px (seção 5.1) e, no desktop, `WinitWindows` → `winit::window::Icon::from_rgba` no `Startup`, como no exemplo `window_settings` do Bevy. Conferir a API na 0.20. |

---

## 2. Proposta de ritmo para o avanço (R1)

O Brasfoot passa os dias devagar o bastante para ler. A proposta mantém o jogo ágil (princípio da seção 1) e mostra o que importa.

| Tipo de dia | Normal | Rápido | Lento |
|---|---|---|---|
| Dia sem nada do seu clube | 0,25 s | 0,10 s | 0,40 s |
| Dia com algo no feed do seu clube (proposta, lesão, rumor sobre seu atleta) | 0,60 s | 0,30 s | 1,00 s |
| Dia de rodada (resultados da sua competição) | 1,00 s | 0,50 s | 1,60 s |
| Parada (jogo, Caixa urgente, fim) | o resumo fica até um clique ou 2,5 s | 1,5 s | 3,5 s |

- **Custo:** um intervalo típico de 3 a 4 dias entre jogos leva 1,0 a 1,8 s no Normal; a pré-temporada de 9 dias leva ~3 s.
- **Opção nas Configurações:** "Ritmo do avanço" com Lento, Normal, Rápido e Instantâneo (o comportamento de hoje).
- **Pular sem parar o avanço:** segurar Shift ou clicar em "Pular" corre no modo instantâneo até a próxima parada.
- **Implementação:**
  - `Advancing` ganha `wait: f32`.
  - `advance_frame` faz `wait -= dt`. Quando `wait` chega a 0, roda **um** `step_day` e define `wait = ritmo(dia)`, pelas etiquetas do `DayLog` (`screens::day_log`).
  - O laço de 12 ms continua no Instantâneo e no `jornadas.rs`.
  - `ADV_LINGER` (1,2 s) sobe para 2,5 s, e um clique fecha antes.
- **Conteúdo do modal:** data grande, barra "faltam N dias para Casa x União Zanto", os 6 dias mais novos com etiqueta e um botão "Parar" (Espaço). Com movimento reduzido, nada desliza e os dias só trocam.

---

## 3. Proposta de adaptação (E1-E4): mesmo padrão em 1900×1000, 1000×620 e 360×640

Regra: **a escala cuida da legibilidade e o arranjo cuida do espaço.**

1. **Escala:** `UiScale = clamp(min(w/1366, h/800), 0,917, 1,10)`. O fator de DPI do sistema já entra pelo Bevy; a preferência de fonte (`font_pct`) continua sendo a forma de aumentar.
2. **Largura máxima do conteúdo:** 1440 px lógicos, centrada na área à direita da barra lateral. As telas de tabela larga (Elenco, Contratações, Competições) podem ir a 1600. As linhas de texto corrido ficam com no máximo 760 px (Caixa, feed, descrições), porque hoje a Caixa tem linhas de ~1500 px.
3. **Pontos de quebra, pela largura lógica:**

| Arranjo | Largura lógica | Navegação | Conteúdo |
|---|---|---|---|
| Celular | < 720 | barra inferior + menu | 1 coluna, tabelas em cartões, abas na partida |
| Compacto | 720-1239 | trilho de ícones (76) | 1 a 2 colunas; ao vivo com a narração em abas |
| Normal | 1240-1599 | barra de 220 (fixa, sem encolher) | 2 colunas (como hoje) |
| Largo | ≥ 1600 | barra de 220 | 3 colunas no Início (jogo e confiança / tabela / pendências e feed); Elenco com a ficha do jogador ao lado (mestre-detalhe); Competições com tabela, artilharia e próxima rodada |

4. **Como fica em cada tamanho:**
   - **1900×1000** (fator 1,10, área de ~1727×909): arranjo Largo. Com os tokens de E2, cabem ~18 linhas do Elenco em vez de 10.
   - **1000×620** (fator 0,917, área de 1090×676): Compacto, como hoje, mas a partida ao vivo usa abas e a narração não vaza.
   - **360×640** (fator 0,917, área de 392×698): Celular. As linhas de jogador não quebram e a partida segue o arranjo de E6.
5. **Verificação:** o roteiro `r:LxA` já existe. O plano é uma varredura `r:1900x1000 s:… r:1000x620 s:… r:360x640 s:…` por tela e uma comparação visual antes e depois (item 5 da seção 5). A skill pede ainda um teste ultra-largo de 2560×1080.

---

## 4. Fluxos e cliques (a partir do Início)

| Tarefa | Caminho atual | Cliques | Ideal | Cliques |
|---|---|---|---|---|
| Avançar até o próximo compromisso | Avançar (Espaço) | 1 | igual, com o ritmo da seção 2 | 1 |
| Avançar 1 dia | +1 dia (D), e o modal come o próximo clique por 1,2 s | 1 (+1 perdido) | +1 dia com o resumo num toast | 1 |
| Jogar a partida | Avançar → pré-jogo → Apito inicial | 2 | igual | 2 |
| Escalar (troca manual) | Tática (A) → titular → reserva | 3 | "Ajustar tática" no pré-jogo/Início abre a Tática; e "Escalação do auxiliar" em destaque | 3 (manual) / 2 (auxiliar) |
| Substituir ao vivo | Substituição (T) → quem sai → quem entra | 3 | clicar no jogador do campo 2D abre a troca com ele já escolhido; "Aplicar sugestão do auxiliar" num clique | 2 |
| Responder à Caixa | Caixa (I) → opção | 2 | cartão "Decisões pendentes" no Início com as opções na própria linha (hoje o Início só mostra o aviso de urgência) | 1 |
| Aceitar patrocínio | Caixa → Aceitar (fora das contagens, F1) | 2 | no cartão de pendências do Início | 1 |
| Contratar | Contratações (J) → filtrar ou buscar → "Propor" na linha | 2 + filtro | igual; acrescentar "Propor" no resultado do Ctrl+K | 2 |
| Renovar | Elenco (E) → "Renovar" (sem valor e sem confirmação, F8) | 2 | Elenco → "Renovar · R$ X" → confirmar em linha | 3 (seguro) |
| Ver a tabela | "Ver todas" no Início, ou T | 1 | igual | 1 |

O que falta para medir de verdade: o teste da regra dos 2 cliques (pendência P2 da seção 1). Pode ser um roteiro `UAIFOOT_SCRIPT` por tarefa, que conta os `k:`/cliques até o toast esperado.

---

## 5. Lista do que gerar (pedido 6: "sons e ícones gerados por MCP")

### 5.1 Ícone do jogo

- **Mestre:** 1024×1024 em SVG/PNG, feito com `vectorcraft` ou `figcraft` (escrita permitida em `game/assets`). A ideia é um escudo com uma bola e o "U" estilizado, nas cores do tema (verde `#4ADE80` sobre `#0F1512`), legível em 16 px.
- **Saídas:**
  - `game/web/favicon.ico` (16, 32 e 48)
  - `icon-192.png` e `icon-512.png` (purpose `any`)
  - `icon-512-maskable.png`, com o desenho dentro dos 80 % centrais
  - `apple-touch-icon.png` (180)
  - `game/assets/icon/window-64.png` e `window-256.png` (ícone da janela no desktop)
  - `.ico` para o executável do Windows (opcional, por `build.rs`)
- **Ajustes ligados ao ícone:**
  - `index.html`: um `<link rel="icon">` para o .ico e um `apple-touch-icon` de 180.
  - `manifest`: separar `any` de `maskable`.

### 5.2 Sons (`soundcraft`, curtos, em `game/assets/sfx/`, WAV/OGG mono de 22-44 kHz, pico de −1 dBFS e loudness parecido)

| Arquivo | Uso | Duração |
|---|---|---|
| `ui_click.ogg` | clique de botão (bem baixo) | 40 ms |
| `ui_toast_ok.ogg` | toast de sucesso | 150 ms |
| `ui_toast_erro.ogg` | toast de erro | 200 ms |
| `caixa_nova.ogg` | item novo na Caixa | 250 ms |
| `caixa_urgente.ogg` | avanço parado por item urgente | 400 ms |
| `dia_tick.ogg` | passagem de dia no modal (opcional, desligável) | 30 ms |
| `avanco_parou.ogg` | chegou o dia do jogo | 400 ms |
| `torcida_loop.ogg` | ambiente da partida ao vivo (laço sem emenda) | 8-12 s |
| `torcida_gol.ogg` | grito da torcida no gol a favor | 2 s |
| `gol_contra.ogg` | gol sofrido (lamento) | 1,5 s |
| `substituicao.ogg` | troca feita | 300 ms |
| `lesao.ogg` | lesão em campo | 400 ms |
| `cartao_vermelho.ogg` | expulsão (diferente do amarelo) | 400 ms |
| `contrato_assinado.ogg` | contratação, renovação ou patrocínio fechado | 500 ms |
| `titulo.ogg` | campeão, troféu | 3 s |
| `acesso.ogg` / `rebaixamento.ogg` | fim de temporada | 2 s |
| `demissao.ogg` | tela de demissão | 1,5 s |

Os 5 sons de hoje (apito, intervalo, fim, gol, cartão) podem ganhar versões gravadas no `soundcraft`, mantendo a síntese como reserva no wasm sem assets.

### 5.3 Ícones de interface (SVG de traço de 2 px em grade de 24, exportados em PNG branco de 48 px, em `game/assets/icons/`)

- **Navegação:** início, caixa, calendário, elenco, tática, partidas, treinos, finanças, meu-clube, contratações, clubes, feed, competições, técnicos, seleção, carreira, saves, configurações, sair, menu.
- **Ações:** avançar (play), avançar rápido, pausar, mais-1-dia, voltar, fechar, mais (⋯), buscar, ajuda, filtro, ordenar-acima, ordenar-abaixo, comparar, observar (olho), renovar, vender, emprestar, propor, editar, exportar, importar.
- **Estados e eventos:** ok, alerta, erro, info, cadeado, relógio/prazo, moeda, contrato, troféu, estrela, lesão (cruz), cartão-amarelo, cartão-vermelho, gol (bola), substituição (setas), apito, estádio, clima (sol, chuva).
- **Etiquetas do feed:** mercado, resultado, lesão, clube, seleção, patrocínio, calendário, rumor.

---

## 6. Plano de execução em fases

Cada fase fecha com `./scripts/gates.sh` e com screenshots antes e depois nos três tamanhos.

| Fase | Conteúdo | Itens | Esforço |
|---|---|---|---|
| **0. Defeitos visíveis** (baratos, alto retorno) | barra lateral fixa e rolável com "Salvar e sair" à vista; "⋯" vazio; contagem e estado vazio da Caixa; `pack_id` vazando; narração vazando em 1000×620; modal com `max_width`; z-order e ação própria do toast; rolagem só sob o ponteiro | E3, E4, F2, F1, E9, E5, R3, F6, S2 | P |
| **1. Ritmo do avanço** | relógio por dia, ritmo nas Configurações, "+1 dia" sem modal, modal com data e progresso | R1, R2, R4 | P-M |
| **2. Escala e densidade** | teto de escala de 1,10, tokens de densidade, largura máxima e coluna de leitura, arranjo Largo (Início em 3 colunas, Elenco mestre-detalhe); linhas sem quebra no celular; ao vivo no celular | E1, E2, E6, E7, E8 | M-G |
| **3. Rolagem e profundidade** | barra de rolagem e degradê, cabeçalho de tabela fixo, três níveis de elevação com `BoxShadow`, zebra e hover de linha, item ativo com barra, cartão herói no Início, Caixa em cartões | S1, S3, H1-H6 | M |
| **4. Retorno e cliques** | cursor de mão, estado de pressionado, links com cara de link, estado "na fila", Renovar com valor e confirmação, toasts com o objeto, feed agrupado, foco preso nos modais; cartão "Decisões pendentes" no Início, troca ao vivo pelo campo, sugestão do auxiliar num clique | F3-F11 e a seção 4 | M |
| **5. Identidade: ícones e sons** | ícone do jogo e favicon, ícone de janela, conjunto de ícones em `game/assets/icons` no lugar dos glifos, sons de interface e do mundo, volume em dB e separado | I1, I2, A1-A3 e a seção 5 | M (geração por MCP e integração) |
| **6. Validação** | refazer a tabela da seção 4 com roteiros que contam cliques (teste da regra dos 2 cliques); varredura `r:LxA` nos três tamanhos e em 2560×1080; percorrer todos os menus só pelo teclado | seção 5, item 5 | P-M |

**Decisões em aberto para registrar na seção 4 de `pendencias.md`:**

1. Como tocar os sons de interface no desktop: `bevy_audio` com ALSA, ou manter o tocador externo só para a partida.
2. O teto de escala exato (1,10 ou 1,15).
3. Se o "+1 dia" mostra o resumo num toast ou num cartão fixo no Início.
