# UaiFoot — O que falta fazer

Atualizado em 15/12/2026. Este arquivo compara o estado atual com os PRDs, os SPINEs (AD-1..AD-29) e o protótipo `Docs/prototipo-final-uaifoot.html`.

> O `sprint-status.yaml` foi atualizado em 15/12/2026 (7.9, 8.4, 8.8, 10.1, 10.2, 16.1, 16.2 e 20.2 como `done`). Falta marcar o que entrou na terceira rodada (lista abaixo).

## Já feito nesta rodada (referência)

- **Portões e CI.** O `game/` passa limpo no clippy e tem job próprio no CI, em Linux e Windows.
- **Correções:**
  - atributos de 1 a 20;
  - aviso quando o autosave falha;
  - nomes de traços (por exemplo, "Pegador de pênalti");
  - número de camisa para todos;
  - confirmação antes de assinar com um clube;
  - acentos no pack de exemplo.
- **Responsividade.** Tudo cabe a partir de 960×600, com barra lateral compacta e escala automática da UI.
- **Partes do protótipo:**
  - Feed do mundo e rodapé de notícias;
  - "+1 dia" e o painel `?` de atalhos;
  - Calendário em grade;
  - abas em Competições, zona em texto e artilharia;
  - funções-chave na Tática;
  - abas na Caixa de entrada;
  - ficha do jogador.
- **Segunda rodada (15/12/2026):**
  - Configurações com VAR por competição (uma linha por nome), nível de caos, autosave e prioridade por tipo de evento (Interrompe, Feed, Silencioso); a view `SaveOptionsView` passou a expor `prioridades` (FR-36).
  - Pós-jogo com o extrato da nota de cada jogador (clique na nota), selos de craque do jogo e seleção da rodada, e a classificação da competição já com o resultado (FR-14, story 7-9).
  - Novo jogo em 4 etapas (mundo e seed, ficha, opções, resumo), com idade, nacionalidade (seleções do pack), estado natal, licença, estilo e reputação prevista pelo motor (`novo_jogo::pack_nations`, `novo_jogo::preview_ficha`) (FR-1, FR-2).
  - Tela **Saves** (V, e "Carregar jogo" no título): vários slots, carregar, exportar e importar pela pasta `troca/` (validação de tamanho, hash e versão antes de copiar; nome que colide é renomeado), excluir com confirmação, e cópia `.bak` do último save bom aberta sozinha se o principal estragar (FR-20, stories 16-1, 16-2).
  - Tela **Clubes** (B) por divisão e **ficha do clube** (fatos, competições, últimos jogos, elenco clicável), com `views::clubs` no motor (story 8-4).
  - Busca global **Ctrl+K** sobre qualquer tela: jogadores, clubes, técnicos e competições, sem acento nem caixa (`views::search_view`, story 8-8).
  - Importador do Brasfoot (story 17.3): I3 (`.cfg`, `.ces` e `.ban` com erro entram no relatório), I4 (aviso para `vid` diferente de 185 e elenco sem 1 goleiro e 11 de linha), I6 (`hash` 1–10 é faixa de potencial; 0 é desconhecido) e I7 (`tid` vira id estável `bf<tid>`).
  - Nomes clicáveis nas reservas da Tática, escalações do pré-jogo e clubes da tela Partidas.
- **Terceira rodada (15/12/2026, agentes em paralelo):**
  - **UI P2:** tática com função, instruções individuais, ordem completa dos pênaltis e troca por clique (FR-16); ordenar e filtrar tabelas; fichas de técnico e de competição (liga, grupos ou chave) e nomes clicáveis em todo lugar (FR-18, story 8.10); seleção da rodada na ficha da competição; botão Voltar com histórico.
  - **Campo 2D fiel à escalação** (FR-64): discos pela formação e postura, lance no lugar coerente com a função.
  - **Intervalo:** depois da preleção aparece a área de substituições, e só então o 2º tempo é liberado.
  - **Importador do Brasfoot** (17.2 e 17.3 completas): I1, I2 e I5 (regulamentos do `.cfg`/`.ces`, força por país e divisão), `data-builder patch` com base verificada, cadeia e relatório, `export-csv`/`import-csv` e `uaifoot pack unpack`. Competições grandes jogam a cada 2 dias antes de cortar fases.
  - **Carreira do técnico** (épico 14 completo e FR-57): patrimônio com salário e bônus, cursos sempre pagos pelo técnico e taxa anual da licença (14.2), evolução (14.1), prêmios e galeria de troféus (14.3), histórico por décadas (14.4), candidatura a vagas (FR-53), ausência nos dias de curso e licença mínima por divisão no pack.
  - **Continentais** (épico 13 completo): clubes estrangeiros, Libertadores, Sul-Americana, Recopa, calendário sem conflito, Mundial e Super Mundial.
  - **Avulsos:** presets de dificuldade (20.3), rivalidades e clássicos (20.4), recordes históricos (21.2).
  - **Mundo vivo e finanças** (10.3 a 10.9): lesões por sequência, treinos, base sub-21 e tela Treinos & Base, amistosos, finanças do clube e tela Finanças, orçamento, crise e empréstimo bancário (FR-52), finanças na confiança e na nota.
  - **Build:** `scripts/gates.sh` roda os portões e limpa as pastas de build acima de 25 GB; debuginfo reduzido nos perfis `dev`.
- **Quarta rodada (15/12/2026, frentes A a E):**
  - **UI (frente E):** modal "Avançando…" com o resumo de cada dia; toast único em toda ação; feed do mundo com todos os eventos e texto genérico para tipos novos; gol com pausa e confete, amarelo no disco, faixas e escudos distintos; substituição com o campo da Tática, lesão e expulsão na mesma tela e sugestões do auxiliar (só o técnico muda); comparar jogadores; tema claro, fonte e redução de movimento; navegação pelo teclado e informação além da cor; modo livre no Novo jogo. Um evento "Interrompe" agora para o avanço contínuo.
  - **Mercado (frente A, parcial):** 11.1 a 11.5: contratos, janelas e regras, negociação completa (proposta, contraproposta, acerto pessoal, empréstimo, troca, pré-contrato), transfer ban, recorde de maior transferência e eventos de mercado no feed.
  - **Correções (frente C):** a virada de 2038 travava porque as seleções não repunham os aposentados; prêmios em dinheiro dos títulos internacionais e da artilharia; regras de finanças no `RuleSet` e no pack; Recopa no ranking do técnico; recordes na ficha da competição; Observar jogador (atalho W) e lista de observados.
  - **Web e celular (frente D):** armazenamento por alvo (arquivos no desktop, IndexedDB na web); `scripts/build-web.sh`; CI do GitHub Pages (`.github/workflows/web.yml`); arranjo de celular abaixo de 720 px (barra inferior, tabelas em cartões, toque e arrasto, janela até 320×480); PWA; wasm de 46 MB (10 MB com gzip).
- **Fecho da quarta rodada:** épico 11 completo (tela Contratações, IA de mercado e rumores, satisfação, promessas, estrelas e motim, renovação automática, multas, balanceamento: o teste de 20 temporadas passa com 9 de 250 clubes em crise) e épico 12 completo (setores, preços e público, obras, gramado, clima, altitude, aluguel, patrocínio e a tela Meu clube). Save na versão 48.
- **Arquitetura.** O AD-29 registra o host Bevy, e o AD-28 e o AD-27 estão anotados como substituídos em parte.

---

## 1. UI (host Bevy em `game/`): paridade com o protótipo e o PRD

> **Princípio de toda visualização (15/12/2026): simples, prática e rápida, com a mesma ideia do Brasfoot.** Informação densa e direta na tela, poucos cliques para qualquer tarefa, nada de enfeite que atrase o jogo, avanço de tempo ágil. Vale a filosofia, não a cópia: telas, nomes e arte são próprios do UaiFoot.

Prioridade: **P1** bloqueia uma jornada do PRD, **P2** falta em relação ao protótipo, **P3** é acabamento.

### Navegação e telas que faltam

Nada pendente além das telas dos épicos (seção 2).

### Novo jogo (assistente)

| Pri | Item | Ref. |
|---|---|---|
| P2 | Países ativos no assistente | AD-19, story 18-1 |

### Feed de notícias

| Pri | Item | Ref. |
|---|---|---|
| P1 | Feed no estilo de rede social (pedido de 15/12/2026): cada notícia como um post completo, com manchete, texto com os detalhes (placar e autores dos gols, valor e duração da transferência, tempo de lesão, prêmio e campanha), escudo ou foto do envolvido, data, tag do tipo e ações (abrir a ficha do jogador, do clube ou da competição). Linha do tempo rolável, filtros por tipo (mercado, resultados, lesões, clube, seleção) e destaque para o que envolve o clube do usuário. Continua simples, prático e rápido. | FR-19, FR-36 |

### Partida ao vivo e pós-jogo

| Pri | Item | Ref. |
|---|---|---|
| P2 | Auxiliar na Tática e no pré-jogo pesa só posição e condição (a view não traz a força do reserva) | FR-16 |
| P3 | Número do reserva rival no campo, gol contra no campo e mudança tática da IA ao vivo | FR-64 |

### Tática

| Pri | Item | Ref. |
|---|---|---|
| P3 | Exportar e importar táticas (falta view e comandos no engine) | AD-26, story 21-3 |

### Tabelas e listas

| Pri | Item | Ref. |
|---|---|---|
| P3 | Competições de que o clube não participa, a partir do seletor | protótipo |

### Configurações

| Pri | Item | Ref. |
|---|---|---|
| P3 | Idioma (pt-BR, en, es), com o catálogo de textos portado do `app/ui/src/i18n` | AD-26, story 21-4 |

### Adaptação à janela (FR-50, NFR-6)

Já funciona: a UI muda de escala e de arranjo no momento em que a janela muda, sem reiniciar e sem pausar, inclusive na partida ao vivo. Verificado com o passo `r:LxA` do roteiro de teste (1900×1000 → 1000×620 → 1400×1000) em Calendário, Elenco, pré-jogo e ao vivo.

| Pri | Item |
|---|---|
| P1 | Teste do FR-50 nas telas que faltam: propostas, pós-jogo e fim de temporada. As 13 telas da barra lateral (Início, Caixa, Calendário, Elenco, Tática, Partidas, Clubes, Competições, Técnicos, Seleção, Carreira, Configurações, Saves) foram conferidas em 1000×620 e 1900×1000 com `r:LxA` em 15/12/2026; o espaçamento da barra lateral foi reduzido para "Salvar e sair" caber. |
| P1 | Celular (360×640): a tela ao vivo não cabe (botões de postura sobre o campo, placar cortado); conferir a substituição com campo e a Contratações nesse arranjo. |
| P2 | Celular: ordenar tabelas (o título da coluna some nos cartões) e a dica "Clique no título..." aparece; o "▶" não tem fonte no wasm. |
| P2 | Troca de monitor com escala diferente: o código usa largura lógica e deve se adaptar, mas não foi testado com dois monitores reais. |
| P2 | Ao vivo compacto: acesso à classificação ao vivo, e narração sem a última linha cortada pela borda do cartão. |

### Acessibilidade (NFR-5)

- Com um diálogo aberto, o foco do teclado ainda passa pelos botões de trás e não rola a lista até o item.

---

## 2. Motor (`crates/`): épicos ainda não implementados

Esses épicos precisam do core antes da UI.

| Épico | Conteúdo | Telas que libera |
|---|---|---|
| 15.6 | fechamento do 1.0.0 (15.1 a 15.5 feitas: editor de packs, exportar e jogar o pack editado, cadeia de migração de saves em `crates/save/src/migration.rs`) | Sobre |
| 17.1, 17.5 | assets PNG no pack; fixture e testes de ponta a ponta do importador | — |
| 18.x / 19.x | países ativos, mercado internacional, leilão, peneiras | — |
| 20.1 | Champions e continentais de outras confederações (depende de ligas estrangeiras jogáveis, épico 18) | — |

### Campeonatos: 1.0 e PRD v1.1.0

Disputados hoje: estaduais, Séries A a D, Copa do Brasil, copas regionais, Supercopa Rei, torneios de seleções, Libertadores, Sul-Americana, Recopa, Mundial e Super Mundial.

| Item | PRD | Estado |
|---|---|---|
| Países ativos no Novo jogo, virada de temporada por país | FR-37, stories 18-1, 18-2 | **Falta.** O mundo não guarda quais países estão ativos. |
| Carreira e mercado entre países | FR-38, story 18-3 | **Falta.** Depende do épico 11. |
| Champions, Europa League e outras continentais | FR-41, story 20-1 | **Falta.** Depende do épico 18. |
| Tabela ao vivo na janela compacta | FR-42, story 20-2 | Falta um acesso a ela nesse arranjo. |
| Leilão, peneiras | stories 19-1, 19-2 | **Falta.** |

### Bugs e sobras deixados pelos agentes

| Pri | Item |
|---|---|
| P2 | Mercado entre clubes da IA pouco movimentado (cerca de 30 negócios em 2 temporadas para 250 clubes) e quase nenhum livre contratado; hipótese: o banco de livres fica fora da faixa de força que a IA aceita. |
| P2 | Pack mini com folha ~13 vezes a cota de TV: com o teto de folha, a IA não contrataria ninguém nele. |
| P3 | Tecla M usada por três ações: Meu clube na barra lateral, menu no celular e Comparar na ficha do jogador. |
| P3 | IA não faz obras; clima, shows e negociação de patrocínio sorteiam com seed 0; meta do patrocinador aparece no Início ao lado da tabela do estadual. |
| P2 | Prêmio por torneio (hoje um valor único para todo título internacional); orçamento fixado na virada. |
| P3 | Torneios de pré-temporada por convite. |
| P3 | `minima_por_divisao` dos packs reais; cotas no `import-csv`; teste do `pack unpack`. |
| P3 | Licença mínima nos packs: um jogo novo começa com licença C, então propostas das Séries A e B só chegam depois dos cursos. Confirmar se é a experiência desejada. |

## 3. Dados e release

- 9.x: levantamento dos dados reais, `data-builder fetch/build`, escudos reais com fallback, lista de exclusão, pipeline de release (AD-12, AD-18).
- Nomes de competição no pack real: confirmar acentos ("Série D" e outros). O pack de exemplo já foi corrigido.

---

## 4. Decisões em aberto

- ~~Alvo web e celular~~ e ~~protocolo `GameClient`~~: **decididos em 15/12/2026** (AD-29). Web = Bevy em wasm no GitHub Pages; celular só pelo navegador (PWA); saves no IndexedDB com exportar e importar; `uaifoot-web` e `GameClient` aposentados com o `app/`. Itens em "Web e celular" abaixo.

- ~~Vários técnicos humanos no mesmo save~~: **não objetivo** (15/12/2026), registrado em "Fora de Escopo" do PRD v1.1.0.

## 4.0 Web e celular (AD-29)

| Pri | Item |
|---|---|
| ~~P1~~ | (feito) Build wasm, armazenamento por alvo, CI do Pages, arranjo de celular, PWA |
| P1 | Ativar o GitHub Pages no repositório (Settings → Pages → fonte "GitHub Actions") antes do primeiro push na `main` |
| P2 | `wasm-opt` localmente (instalar `binaryen`); o CI já instala. Carregar o pack sob demanda para baixar menos |
| P3 | Remover `crates/web` e o `GameClient` junto com o `app/` (seção 6) |

## 4.1 Vindo da comparação com o Brasfoot (`Docs/comparacao-referencias.md`)

Já registrado no planejamento em 15/12/2026:
- PRD v1.1.0: corrigido o número "224 países e 8.396 clubes" e criados os FR-51 a FR-56.
- `epics.md`: critérios da 17.2 (hash da base, cadeia de patches, relatório de cobertura) e da 17.3 (formatos completos de `.cfg`/`.ces`, `vid`, `tid`, `hash`, força por divisão e país, todos os erros no resumo); 17.4 reescrita.

Falta criar stories e implementar:

| Pri | Item | Ref. | Encaixe |
|---|---|---|---|
| ~~P1~~ | ~~Importador de base I1 a I7~~ (feito) | story 17.3 | épico 17 |
| P2 | Competições opcionais por save no Novo jogo | FR-51 | com a story 18.1 |
| ~~P2~~ | ~~Empréstimo bancário~~ (feito) | FR-52 | story 10.8 |
| ~~P2~~ | ~~Candidatar-se a vagas abertas~~ (feito) | FR-53 | épico 14 |
| P2 | Histórico de confrontos no pré-jogo e ranking de assistências | FR-54 | UI + story 8.3 |
| P3 | Áudio mínimo com volume e opção de desligar | FR-55 | Configurações |
| P3 | Treino delegado ao auxiliar e renovação automática de contratos | FR-56 | épicos 10 e 11 |
| ~~P1~~ | (feito) Campo 2D fiel à escalação: discos pela formação e postura da Tática, lance no lugar coerente com a função (lateral não chuta do centro da área), passes por setores vizinhos até o autor, regras visíveis | FR-64, FR-49 | `game/src/pitch.rs` (+ assistência no evento de gol, opcional, no `core`) |
| ~~P2~~ | (feito) Patrimônio do técnico: salário e bônus creditados por mês; pagam cursos de licença (sempre o técnico), taxa anual da licença enquanto empregado e multa rescisória | FR-57 | épico 14 |
| P2 | Ranking de seleções (potes dos sorteios) | FR-59 | épico 5 |
| P3 | Pênalti interativo na disputa ao vivo | FR-58 | UI ao vivo |
| P3 | Torneio amistoso criado pelo usuário (os amistosos avulsos da 10.6 já existem) | FR-60 | story 10.6 |
| P3 | Multar jogador | FR-61 | épicos 10 e 11 (FR-26, FR-30) |
| P3 | Aposentar jogador com sucessor | FR-62 | story 10.2 |
| P3 | Status de estrela | FR-63 | épico 11 (FR-30) |

Story 17.4 (save do Brasfoot) passou a experimental, depois do 1.0.0 (decisão de 15/12/2026).

## 4.2 Plano de divisão da próxima rodada

Cada frente é um agente em worktree próprio, com a skill `game-loop`, rodando `./scripts/gates.sh`. A junção é feita uma frente por vez: `FORMAT_VERSION` sobe uma vez por junção e os dourados são regenerados ali (regras no `CLAUDE.md`).

| Frente | Escopo | Mexe em | Pode rodar junto? |
|---|---|---|---|
| **A. Mercado** | épico 11 completo, com FR-56 (renovação automática), FR-61 (multar), FR-63 (estrela), transfer ban e recorde de maior transferência; libera a tela Contratações | core (`command`, `world`, `events`), engine, game | sim; conflitos só de acréscimo |
| **B. Meu clube** | épico 12 (estádio, ingressos, obras, gramado, patrocínio) e o modelo de público definitivo; libera a tela Meu Clube | core (`gestao`), engine, game | sim |
| **C. Correções** | bug da Concacaf em 2038 e o teste de 20 temporadas; prêmios em dinheiro (13.5 e 14.3); regras de finanças no `RuleSet`; Observar jogador | core, rules, pack | sim; pequena, junta primeiro |
| **D. Web** | seção 4.0: build wasm, interface de armazenamento (desktop e IndexedDB), CI do GitHub Pages, arranjo 360×640 | engine (`std::fs`), game, CI | sim; quase não toca o core |
| **E. UI P2** | modal "Avançando…", confete e amarelo no ao vivo, comparar jogadores, Configurações (tema, fonte, movimento), acessibilidade | só `game/` | sim |

Depois desta rodada, em ordem: épico 18 (países ativos e mercado internacional, precisa do 11) → 19 e 20.1 → 15 (editor e migração) → 9 (dados reais e release) → seção 5 (UI/UX) → seção 6 (limpeza) → seção 7 (Brasfoot local).

## 5. Refinamento final de UI/UX (depois de tudo pronto)

Objetivo: toda visualização simples, prática e rápida, com a mesma ideia do Brasfoot (princípio da seção 1); o melhor fluxo de uso, com cada clique levando direto à ação esperada, e uma interface moderna. Feito com as skills `game-ui-ux` e `ui-ux-pro-max`, com screenshots do roteiro de teste em 1900×1000, 1000×620 e 360×640.

1. **Mapa de fluxos e cliques.** Levantar as jornadas do PRD (UJ-1 a UJ-5) e as tarefas do dia a dia (avançar, escalar, substituir, responder a Caixa, contratar, renovar, ver tabela) e contar os cliques de cada uma. Registrar o caminho atual e o ideal.
2. **Cada clique, uma ação previsível.**
   - **Toda ação gera uma notificação (toast com o resultado, sucesso ou erro com o motivo) e atualiza a tela na hora**, sem precisar navegar de novo (pedido de 15/12/2026; a frente E já começa isso).
   - Todo elemento clicável mostra o que faz (estado de hover, cursor, rótulo ou dica) e dá retorno visível na hora (toast, mudança de estado, animação curta).
   - Nada clicável que não faz nada; nada que parece texto e é clicável sem indicação.
   - Ações destrutivas ou caras pedem confirmação; o resto não.
   - Atalho de teclado para toda ação frequente, listado no `?`.
3. **Encurtar os caminhos.** Meta: tarefa frequente em até 2 cliques a partir do Início (regra da story 8-10). Ações em contexto (agir na própria linha da tabela, na ficha, na Caixa) em vez de navegar até outra tela; menos modais em sequência.
4. **Modernização visual.** Hierarquia clara, espaçamento e tipografia consistentes, cores e contraste (NFR-5), estados vazios e de carregamento, transições suaves com redução de movimento, componentes padronizados entre telas.
5. **Validação.** Repetir a contagem de cliques do item 1 depois das mudanças e comparar; screenshots antes e depois de cada tela.

## 6. Limpeza final

- Junto com `app/`, remover `crates/web` (`uaifoot-web`), o `bindings` da CLI e os jobs de web/E2E/Tauri no CI; o `scripts/gates.sh` já não roda `uaifoot-web` nem `bindings --check`.
- Remover `app/` (React/Tauri) inteiro **depois** que a paridade acima estiver concluída e o usuário confirmar.
- Retirar do AD-28 e do AD-27 as regras suspensas e atualizar a tabela "Capability → Architecture Map" do SPINE.
- Atualizar o `sprint-status.yaml` com o que já foi entregue.

## 7. Importar a base do Brasfoot e montar o patch (depois de tudo pronto)

Uso pessoal e local: nada daqui entra no repositório nem no GitHub Pages.

1. **Importar a base** de `~/Downloads/Brasfoot/AP` com `data-builder brasfoot`, gerando os packs fora do repositório (por exemplo, em `~/Downloads/Brasfoot/uaipacks/`): um só com o Brasil e outro com todos os países. Conferir o resumo da importação (arquivos ignorados, avisos, competições em formato simplificado).
2. **Validar jogando:** criar um jogo novo com cada pack e simular pelo menos 2 temporadas (`uaifoot new` e `uaifoot sim`). Conferir estaduais, Séries, copas, continentais, o calendário a cada 2 dias nas ligas grandes e a força por país e divisão.
3. **Montar o patch** com `data-builder patch` sobre o pack importado (transferências e ajustes da temporada), verificando o hash da base, a aplicação em cadeia e o `report.json`.
4. **Atualizador da comunidade:** `Brasfoot-Mega-Patch-2026.6.40-linux-x64` só depois de ler o que ele faz (binário de terceiros que busca dados no 365Scores). Os dados dele são só para uso local.
5. Registrar em `Docs/importador-brasfoot-testes.md` o resultado e o que precisou ser ajustado no importador.
