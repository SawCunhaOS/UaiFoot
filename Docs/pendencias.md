# UaiFoot — O que falta fazer

Atualizado em 17/12/2026 (décima primeira rodada juntada, save v67). **Plano atual:** seção 4.2, da décima primeira à décima quarta rodada; as tabelas mais antigas ficam como histórico. Este arquivo compara o estado atual com os PRDs, os SPINEs (AD-1..AD-29) e o protótipo `Docs/prototipo-final-uaifoot.html`.

> **Auditoria de 15/12/2026** (`Docs/auditoria-2026-12-15.md`): cada story e cada FR conferidos no código, com `arquivo:linha`. Das 156 stories, 108 estão feitas, 23 parciais, 16 não feitas e 9 em andamento. O `sprint-status.yaml` foi corrigido pela auditoria: parcial e em andamento viram `in-progress`. Os itens novos que ela achou estão marcados com **(auditoria)** abaixo.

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

| Pri | Item | Ref. |
|---|---|---|
| P1 | **(auditoria)** Comandos do motor sem botão: negociar e recusar proposta de clube (`NegociarProposta`, `RecusarProposta`); pedir renovação ou aumento e pedir demissão do técnico (`PedirRenovacaoOuAumento`, `PedirDemissao`) na tela Carreira | FR-3, stories 6.8 e 8.6 |
| P1 | **(auditoria)** Seleção: convocar uma lista própria numa tabela de elegíveis (`Convocar`), ver os jogos da data e escolher a partida no choque de agenda (`EscolherPartida`). Hoje só a lista do auxiliar, pela Caixa | FR-6, FR-7, story 8.7 |
| P2 | **(auditoria)** Tela Sobre com a versão e o `pack_id` | AD-18, stories 6.14 e 15.6 |
| P2 | **(auditoria)** Relatório de erro (zip com último autosave, replay e log) e `tracing` no `game/` | AD-14, NFR-8, story 6.16 |
| P2 | **(auditoria)** Trocar o número de camisa no Elenco (`DefinirNumero` existe no engine); sem isso o atleta que pede um número nunca fica satisfeito | FR-16, story 11.10 |
| P3 | **(auditoria)** Tela do Ranking CBF (a View `cbf_ranking_view` existe e não tem tela) | FR-10 |

### Novo jogo (assistente)

| Pri | Item | Ref. |
|---|---|---|
| P1 | **(auditoria)** A ficha sai com valores fixos (`game/src/main.rs:280-292`): posição do passado sempre meia, formação preferida 4-3-3, pretensões zeradas, apresentação vazia e **seleção-alvo nunca escolhida**. Sem seleção-alvo a tela Seleção não mostra o caminho e a UJ-4 não começa pela UI | FR-2, stories 6.6 e 8.7 |
| P1 | **(auditoria)** Escolher o pack e importar um `.uaipack` (hoje só o pack de exemplo); no desktop o pack vem da pasta do repositório pelo caminho de compilação, e um binário distribuído não o acha (`game/src/career.rs:378`) | FR-1, FR-17, story 16.3, AD-29 |
| P2 | Países ativos no assistente | AD-19, story 18-1 (em andamento) |

### Tela inicial e Saves

| Pri | Item | Ref. |
|---|---|---|
| ~~P2~~ | ~~**(auditoria)** Cartão Continuar com clube, escudo, técnico, temporada e data~~ (feito; frente FE: o `pack_id`, o save de outro formato pulado e o Continuar desabilitado com o motivo sem save) | story 16.1 |
| ~~P2~~ | ~~**(auditoria)** Saves: busca e filtro, escudo, versão do formato e marca de autosave~~ (feito; frente FE: filtro Todos/Manuais/Autosaves e o save de outro formato sem Carregar) | story 16.2 |

### Feed de notícias

| Pri | Item | Ref. |
|---|---|---|
| P1 | Feed no estilo de rede social (pedido de 15/12/2026): cada notícia como um post completo, com manchete, texto com os detalhes (placar e autores dos gols, valor e duração da transferência, tempo de lesão, prêmio e campanha), escudo ou foto do envolvido, data, tag do tipo e ações (abrir a ficha do jogador, do clube ou da competição). Linha do tempo rolável, filtros por tipo (mercado, resultados, lesões, clube, seleção) e destaque para o que envolve o clube do usuário. Continua simples, prático e rápido. **(auditoria)** O motor já filtra (`views::feed_view`); a UI lê `world.feed` direto e não usa os filtros. | FR-19, FR-36, story 8.9 |

### Partida ao vivo e pós-jogo

| Pri | Item | Ref. |
|---|---|---|
| P1 | **Iniciar partida com escalação inválida** (pedido de 16/12/2026): o botão de iniciar a partida não pode começar o jogo com escalação inválida (ex.: sem goleiro, jogador lesionado ou suspenso, menos de 11, estrangeiros acima do limite). Barrar antes: o botão fica desabilitado com o motivo à vista e um atalho para corrigir na Tática. No motor, a view do pré-jogo expõe se a escalação vale e por quê (a mesma regra que o comando usa), para a UI não duplicar a validação | FR-16 |
| P1 | **Auxiliar sugere goleiro no lugar de zagueiro** (pedido de 16/12/2026): a sugestão só pode trocar por um reserva da mesma posição. Causa: `best_for` (`game/src/screens/lineup.rs:30`) só *prefere* a mesma posição (`max_by_key` com `b.pos == *pos`) e, sem reserva dela, cai em qualquer um, inclusive goleiro. Usado nas sugestões da Tática, do pré-jogo (`screens.rs:4188`, `:5128`) e da substituição (`lineup.rs:351`). Correção: filtrar pela posição (goleiro só por goleiro; sem reserva da posição, não sugerir), de preferência com a regra no motor (a view da Tática já traz posição e perda por posição) e um teste | FR-16 |
| P2 | Auxiliar na Tática e no pré-jogo pesa só posição e condição (a view não traz a força do reserva) | FR-16 |
| P3 | Número do reserva rival no campo, gol contra no campo e mudança tática da IA ao vivo | FR-64 |
| P3 | **(auditoria)** Linha tracejada do passe no campo 2D (o resto da 20.5 está coberto pelo FR-64) | story 20.5 |

### Tática

| Pri | Item | Ref. |
|---|---|---|
| ~~P3~~ | ~~Exportar e importar táticas~~ (feito: story 21.3 no desktop; na web, download e seletor de arquivo na FU3) | AD-26, story 21-3 |

### Tabelas e listas

| Pri | Item | Ref. |
|---|---|---|
| ~~P2~~ | ~~**(auditoria)** Tabela de dados: escolher colunas e salvar filtros com nome~~ (feito na FU3: ordem, filtro e colunas voltam na próxima sessão, sem filtros com nome) | story 8.1 |
| ~~P2~~ | ~~**(auditoria)** Competições: resumo do regulamento, última rodada, cartões de campeão e vice, aba Estaduais com as 27 UFs~~ (feito na FU3: cartão "Sobre" na ficha e aba Estaduais) | stories 8.2 e 8.3 |
| ~~P2~~ | ~~**(auditoria)** Amistosos: escolher data, mando e adversário~~ (feito na FU3, tela 10b) | story 10.6 |
| ~~P3~~ | ~~Competições de que o clube não participa, a partir do seletor~~ (feito na FU3, tela 16c: por país) | protótipo, story 8.2 |
| ~~P3~~ | ~~**(auditoria)** Mostrar os escudos e camisas PNG do pack (o `uaifoot-pack` já os expõe; a UI só desenha o escudo pelas cores)~~ (feito: a UI desenha os PNGs desde a fase 0d; frente FE: trocar e tirar escudo, mini-escudo e camisas no editor) | story 17.1 |
| P3 | **(auditoria)** Comparar 3 jogadores (hoje 2) | story 21.1 |

### Configurações

| Pri | Item | Ref. |
|---|---|---|
| P3 | Idioma (pt-BR, en, es), com o catálogo de textos portado do `app/ui/src/i18n` | AD-26, story 21-4 |

### Adaptação à janela (FR-50, NFR-6)

Já funciona: a UI muda de escala e de arranjo no momento em que a janela muda, sem reiniciar e sem pausar, inclusive na partida ao vivo. Verificado com o passo `r:LxA` do roteiro de teste (1900×1000 → 1000×620 → 1400×1000) em Calendário, Elenco, pré-jogo e ao vivo.

| Pri | Item |
|---|---|
| P1 | ~~Teste do FR-50 nas telas que faltam: propostas, pós-jogo~~ (feito na FU3, com o ao vivo) ~~e fim de temporada~~ (14B: `fr50_propostas_ao_vivo_pos_jogo_e_fim_de_temporada_cabem`). As 13 telas da barra lateral (Início, Caixa, Calendário, Elenco, Tática, Partidas, Clubes, Competições, Técnicos, Seleção, Carreira, Configurações, Saves) foram conferidas em 1000×620 e 1900×1000 com `r:LxA` em 15/12/2026; o espaçamento da barra lateral foi reduzido para "Salvar e sair" caber. |
| P1 | Celular (360×640): ~~a tela ao vivo não cabe (botões de postura sobre o campo, placar cortado)~~ (FU3: postura rola de lado, velocidades no "⋯", varrida pelo teste do FR-50); conferir a substituição com campo e a Contratações nesse arranjo. |
| P2 | Celular: ~~ordenar tabelas (o título da coluna some nos cartões) e a dica "Clique no título..." aparece~~ (FU3: faixa "Ordenar", tela 216b); o "▶" não tem fonte no wasm. |
| P2 | Troca de monitor com escala diferente: o código usa largura lógica e deve se adaptar, mas não foi testado com dois monitores reais. |
| P2 | ~~Ao vivo compacto: acesso à classificação ao vivo, e narração sem a última linha cortada pela borda do cartão.~~ (14B: aba Classificação com o clube do usuário e "Tabela completa" num modal; a narração esconde a linha que a borda cortaria) |

### Acessibilidade (NFR-5)

- ~~Com um diálogo aberto, o foco do teclado ainda passa pelos botões de trás e não rola a lista até o item.~~ (14B: só a camada modal de cima recebe o foco e os atalhos; o Tab rola a área até o item)

### Testes de jornada no `game/` (auditoria)

Os e2e das jornadas (UJ-1, UJ-3 e UJ-5 na 6.18, UJ-2 na 7.10, UJ-4 e a regra dos 2 cliques na 8.10) existiam no `app/ui/e2e/`, apagado em 16/12/2026. O `game/` tem a sonda `game/tests/probe.rs` e o roteiro `UAIFOOT_SCRIPT`.

| Pri | Item |
|---|---|
| P1 | Jornadas UJ-1 a UJ-5 automatizadas no `game/` (roteiro ou teste com `App` sem janela), antes de apagar o `app/` |
| P2 | Teste da regra dos 2 cliques a partir do Início |

---

## 2. Motor (`crates/`): épicos ainda não implementados

Esses épicos precisam do core antes da UI.

| Épico | Conteúdo | Estado | Telas que libera |
|---|---|---|---|
| ~~15.1–15.5~~ | ~~editor de pack, exportar e jogar o pack editado, cadeia de migração em `crates/save/src/migration.rs`~~ | feito (frente G) | Editor |
| ~~15.6~~ | ~~fechamento do 1.0.0 (formato congelado, release estável, tela Sobre)~~ | feito (frente F1, 17/12/2026: formato 74 congelado como `1.0.0`, dourado `save-1.0.0`, cadeia a partir dele, Sobre com "1.0.0 (74)"); o release estável sai com o primeiro PR de release (Épico 9, frente RL) | Sobre |
| 17.1, 17.3, 17.5 | o pack já expõe os PNGs e o importador roda pela linha de comando; falta a UI mostrar os PNGs, o "Importar do Brasfoot" no `game/` desktop e o teste do editor e do jogo importado | feito (frente O) | — |
| 18.x | ~~países ativos, virada por competição, carreira e mercado internacional, desempenho~~ (feito, frente F); falta a migração 1.0.0→1.1.0 (frente K), o `game/` mostrar o nome da liga estrangeira (hoje "Divisão N · País" em `division_of`; o pack já traz o nome e a `divisao` de cada liga) e filtro por país na busca de Contratações; ~~virada europeia por país nas ligas importadas, nomes das divisões no pack~~ (feito, frente X) | parcial | — |
| ~~19.x~~ | ~~leilão, peneiras, fechamento da v1.1.0~~ (frente I e 19.3; a peneira da IA e a reputação real na chance de estrangeiro também entraram) | feito | aba Leilão em Contratações |
| ~~20.1~~ | ~~Champions e continentais de outras confederações~~ (frente J; no pack do Brasfoot, frente M2 do importador) | feito | — |
| ~~21.3, 21.4~~ | ~~exportar e importar táticas; idioma~~ (frentes P e Q) | feito | — |
| ~~10.10~~ | ~~fechamento do 0.2: nível médio de cada liga por temporada~~ (feito, frente R; seed 42 com folga zero, seeds 1 e 7 com a divisão 5 a +5) | feito | — |

### Campeonatos: 1.0 e PRD v1.1.0

Disputados hoje: estaduais, Séries A a D, Copa do Brasil, copas regionais, Supercopa Rei, torneios de seleções, Libertadores, Sul-Americana, Recopa, Mundial e Super Mundial.

| Item | PRD | Estado |
|---|---|---|
| Países ativos no Novo jogo, virada de temporada por país | FR-37, stories 18-1, 18-2 | Feito (frente F). |
| Carreira e mercado entre países | FR-38, story 18-3 | Feito (frente F); o épico 11 já está pronto. |
| Champions, Europa League e outras continentais | FR-41, story 20-1 | Feito (frente J). Falta: fase de grupos com mais clubes e ordem das ligas por coeficiente. |
| Tabela ao vivo na janela compacta | FR-42, story 20-2 | Falta um acesso a ela nesse arranjo. |
| Leilão, peneiras | stories 19-1, 19-2 | Feito (frente I). |

### Bugs e sobras deixados pelos agentes

| Pri | Item |
|---|---|
| P2 | ~~Mercado entre clubes da IA pouco movimentado~~: melhorou com a 11.7 e é conferido por `mercado_plausivel` (`tests/financas_vinte_temporadas.rs`). ~~Sobra: a IA quase não contrata livres~~ (resolvido em `0e2fe8c`, conferido na frente MK). |
| ~~P2~~ | ~~**(auditoria)** Delegar o treino ao auxiliar~~ (feito, frente L: `gestao.treino_delegado` e `plano_do_auxiliar`). |
| ~~P2~~ | ~~Pack mini com folha ~13 vezes a cota de TV~~ (resolvido em `0e2fe8c`: liga de Valdória na divisão 1; `pack_mini_folha_cabe_no_teto_da_ia`). |
| P3 | Tecla M usada por três ações: Meu clube na barra lateral, menu no celular e Comparar na ficha do jogador. |
| ~~P3~~ | ~~IA não faz obras; clima, shows e negociação de patrocínio sorteiam com seed 0~~ (feito, frente G: a seed do save chega por parâmetro; a IA faz as obras de estádio que faltam para as exigências e amplia a arquibancada cheia, CT e base ficam com o usuário). ~~Sobra: a meta do patrocinador não dizia a competição~~ (feito, frente C2: uma meta por competição, com o nome no texto). |
| ~~P2~~ | ~~Prêmio por torneio; orçamento fixado na virada~~ (feito, frente G: `RegrasFinancas::premio_titulo` por competição; `FinancasClube::orcamento` com verba e teto da folha fixados no dia seguinte à virada). ~~Sobra: a verba mínima do contrato do técnico (FR-27)~~ (feito, frente MK). |
| ~~P3~~ | ~~Torneios de pré-temporada por convite~~ (feito no core, frente G: `Gestao::convite` e `PedidoClube::ResponderConvite`). Sobra (UI, fase 4): texto do `ConviteTorneio` no feed e os botões Aceitar e Recusar. |
| ~~P3~~ | ~~`minima_por_divisao` dos packs reais; cotas no `import-csv`; teste do `pack unpack`~~ (feito, frente X: o pack importado já levava a licença mínima, agora conferida no teste; `import-csv --completar-cotas`; `unpack_and_build_round_trip`). |
| P3 | Licença mínima nos packs: um jogo novo começa com licença C, então propostas das Séries A e B só chegam depois dos cursos. **Decidido em 16/12/2026: é a experiência desejada.** |

### Frente CA: calendário sem buracos (16/12/2026)

Relato: "tá ficando meses sem jogos, Campeonato Brasileiro é um caso". Medido com `cargo test --release -p uaifoot-engine --test agenda_buracos -- --ignored --nocapture` e `UAIFOOT_PACKS=<packs separados por :>` (uma temporada jogada, maior intervalo por competição e por clube, jogos por mês).

| Pack | Antes | Depois |
|---|---|---|
| `brasfoot-bra.uaipack` | Séries A a C de 01/04 a 21/07 e nada até janeiro (163 dias); D até 20/10; estadual→Brasileiro 46 dias | A a D de 01/04 a 16-20/12, 7 dias entre rodadas; estaduais de 15/01 a 27/03; maior parada de clube de divisão nacional: 23 dias (eliminado no estadual em 09/03) |
| `reais.uaipack` (frente R) | A a C de 01/04 a 21-23/07 (161 dias parados); D de 03/04 a 15/05 (230 dias); estadual→Brasileiro até 63 dias; nome "Brasil - Série A" | A a C de 01/04 a 16/12, 7 dias; D de 03/04 a 03/07 (14 rodadas de grupo; o pack não tem mata-mata da D); maior parada 24 dias; "Brasileiro Série A" |
| `data/sample` | Série A de 31/01 a 16/10, junto com os estaduais (que iam até 08/02); 76 dias sem jogo no fim do ano | estaduais de 13/01 a 08/03, Série A de 28/03 a 18/12 (13 dias no máximo), B 7, C 7, D 29 |
| `data/mini` | sem competições no calendário (só amistosos) | igual |

**Causas.** (1) `competitions::calendar::alocar` era guloso: cada rodada no primeiro dia livre, a cada 3 dias, e 38 rodadas cabiam em 4 meses de uma janela de 9 (raiz do relato). (2) Ida e volta e rodadas do mata-mata sem ritmo. (3) No pack de amostra a Série A abria em 28/01, junto com os estaduais (o calendário da CBF de 2026). (4) Na frente R a Série D tinha 7 rodadas em turno único e nenhuma fase final.

**Correções.** O alocador espalha as rodadas pela fatia da fase na janela (proporcional às datas das fases sem `datas`), com teto de 7 dias entre rodadas de liga e 14 entre rodadas de ida e volta (os dois jogos juntos); o estadual curto joga no fim da janela; o dia preferido vale antes do espalhamento; se nada disso couber, volta ao guloso. Regra do usuário: uma divisão nacional (com `divisao`, sem `estado`, que divide clubes com algum estadual) só abre depois de todos os estaduais (UF de 2 letras; as copas regionais, que também têm `estado`, ficam fora). No pack de amostra: Série A de 28/03 a 20/12, estaduais até 22/03, `divisao` 1 a 4 e nomes "Brasileiro Série X". No data-builder: o nacional do Brasil sai "Brasileiro Série X" no `convert` e no `build` dos dados reais, fora do Brasil o nome do campeonato e não o do país, e o nome errado da base vira aviso no relatório ("nome do campeonato nacional corrigido"); a Série D dos dados reais passa a turno e returno nos grupos.

**Calibração (de memória, conferir):** Série A de 2025 de 29/03 a 07/12, B de 04/04 a 22/11, C de 12/04 a 25/10, D de 12/04 a setembro (tabelas da CBF); Paulista de 2025 de 15/01 a 27/03 (FPF). Limite dos testes: 21 dias, porque na Série A as rodadas são semanais e as paradas fora do Mundial de Clubes são as Datas FIFA, de até 2 semanas.

**Testes.** `calendar/tests.rs`: `liga_nacional_se_espalha_pela_janela_inteira` (o caso do usuário), `fase_curta_joga_semanal_desde_o_inicio`, `estadual_termina_antes_da_primeira_rodada_do_brasileiro`. `engine/tests/agenda_buracos.rs` (sem rede, `data/sample` e `data/mini`): parada de até 21 dias em divisão nacional, estadual antes do Brasileiro, Série A na janela real e com o nome certo. Nomes: `nome_do_brasileiro_sai_certo_e_avisa_o_errado`, `liga_estrangeira_usa_o_nome_do_campeonato_e_nao_o_do_pais`, o fixture do Brasfoot (`importa_valida_e_aplica_patch`) e o build dos dados reais (`build_do_cache_de_fixture_completa_elencos_e_exclui`).

**20 temporadas** (`financas_vinte_temporadas`, seed 42, release): passa antes e depois; 12 → 10 de 262 clubes no vermelho, 8 em crise nos dois; bilheteria por divisão 18/15/13/8/2% → 24/12/12/7/3% da receita (a Série A agora joga de abril a dezembro, com público maior por jogo); patrocínio no histórico R$ 1,857 bi → R$ 1,860 bi.

**Sobras.** O dourado `tests/golden/virada-session.hash` falha só pelo hash (a agenda mudou); regenerar na junção. Os packs fora do repositório (`brasfoot-bra.uaipack`, `reais.uaipack`) precisam ser gerados de novo para o nome "Brasileiro" e a Série D nova; saves já criados guardam o nome antigo. A Série D da amostra para 29 dias quem cai nas quartas e espera a final para o playoff. A Série D dos dados reais não tem mata-mata (o acesso sai da tabela dos grupos). Depois da eliminação ou do fim da fase de grupos, a C e a D ficam sem calendário nacional até dezembro, como na vida real. As ligas europeias da frente R se espalham de agosto a maio.

## 3. Dados e release

- 9.x: dados reais. **Decisão de 16/12/2026: três fontes combinadas** — Wikidata (CC0, SPARQL), OpenFootball/football.json (domínio público) e jogadores gerados onde o elenco real não fecha as cotas; atributos sempre gerados pelo nível da liga (fórmula em `Docs/dados-reais.md`). Proibido Transfermarkt, FBref, Sofifa; escudo real não entra (continua o gerado pelas cores). **Frente R (16/12/2026, feito):** `data-builder fetch` (cache por data com SHA-256 no `fetch.json`, curl com pausa e retry, retoma offline) e `data-builder build` (reconcilia clube entre as fontes, Brasil com Séries A–D e estaduais de 2 divisões, Argentina, Colômbia e 7 ligas da Uefa; lista de exclusão versionada em `data/reais/exclusao.txt` e menores de 18 fora; atribuição em `licencas.txt` dentro do pack, aceito pelo validador; relatório `*.cobertura.json`). Cache de 16/12/2026: 600 clubes (317 do Brasil), 1.717 atletas reais e 16.343 gerados; pack de 36 MB, build em 0,7 s e 170 MB de pico; `pack validate` ok e `uaifoot sim --seasons 1` em 10–13 s com 320–430 MB de pico. Feito (frente E9b): acesso e rebaixamento da última temporada terminada pela data do pack (no cache de 16/12/2026, 4 caem da Série A e 4 sobem da B, estimados pela tabela de 2025), e as eliminatórias com número ímpar de seleções, que quebravam o `build`. Falta: elencos brasileiros do Wikidata são ralos (104 atletas reais em 32 clubes; o resto é gerado); nome dos gerados ainda "Base <clube> <n>"; clubes só no football.json (Boca Juniors, San Lorenzo...) entram sem dados extras, porque não estão na consulta de clubes do cache (o Toulouse e o Estoril passaram a casar na frente DP); ~~gerar o pack real na release~~ (feito, frente RL: `UAIFOOT_PACK_URL` e `UAIFOOT_PACK_SHA256` no repositório; falta o usuário publicar o pack e criar as variáveis).
- ~~**Validar as duas importações no `game/`** (pedido de 16/12/2026), da UI até um jogo novo jogável, com os packs reais (`brasfoot-bra`, `brasfoot-full` e `brasfoot-full-assets`):~~
  - ~~a base do Brasfoot (pasta com `teams/`), por "Importar do Brasfoot";~~
  - ~~o `.uaipack` já convertido, por "Importar do Brasfoot" e por "Importar .uaipack" (Novo jogo e Saves).~~

  **Frente VI (17/12/2026, feito):** as 13 combinações (base AP com BRA e com todos os países, com e sem escudos; os 3 `.uaipack` pelas três rotas) importam, criam a carreira, jogam a 1ª partida ao vivo e chegam à virada pelos botões (`jornadas::vi::vi_importacao_real_ate_a_virada`, ignorado; tabela, tempos e memória em `Docs/importador-brasfoot-testes.md`, seção da frente VI; capturas em `Docs/capturas-vi-2026-12-17/`). Corrigidos: o validador do pack com a pool inteira do rayon passava de 2 GB no `brasfoot-full` (agora ~650 MB, no máximo 4 temporadas agendadas ao mesmo tempo), o `career::pack_file` (achado da FE), "Escalação inválida" no Início com só aviso de posição e o artilheiro do fim de temporada mostrando só o clube. Ficam: ~~medir a web no navegador, o artigo "na Campeonato…", a meta "passar 0 fase(s)" em campeonato de fase única~~ (feitos na frente PQ) e o `data-builder` de todos os países a 1,6 GB.
  
  Conferir o erro claro quando falha, o pico de RAM (teto de 8 GB no PC) e o tempo. Até 16/12/2026 o `.uaipack` era recusado: o limite dos saves (64 MB) valia também para o pack, e "Importar do Brasfoot" exigia a pasta `teams/`. As duas coisas foram corrigidas. **Frente W (16/12/2026, feito):** as duas rotas chegam a um jogo novo com os 3 packs (pico 1,13 GB com o full-assets, ao validar na instalação); corrigidos o `data-builder` não achado no `cargo run`, a base `AP` numa subpasta, aspas e `~/` no caminho, e o assistente lendo o pack 5 vezes (10,4 → 2,0 s). Testes ignorados com packs reais: `importacao_real_vira_jogo`, `abrir_save_real`, `importacao_real_pelos_botoes`. **Frente E9b (17/12/2026, feito):** validar, instalar e escolher o pack leem o `.uaipack` por streaming, uma entrada por vez (`archive::read_stream`, `uaifoot_pack::load_reader`, `uaifoot_engine::abrir_pack`; o `Pack` volta sem os PNGs, lidos sob demanda pelo índice); instalar copia o arquivo em streaming e valida a cópia (`career::install_pack_file`); o assistente guarda só o nome do pack, não os bytes. Medido com o `brasfoot-full-assets` (370 MB; 156 MB são JSON de clubes) no `importacao_real_vira_jogo`: pico de cada etapa (instalar, escolher, criar o jogo) 1.154 → 265 MB, processo inteiro 912 → 362 MB. Escolher o pack e criar o jogo rodam numa thread no desktop (`Game::wiz_start`/`wiz_poll`, com o aviso "Carregando o pack…"/"Criando o jogo…"; no wasm segue na mesma thread, AD-10); o Novo jogo ainda lê o pack padrão na thread da tela (é o pequeno, embutido). Falta: o editor de packs ("Abrir" no editor, `PackEditor::open`) ainda lê o pack inteiro (o `importacao_real_pelos_botoes` passa por ele: 1,07 GB); na web o pack segue inteiro no cache do IndexedDB.
- ~~**(auditoria)** Release do `game/` desktop: embutir o `.uaipack` e gerar instaladores (NFR-9)~~ (feito, frente E9, 16/12/2026): o `game/build.rs` monta o pack de `data/sample` (ou valida o de `UAIFOOT_PACK`, com volta ao de exemplo se o arquivo faltar) e o desktop e o wasm embutem o mesmo arquivo; o `data-builder` vai ao lado do executável no `.tar.gz`, no `.deb`, no `.zip` e no instalador Windows, e o erro de não encontrado diz onde procurou; release desktop sem símbolos (jogo 91 → 65 MB). Rodados localmente: o build de release, o `.tar.gz` e o `.deb` (20 MB, abre a partir da pasta extraída). Só o CI confirma: o `.zip` e o instalador Inno Setup do Windows e o upload no GitHub Release. Registro e relatório de erro: `uaifoot.log` na pasta de dados (desktop), últimas 300 linhas em memória (desktop e web), relatório gravado no pânico; `relatorio::gravar()` é a API do botão "Enviar relatório" (fase 4). ~~Nota: o AD-13 diz que o `data-builder` não entra na distribuição; o "Importar do Brasfoot" pediu o contrário, e o AD precisa ser atualizado.~~ (feito, frente RL: AD-13 alinhado ao `release.yml`; o `.zip` e o instalador agora são conferidos no CI)
- ~~**(auditoria)** Site web: CSP por `<meta>` e aviso de versão nova com recarga confirmada (AD-13)~~ (feito, frente E9): CSP `script-src 'self' 'wasm-unsafe-eval'` (o arranque saiu para `game/web/main.js`), conferida no Chrome sem bloqueio; o service worker novo espera e o jogo mostra o aviso no toast fixo, cujo clique ativa a versão e recarrega. ~~Falta ainda do AD-13: cada release em `/vX.Y.Z/` com a raiz redirecionando.~~ (feito, frente RL)
- ~~Nomes de competição no pack real: confirmar acentos ("Série D" e outros)~~ (feito, frente X: as Séries já vinham com acento; "Divisao" e "1º Divisão" viraram "Nª Divisão"). ~~Sobra: o pack de exemplo ainda diz "Eliminatorias" (mudar muda o `pack_id` e os dourados).~~ (feito, frente DP)

---

## 4. Decisões em aberto

- ~~Alvo web e celular~~ e ~~protocolo `GameClient`~~: **decididos em 15/12/2026** (AD-29). Web = Bevy em wasm no GitHub Pages; celular só pelo navegador (PWA); saves no IndexedDB com exportar e importar; `uaifoot-web` e `GameClient` aposentados com o `app/`. Itens em "Web e celular" abaixo.

- ~~Vários técnicos humanos no mesmo save~~: **não objetivo** (15/12/2026), registrado em "Fora de Escopo" do PRD v1.1.0.

## 4.0 Web e celular (AD-29)

| Pri | Item |
|---|---|
| ~~P1~~ | (feito) Build wasm, armazenamento por alvo, CI do Pages, arranjo de celular, PWA |
| P1 | Ativar o GitHub Pages no repositório (Settings → Pages → fonte "GitHub Actions") antes do primeiro push na `main` |
| ~~P2~~ | (feito, frente E9) `wasm-opt -Oz` no `scripts/build-web.sh`: wasm 72 → 39 MB (41,0 MB em bytes), download do site 12,0 MB com gzip. O pack de exemplo embutido é 4,3 MB (0,4 MB com gzip): carregar sob demanda não compensa; voltar a isso com o pack real ou se o celular pesar (`[profile.web]`) |
| ~~P3~~ | (feito em 16/12/2026, frente A) Remover `crates/web` e o `GameClient` junto com o `app/` (seção 6) |

## 4.1 Vindo da comparação com o Brasfoot (`Docs/comparacao-referencias.md`)

Já registrado no planejamento em 15/12/2026:
- PRD v1.1.0: corrigido o número "224 países e 8.396 clubes" e criados os FR-51 a FR-56.
- `epics.md`: critérios da 17.2 (hash da base, cadeia de patches, relatório de cobertura) e da 17.3 (formatos completos de `.cfg`/`.ces`, `vid`, `tid`, `hash`, força por divisão e país, todos os erros no resumo); 17.4 reescrita.

Falta criar stories e implementar:

| Pri | Item | Ref. | Encaixe |
|---|---|---|---|
| ~~P1~~ | ~~Importador de base I1 a I7~~ (feito) | story 17.3 | épico 17 |
| ~~P2~~ | ~~Competições opcionais por save no Novo jogo (feito, frente F)~~ | FR-51 | com a story 18.1 |
| ~~P2~~ | ~~Empréstimo bancário~~ (feito) | FR-52 | story 10.8 |
| ~~P2~~ | ~~Candidatar-se a vagas abertas~~ (feito) | FR-53 | épico 14 |
| ~~P2~~ | ~~Histórico de confrontos no pré-jogo e ranking de assistências (feito, frente H)~~ | FR-54 | UI + story 8.3 |
| ~~P3~~ | ~~Áudio mínimo com volume e opção de desligar (feito, frente H)~~ | FR-55 | Configurações |
| ~~P3~~ | ~~Treino delegado ao auxiliar; renovação automática de contratos~~ (feitos) | FR-56 | épicos 10 e 11 |
| ~~P1~~ | (feito) Campo 2D fiel à escalação: discos pela formação e postura da Tática, lance no lugar coerente com a função (lateral não chuta do centro da área), passes por setores vizinhos até o autor, regras visíveis | FR-64, FR-49 | `game/src/pitch.rs` (+ assistência no evento de gol, opcional, no `core`) |
| ~~P2~~ | (feito) Patrimônio do técnico: salário e bônus creditados por mês; pagam cursos de licença (sempre o técnico), taxa anual da licença enquanto empregado e multa rescisória | FR-57 | épico 14 |
| ~~P2~~ | ~~Ranking de seleções (potes dos sorteios) (feito, frente H)~~ | FR-59 | épico 5 |
| ~~P3~~ | ~~Pênalti interativo na disputa ao vivo (feito, frente H)~~ | FR-58 | UI ao vivo |
| ~~P3~~ | ~~Torneio amistoso criado pelo usuário (feito, frente H; os amistosos avulsos da 10.6 já existem)~~ | FR-60 | story 10.6 |
| ~~P3~~ | ~~Multar jogador~~ (feito) | FR-61 | épicos 10 e 11 (FR-26, FR-30) |
| ~~P3~~ | ~~Aposentar jogador com sucessor (feito, frente H)~~ | FR-62 | story 10.2 |
| ~~P3~~ | ~~Status de estrela~~ (feito) | FR-63 | épico 11 (FR-30) |

Story 17.4 (save do Brasfoot) passou a experimental, depois do 1.0.0 (decisão de 15/12/2026).

## 4.2 Plano das próximas rodadas

Cada frente é um agente em worktree próprio, com a skill `game-loop`, rodando `./scripts/gates.sh`. A junção é feita uma frente por vez: `FORMAT_VERSION` sobe uma vez por junção e os dourados são regenerados ali (regras no `CLAUDE.md`). As frentes A a E (quarta rodada) já foram juntadas.

### Quinta rodada (feita, save v50)

| Frente | Escopo | Mexe em | Pode rodar junto? |
|---|---|---|---|
| **F. Países ativos** | épico 18 (18.1 a 18.4: países ativos no Novo jogo e no `World`, virada por competição, carreira e mercado entre países, desempenho e migração 1.0.0→1.1.0) e FR-51 (competições opcionais por save) | core (`world`, `competitions`, `mercado`), engine, game (assistente) | sim; junta por último, é a maior |
| **G. Editor e migração** | épico 15, stories 15.1 a 15.5: abrir, editar clubes, jogadores e competições, exportar e criar save; migração de saves com backup | engine (`pack_editor`), save (`migration`), game (tela Editor) | sim; quase não toca o core |
| **H. FRs avulsos** (feito, save v49) | FR-54 (confrontos no pré-jogo e assistências), FR-55 (áudio), FR-58 (pênalti interativo), FR-59 (ranking de seleções), FR-60 (torneio amistoso do usuário), FR-62 (aposentar com sucessor) | core (`national`, `gestao`), engine, game | sim; conflitos só de acréscimo |

### Sexta rodada (feita, save v53; a K vai para os fechamentos, depois da 15.6)

| Frente | Escopo |
|---|---|
| **I. Mercado estendido** (feito, save v52) | épico 19 (19.1 leilão, 19.2 peneiras) e o mercado parado da IA (causa: o livre não envelhecia nem se aposentava; `financas_vinte_temporadas` passa, com o piso da bilheteria da divisão 3 baixado de 10% para 5%); falta: o usuário leiloar os próprios jogadores, peneira nos clubes da IA, reputação real do clube na chance de estrangeiro |
| **J. Continentais globais** (feito, save v51) | story 20.1 (Champions e demais confederações), depois do épico 18; falta: continentais no pack importado (épico 9 ou seção 7), fase de grupos (mais clubes gerados), ordem das ligas por coeficiente |
| **K. Migração 1.0.0→1.1.0** | a parte da 18.4 que sobrar da frente F, com teste de save 1.0.0 aberto na 1.1.0 |
| **L. Lacunas da UI (auditoria)** (feito, save v53; falta: gols, lesões e cartões como filtro do Feed, pois não ficam em `world.eventos`) | P1 da seção 1: ficha completa no assistente (seleção-alvo, formação, pretensões, apresentação, posição); escolher e importar pack (16.3) e pack embutido no desktop; negociar e recusar propostas; renovação, aumento e demissão na Carreira; convocação própria e escolha da partida; feed com filtros (8.9); número de camisa; treino delegado (FR-56) |
| **M. Jornadas no `game/` (auditoria)** (feito: UJ-1, 2, 3 e 5 passam; UJ-4 e renovar em 2 cliques ignorados à espera da frente L; teste wasm em `game/tests/determinismo_wasm.rs`) | e2e das UJ-1 a UJ-5 e regra dos 2 cliques no host Bevy (6.18, 7.10, 8.10); mover o teste wasm de determinismo de `crates/web` para o `game/` ou para um crate de teste (1.9, AD-15) |

### Achados na junção da sexta rodada

- ~~**UJ-3 sensível à seed (pós 20.1):**~~ (resolvido pela frente N) com a seed 42 a temporada fecha sem demissão; com a 7, depois da demissão chegam só 2 propostas (o PRD pede 3 a 5). O teste passou a usar a seed 13 e aceita a demissão no meio do avanço. ~~Falta conferir se as 2 propostas são um bug do motor~~ (frente MK: não reproduz, 14 sementes dão de 3 a 5). Falta tornar a demissão da UJ-3 determinística (piorar o time de propósito, não só trocar posições).


### Sétima rodada (feita, 16/12/2026, save v53)

| Frente | Escopo |
|---|---|
| **N. Jornadas e bugs** (feito: UJ-1 a UJ-5 e os 2 cliques passam sem `#[ignore]`; bugs corrigidos: proposta encerrada ficava pendente, amistoso FIFA criado no dia do jogo, convocação confirmada seguia pendente na Caixa) | UJ-3 determinística e a causa das só 2 propostas; UJ-4 por cliques; Renovar na linha do Elenco (2 cliques) |
| **O. Parciais** (feito: 16.1, 16.2, 17.1, 17.3, 17.5; 10.10 com a medida pronta, mas reprovada) | 10.10, 16.1, 16.2, 17.1, 17.3 e 17.5 |
| **P. Táticas portáveis** (feito) | 21.3; falta: download e seletor de arquivo na web, escolher entre vários arquivos; o arquivo guarda os `PlayerId` como preferência opcional: se o jogador estiver no elenco, vai para aquela posição (decidido em 16/12/2026; registrar a exceção no AD-26) |

Depois, uma frente só, em sequência: 21.4 (idioma: mexe em todos os textos do `game/`) → 15.6 (congela o formato 1.0.0) → K (migração 1.0.0→1.1.0) → 19.3.

### Achados da sétima rodada

- **Nível das ligas cai com o tempo (10.10):** no pack de amostra (seed 42) as divisões 1 a 3 vão de 69/66/64 em 2027 para 58/56/52 em 2047, fora da faixa de ±4 da spec. **Resolvido em 16/12/2026** (frente R2): a idade e o treino formam só até os 23, jogar faz o atleta subir até a aposentadoria e o regen começa 22 pontos abaixo do potencial; a faixa passou a ±5 por decisão do usuário (os desvios que sobravam eram de +5 nas seeds 1 e 7). O `financas_vinte_temporadas` continua ignorado no CI (143 s em release).
- **Importar do Brasfoot no `game/`:** chama o binário `data-builder` (o AD-29 não deixa o `game/` depender dele); num jogo distribuído ele precisa estar ao lado do executável, no PATH ou em `UAIFOOT_DATA_BUILDER`. ~~Sem barra de progresso real nem Cancelar.~~ (Cancelar e barra por etapa já existem; frente FE: países e imagens escolhidos)
- ~~**PNGs por nome de clube:** dois clubes com o mesmo nome dividem o escudo~~ (feito, `1c25770`; teste no importador na frente DP); na tela inicial, antes de abrir um save, o escudo sai só com as cores.

### Oitava rodada (feita, 16/12/2026)

| Frente | Escopo |
|---|---|
| **Q. Idioma** (feito: pt-BR, inglês e espanhol, 1.308 textos; falta: erros do motor e do IndexedDB em pt-BR, datas e moeda fixas, sem revisão por falante nativo, decidido em 16/12/2026) | 21.4: catálogo de textos do `game/`, opção de idioma |
| **R. Nível das ligas** (feito, save v54: regen começa em 72% do potencial, treino só soma até os 23 anos, livre aposentado não é reposto, IA busca reforço até 2 acima da média; seed 42 passa com +4 nas divisões 1, 2 e 5; seeds 1 e 7 deixam a divisão 5 a +5. Decidido em 16/12/2026: o limite de treino aos 23 vale também para o clube do usuário, **mas jogar faz o atleta subir de nível até se aposentar, se ainda tiver espaço até o potencial** (falta implementar, e depois rodar de novo o teste de 20 temporadas); a divisão 5 conta como liga na spec; o mínimo de 5% de bilheteria na divisão 3 fica.) | 10.10: achar e corrigir a queda de nível em 20 temporadas |

Depois, uma frente só, em sequência: ~~15.6 (congela o formato 1.0.0) → K (migração 1.0.0→1.1.0) → 19.3~~ (feito em 16/12/2026, save v55: o formato 54 é o 1.0.0 e o 55 é o 1.1.0, que acrescenta `formatos_anteriores`; dourados `save-1.0.0` e `save-1.1.0` congelados; tela Sobre é um cartão em Configurações; `uaifoot sim` migra saves antigos. Falta: o `replay` da CLI não migra; a migração não confere o `content_hash` do save antigo; o benchmark de 8 países segue `#[ignore]` fora do CI; a versão do jogo segue 0.1.0 até o release do Épico 9. **Decidido em 16/12/2026: o 1.0.0 é a primeira versão liberada** (o formato que sair no release do Épico 9); como nada foi liberado ainda, o par 54 = 1.0.0 / 55 = 1.1.0 é artificial e deve ser revisto. Adiantado em 16/12/2026: o par artificial saiu na junção da frente G (save v56); sobra para o release congelar o dourado do formato que sair e começar a cadeia por ele, item 5 de "Depois, em ordem". Decidido em 16/12/2026: a migração mantém o recorte de países do save.)

### Nona rodada (planejada em 16/12/2026): Core da seção 5, sem UI/UX

Entra tudo da seção 5.2 que não mexe em UI/UX: as fases 0, 0b e 0c, os itens de desempenho da fase 2 (`parallel` no desktop e `home_view` uma vez por redesenho) e as sobras dos relatórios Rust. Um aviso que já existe (o toast de `fail()`) pode ser reaproveitado, mas nenhuma tela muda. A fase 0d (imagens sob demanda) vai junto com o Épico 9, porque mexe nos mesmos `pack_pngs` e `load_pngs` dos escudos reais. Tudo por subagentes em worktree, com `./scripts/gates.sh`.

| Frente | Escopo | Mexe em |
|---|---|---|
| **S. Saves e testes confiáveis** (sozinha, primeiro) | **Fase 0:** autosave do avanço avisando quando falha, `.bak` só com save que decodifica, `sync_all` antes do `rename`, `abort` no IndexedDB, fatia por byte do assistente, lints `deny` no `game/`. **Fase 0b:** `opt-level` nos perfis de teste, nome de técnico único e limpeza de `/tmp/uaifoot-testes-*`, `--locked`, `#[ignore]` no limite de 3 s e na sonda | `engine/storage`, `game/src/career.rs`, `game/src/web.rs`, `Cargo.toml` e `game/Cargo.toml` |
| **T. Desempenho do motor** | **Fase 0c** completa, até o `uaifoot bench --pack brasfoot-bra.uaipack --check-budgets` passar. Também: os 13 laços que percorrem todos os jogos todo dia (indexar por data), a agenda recalculada todo dia, `uaifoot-engine/parallel` no desktop com a pool com 75% das threads disponíveis (decisão de 16/12/2026: 18 de 24), e `home_view` e o resumo do dia uma vez por redesenho. Os dourados de determinismo não podem mudar | `core/career`, `core/mercado`, `engine/session`, `engine/views`, `save/format` |
| **U. Testes do motor** | os 114 `assert!(x.is_err())` trocados por `matches!` com o motivo (primeiro mercado, gestão e carreira); proptest em `uaifoot-rules`, no livro-caixa (`core/src/gestao/financas.rs`) e em `leilao::proximo_lance`, com `checked_*`; `gates.sh` testando o `core` sem a feature `parallel` | testes de `crates/`, `scripts/gates.sh` |
| **V. Robustez e memória** | as views devolvem o erro em vez de `.ok()` (o `career.rs` propaga; mostrar na tela fica para a seção 5); um formatador de dinheiro só, com a saída igual; dividir `apply` e `act` sem mudar o comportamento; no wasm, packs e saves sem cópias inteiras a cada leitura; nomes guardados uma vez só; `strip = false` no release | `engine`, `game/src/career.rs`, `game/src/web.rs`, `game/Cargo.toml` |

**Ordem:** a S sozinha primeiro, porque os perfis de teste aceleram as outras e ela mexe nos mesmos arquivos que a V. Depois a T, a U e a V em paralelo, criadas da branch já com a S. A junção vai na ordem U → V → T, porque a T é a maior e a que precisa conferir o determinismo. Se "nomes guardados uma vez só" mudar o formato do save, o `FORMAT_VERSION` sobe na junção da V.

**Fica fora (é UI/UX):** cancelar a importação do Brasfoot, mostrar o erro das views na tela, e dividir o `screens.rs`.

#### Frente T em detalhe: desempenho e threads (plano de 16/12/2026)

As frentes S, V e U já entraram (`80cac56`, `f5d38a0`, `3ddcef0`). Falta a T. Os números vêm de `Docs/revisao-rust-desempenho-2026-12-16.md` e de uma medição nova, feita em 16/12/2026 com o pack bra e o binário de release da manhã.

> **Decisão de 16/12/2026: o motor usa sempre 75% das threads disponíveis** (arredondado para baixo, mínimo 1): 18 num processador de 24 threads, 6 em 8, 3 em 4, 1 em 2. Vale para o jogo desktop e para o padrão da CLI (`sim`, `bench`, `calibrate`) quando não se passa `--threads`. O resto fica para o Bevy e para o sistema. No wasm continua 1 (AD-10).

**Resposta curta sobre threads:** o core já roda em paralelo (AD-10: `par_map_sorted` em `core/src/parallel.rs`, usado nas partidas do dia, nas etapas do ciclo, no minuto ao vivo e na IA do mercado). Só o `game/` não liga a feature. Mais threads, porém, não resolvem: de 1 para 24 threads a temporada só cai 10%, porque ~89% do tempo é serial. O ganho vem primeiro de tirar as varreduras quadráticas e as cópias, e só depois de ligar as threads no desktop.

| Pack bra, `uaifoot bench` | 1 thread | 4 threads | 24 threads | Teto NFR-1 (desktop) |
|---|---|---|---|---|
| Dia cheio | 261 ms | 171 ms | 156 ms | 100 ms |
| Temporada | 50,7 s | 44,3 s | 45,6 s | 30 s |
| RSS | 260 MiB | 361 MiB | 495 MiB | 1 GiB |

`perf` da temporada com 1 thread: ~28% em `btree::Iter<MatchId, Fixture>` (o `jogos_do_clube` do carrossel), ~25% em `malloc`/`free`/`memmove` (clone e drop do `World` e dos `Vec<PlayerMatchRating>`, `Vec<TraitId>` e `String` dentro dele), e o resto espalhado (`exigencia` 4,6%, `forca_efetiva_posicao` 2,7%, `Treinos` 1,9%, ordenação dos comandos 1,7%).

**Regras para todos os passos:**

- Os dourados de determinismo **não mudam**. `tests/determinism.rs` (1 × N threads) e os golden saves ficam verdes em todo commit; se um passo mudar o hash, ele está errado.
- Nada de `rayon` direto, `Mutex` ou `HashMap` no core (AD-1, AD-10, lints de arquitetura). Paralelismo só por `par_map_sorted`, com a entrada em ordem de ID e o RNG vindo do `SeedTree` de cada entidade.
- Um commit por passo, com o antes e o depois do `uaifoot bench --pack ~/Downloads/Brasfoot/uaipacks/brasfoot-bra.uaipack --threads 1` na mensagem (3 rodadas; o ruído é de ~10%).
- `./scripts/gates.sh` verde ao fim de cada passo.

**Passos, em ordem:**

| # | O quê | Onde | Como | Ganho esperado | Risco |
|---|---|---|---|---|---|
| **T0** | Pré-requisitos e linha de base | toolchain; `Docs/revisao-rust-desempenho-2026-12-16.md` | O `rustc` do PATH é o 1.93.1 do sistema e não o 1.100.1 do `rust-toolchain.toml` (o `cargo build` falha): usar o `rustup` antes de tudo. Registrar a linha de base com 1 e 4 threads e um `perf record -g` com `RUSTFLAGS=-Cforce-frame-pointers=yes`, para o call graph sair inteiro (sem isso as cópias aparecem sem quem as chamou) | — | — |
| **T1** | Carrossel de técnicos: uma passada por dia, não uma por clube | `core/src/career/confidence.rs:34` (`jogos_do_clube`), `career/ai_coaches.rs:46-66`, `confidence.rs:286` (contrato do usuário) | Antes do laço de clubes, uma passada única por `world.partidas` que agrupe os jogos encerrados por clube (`BTreeMap<ClubId, Vec<Jogo>>`, já na ordem `(data, MatchId)` que o código usa hoje). `confianca_do_contrato` recebe a fatia do clube em vez de varrer. Na mesma mudança, o contrato vigente por clube vem de um mapa montado uma vez, e não de uma varredura de `world.contratos` por clube (`ai_coaches.rs:54-57`) | −25 a −30% da temporada | baixo |
| **T2** | `regras_do_clube` calculado uma vez por dia | `core/src/mercado/ofertas.rs:114`, chamado por `janela_do_clube` | Montar `BTreeMap<ClubId, RegrasMercado>` uma vez no começo do `MercadoDia` e passar adiante; a função atual vira a que monta o mapa | pouco no bra; −31% no pack full | baixo |
| **T3** | Os jogos de hoje como dado do dia | `partidas_do_dia` (`calendar.rs:514`), `living_world/recovery.rs:126`, `mercado/sistema.rs:677`, `gestao/financas.rs:720`, `gestao/estadio.rs:730`, `mercado/ofertas.rs:338` (`barrado_na_competicao`), `mercado/satisfacao.rs:117` (`minutos`) | `partidas_do_dia` vira a única varredura do dia, e os sistemas que filtram "hoje" usam o resultado. `minutos` e `barrado_na_competicao` contam todos os jogadores numa passada só. Um índice `Date → Vec<MatchId>` no `World` só se o perf ainda mostrar a varredura depois disso (precisa ficar coerente em todo `Command` que mexe em `partidas`, com proptest comparando índice e varredura) | −5 a −10% | baixo (médio se precisar do índice) |
| **T4** | Notas sem cópia | `core/src/competitions/calendar.rs:507` (`notas`), `:501` (`regras`), `core/src/apply.rs:311` | `notas: Arc<[PlayerMatchRating]>` (serde com a feature `rc`); o postcard serializa igual ao `Vec`, então o formato do save e o `content_hash` não mudam. `regras: String` por jogo vira o id do conjunto, se o formato deixar (senão fica para a próxima subida de `FORMAT_VERSION`) | ~−8% | baixo |
| **T5** | Tabela ao vivo sem clonar o `SimState` | `engine/src/views/competitions.rs:599` | Clonar só o registro da liga e calcular a tabela sobre ele | 29 → < 1 ms por minuto ao vivo | baixo |
| **T6** | `save()` serializa uma vez só | `engine/src/session.rs:532`, `save/src/format.rs:50,64` | `encode` recebe `&SimState`; o hash sai do mesmo `raw` que é gravado. Mesmos bytes, mesmo formato | 105 → ~40 ms por autosave | baixo |
| **T7** | **Threads no jogo desktop** | `game/Cargo.toml`, `game/src/main.rs` | `uaifoot-engine` com `features = ["parallel"]` e `rayon` só em `[target.'cfg(not(target_arch = "wasm32"))'.dependencies]`. No `main` nativo, `rayon::ThreadPoolBuilder::new().num_threads(threads_do_motor()).build_global()` antes do `App`, com **75% das threads disponíveis** (decisão acima): `max(1, available_parallelism() * 3 / 4)`. A conta mora num lugar só, por exemplo `uaifoot_engine::threads_do_motor()` (o `std::thread` é proibido só no core; no wasm `available_parallelism` falha e dá 1), e a CLI usa a mesma função no lugar do `None => 0` (`cmd_sim.rs:367`, `cmd_bench.rs:150`, `cmd_calibrate.rs:125`). O wasm fica igual. Conferir que o `cargo build --target wasm32` do `game/` não puxa o `rayon` | −45% no dia cheio; ~−17% na temporada; +~190 MiB de RSS com 18 threads (pack bra) | baixo |
| **T8** | Medir de novo e decidir o clone diário do `World` | `engine/src/session.rs:201,354,411` (`ponytail:` do dia atômico) | Bench com 1 e 4 threads e perf. **Se o clone + drop ainda passar de ~20% do dia**, trocar o clone inteiro: o caminho preferido é pôr em `Arc` os campos grandes que o dia comum só lê (ex.: o histórico de partidas encerradas da temporada), clonando só o que muda. Desfazer por comando ou estruturas persistentes (dependência nova) só com outra medida que justifique | até −30% do dia | médio |
| **T9** | Mais paralelismo dentro dos sistemas, **só se** o bench ainda falhar depois de T8 | `gestao/treino.rs` (`Treinos`), `living_world/recovery.rs` (`DailyRecovery`), `mercado::ia::dia` (9,9% no bra), o laço do carrossel depois de T1 | Trocar o laço por clube por `par_map_sorted` sobre os clubes em ordem de ID, devolvendo os comandos de cada um; o `apply` continua serial (é ele que garante o determinismo e é o limite natural do ganho). Ordenação dos comandos (~2–6%): se as `OrderKey` forem únicas, `sort_unstable_by_key`; se não, fica como está | depende de T8 | baixo |
| **T10** | A UI não espera a simulação (NFR-1), **só se** o p95 do dia com o pack bra ainda passar de ~33 ms (2 quadros) no desktop | `game/src/career.rs:1501` (`advance_day`), `main.rs:2061` (avanço por quadro) | No nativo, o avanço roda numa thread do host (`std::thread` + canal, ou `AsyncComputeTaskPool`) com "Simulando…" na tela; exige `GameSession: Send`. No wasm continua um dia por quadro (AD-10), e o ganho de lá vem de T1 a T6 | quadro sem travar | médio |

**Pronto quando:**

- `uaifoot bench --pack brasfoot-bra.uaipack --check-budgets` (padrão de 75% das threads; 18 nesta máquina) passa **em 3 rodadas seguidas** (dia cheio ≤ 100 ms, temporada ≤ 30 s, RSS ≤ 1 GiB; o teto passou a 8 GiB no PC e 2 GiB na web em 17/12/2026);
- `uaifoot bench --pack brasfoot-bra.uaipack --wasm --check-budgets` continua passando (500 ms, 120 s, 512 MiB; o teto de RAM passou a 2 GiB em 17/12/2026);
- os dourados de determinismo e os golden saves estão iguais aos de antes da frente, e o `gates.sh` está verde;
- a tabela de números do topo desta subseção é refeita com o resultado e copiada para a revisão de desempenho.

**Fica fora:** threads no wasm (AD-10; precisaria de COOP/COEP, que o GitHub Pages não dá sem `coi-serviceworker`), `apply` em paralelo, `opt-level = "s"` (ver a seção 5.2) e o pack full jogável (depende de T1 a T3, mas a meta dele fica para a seção 7).

**Como rodar:** T1 a T6 e T8/T9 mexem no core e na engine, então vão em sequência numa worktree. A T7 só mexe no `game/` e pode ir em paralelo numa segunda worktree, criada da mesma base. A junção é T7 → resto; se o T4 ou o T8 mudarem o formato, o `FORMAT_VERSION` sobe uma vez na junção.

#### Frente T2 feita (16/12/2026): a frente T está concluída

Juntada em `1547575`. `uaifoot bench --pack brasfoot-bra.uaipack --check-budgets` passa 3 vezes seguidas com o padrão de 75% das threads (18): dia cheio 49–51 ms, temporada 9,5–9,7 s, RSS 396–406 MiB (conferido de novo na junção: 50 ms, 9,7 s, 406 MiB). Com 1 thread: 135 ms e 13,7 s. `--wasm --check-budgets`: 134 ms, 13,6 s, 188 MiB. Dourados e golden saves iguais em todo commit. Corrigidos os 3 problemas do `9a25493` (cópia nas ações do usuário, volta ao último save se o replay falhar com `EngineError::DesfazerPeloSave`, teste `erro_com_log_cheio_devolve_o_estado_de_antes`); `threads_do_motor()` com 75% no `game/` e na CLI; `lembrar` fora do `Mutex`; T3; ordenação por chave (`memmove` 16,9% → 7,3%); T9 no `MercadoDia` e no `Treinos`. O item do `JanelasDoDia` já era montado uma vez por dia (leitura errada do diff). Falta: `Box` nas variantes grandes do `Command` (~7%); T10, porque o pior dia ainda leva ~49 ms com 18 threads (acima de 2 quadros), mas o p95 não foi medido.

#### Validação da worktree da frente T (16/12/2026)

A worktree `.claude/worktrees/agent-aec6250b12a4dad41` (branch `worktree-agent-aec6250b12a4dad41`, 7 commits sobre `3ddcef0`, sem nada pendente) foi conferida contra o plano acima. `./scripts/gates.sh` passa com o toolchain 1.100.1: fmt, clippy, 783 testes, 362 no core sem `parallel` e 40 no `game`. **Ainda não foi juntada.**

| Pack bra, `uaifoot bench` | `feat/ui-bevy` | worktree, 1 thread | worktree, 4 threads | worktree, 18 threads | Teto |
|---|---|---|---|---|---|
| Dia cheio | 261 ms (1 thr.) / 171 ms (4 thr.) | 181–185 ms | 96–111 ms | 81–103 ms | 100 ms |
| Temporada | 50,7 s / 44,3 s | 16,6–16,8 s | 13,9 s | 13,3–14,4 s | 30 s |
| RSS | 260 / 361 MiB | 189 MiB | 253–262 MiB | 443–462 MiB | 1 GiB |
| `--check-budgets` | falha | — | falha por 11 ms em 1 de 3 rodadas | o dia cheio passa do teto em 1 de 3 rodadas | |
| `--wasm --check-budgets` | passa | passa (272 ms, 18,5 s) | | | 500 ms, 120 s |

| Passo | Commit | Situação |
|---|---|---|
| T1 | `c8b799a` | feito; mesma ordem dos jogos de antes |
| T2 | `a38121f` | feito, mesma semântica. **Ajustar:** em `mercado/ia.rs` o `JanelasDoDia::new` roda dentro de `intencao`, uma vez por clube; montar uma vez antes do `par_map_sorted` (`ia.rs:245`) e passar adiante |
| T3 | — | **falta** |
| T4 | — | dispensado: o T8 tirou o clone diário |
| T5 | `e02aa9a` | feito |
| T6 | `1c1f089` | feito, com teste que compara os bytes com `SaveFile::new` + `encode` (save no fim da 2ª temporada: 194 → 124 ms) |
| T7 | `e496ce8` | feito com `min(núcleos, 4)`. **Ajustar:** trocar pelos 75% da decisão acima e levar a mesma conta à CLI |
| T8 | `9a25493` | feito: o dia roda no próprio mundo e, em erro, volta pela base ou pelo replay do log. **Tem problemas, abaixo** |
| extra | `6ddf335` | `home_view`, bloqueios e resumo do dia uma vez por redesenho (item da fase 2 da seção 5.2) |
| T9, T10 | — | não feitos |

**Corrigir antes de juntar (`9a25493`, `engine/src/session.rs`):**

1. **Importante: erro do usuário pode congelar o jogo.** O `DefinirEscalacao` do pré-jogo (`session.rs:203`) também passa por `no_lugar`; uma escalação recusada pelo `apply` ou que "não começa" desfaz pelo replay do log inteiro desde o último save. O `autosave_dias` aceita até 65535 (só o 0 é recusado), então podem ser semanas ou meses de jogo a ~150 ms por dia. **Correção:** nesse caminho, que é uma ação rara do usuário, manter o clone do mundo (~30 ms); só `advance` e o fim do dia ao vivo ficam sem cópia.
2. **Se o replay também falhar, o estado fica pela metade.** O erro devolvido é o do replay, o que contradiz o "em caso de erro o estado não muda" de `advance`. Antes não acontecia.
3. **Nenhum teste cobre o desfazer.** `no_lugar` e `reaplicar` não aparecem em teste. Falta um com o log já com entradas que provoque um erro de escalação no pré-jogo e confira que o `content_hash` não mudou.

**Menor:** `Career::lembrar` (`game/src/career.rs`) calcula o valor com o `Mutex` travado; hoje é seguro (nada lá dentro chama outro método com cache), mas uma chamada aninhada no futuro travaria o jogo.

**Para o dia cheio passar com folga** (perf da worktree, temporada com 1 thread): `memmove` 16,6% (hipótese: a ordenação de `(OrderKey, Command)` move o enum `Command` inteiro a cada troca; confirmar com frame pointers), `forca_efetiva_posicao`, `MercadoDia` e `apply_stage_batch` com ~4,6% cada, `exigencia` 4,4%, `Treinos` 3,7%, ordenação dos comandos 3,7%. Candidatos: T3, a ordenação mais barata (ordenar índices, ou `Box` nas variantes grandes do `Command`) e o T9 no `MercadoDia` e no `Treinos`.

### Plano a partir da nona rodada (16/12/2026)

Decisões de 16/12/2026: a licença C no começo é a experiência desejada; o teto da escala sai da medição com screenshots (fase 3 da seção 5.2); navegação de pastas pelo diálogo nativo (`rfd`); o `app/` pode ser removido na limpeza; as traduções não precisam de revisão por falante nativo. A migração 1.0.0→1.1.0 **mantém o recorte de países do save** (`Recorte::paises_ativos`; vazio = todos os do pack), sem preencher com o país principal: o campo já existia no 1.0.0 e mudar quebraria o replay.

> A tabela da seção 1 ainda lista P1 que a frente L marcou como feitos (negociar e recusar propostas, convocação, ficha completa, número de camisa, treino delegado): conferir no código antes da fase 4.

| Fase | Conteúdo |
|---|---|
| **1. Em andamento (Core)** | **T2** (correções da T, `--check-budgets` 3 vezes seguidas), **W** (erro de importação e fase 0d), **X** (packs e importador: virada europeia, divisões estrangeiras, `minima_por_divisao`, cotas, `unpack`, acentos), **Z** (~~`replay` migrando~~ feito, `content_hash` na migração, motivo do "contra si mesmo") |
| **2. Depois da T2 (Core; mudam os dourados, uma por vez)** | **R2**: evolução por jogo até a aposentadoria e o teste de 20 temporadas. **G**: seed 0 em clima, shows e patrocínio; IA faz obras; prêmio por torneio; orçamento na virada; torneios de pré-temporada. **M2**: ~~peneira da IA, reputação real na chance de estrangeiro, continentais no pack importado~~ (feitos); IA contrata livres, fase de grupos e ordem por coeficiente, folha do pack mini (plano seguinte). Sem dono ainda: as 2 propostas da UJ-3, escudo por id do clube (não pelo nome), erros do motor e do IndexedDB e datas/moeda por idioma |
| **3. Épico 9 (Core e build)** | dados reais (`fetch`/`build`, escudos com fallback, exclusão); pack embutido e `data-builder` ao lado do executável; conferir os instaladores do CI; CSP, `wasm-opt`, pack sob demanda e `[profile.web]` se o celular pesar; relatório de erro e `tracing` (o botão vai para a fase 4); ativar o GitHub Pages (ação do usuário) |
| **4. Seção 5: UI/UX** (com a `/game-ui-ux`) | fases 1 a 7 da seção 5.2, mais: diálogo nativo para importar e exportar, Cancelar e progresso no Brasfoot, erro das views na tela, texto do dinheiro no feed, Ranking CBF, colunas e filtros salvos (8.1), regulamento e Estaduais (8.2/8.3), amistosos com data e mando, competições sem participação, comparar 3, táticas na web, partida ao vivo (força do reserva, gol contra, IA tática, linha do passe, tabela compacta), celular ao vivo, FR-50 restante, foco nos diálogos, tecla M, filtros de gols/lesões/cartões no feed, dividir o `screens.rs` |
| **5. Seção 6: limpeza** (feito em 16/12/2026, frente A) | remover `app/`, `crates/web`, `bindings` e os jobs de web/E2E/Tauri; AD-27, AD-28 e o mapa do SPINE |
| **6. Seção 7: Brasfoot local** | importar a `AP`, jogar 2 temporadas por pack, `data-builder patch`, ler o Mega-Patch antes, registrar os testes |
| ~~**7. Por último**~~ | ~~o formato 1.0.0 de verdade (tirar o 1.1.0 artificial, adiantado em 16/12/2026; congelar no release)~~ (feito, frente F1, 17/12/2026) |

### Décima rodada (feita, 16/12/2026, save v66)

Resposta à lista de 31 itens do usuário e aos pedidos da noite de 16/12. Juntadas na `feat/ui-bevy`, todas com os gates verdes (958 testes no workspace, 441 no core sequencial, 84 no `game/`).

| Frente | Commit | O que entrou |
|---|---|---|
| CA | `2db6600` | calendário sem buracos, estadual antes do Brasileiro, nome "Brasileiro Série X" (detalhe na seção 2) |
| J2 | `e631f37` (v63) | vagas reais primeiro nas propostas de emprego; escolher qualquer oferta de patrocínio da cota |
| BF | `e374d3f` | fórmulas reais do Brasfoot traduzidas em todos os campeonatos, troféus do pack com padrão quando faltam |
| N | `fd20adc` | nomes realistas por nacionalidade para base e gerados (6% de apelidos no Brasil), sem repetir jogador real do pack |
| T | `6f3a5a1` | tema claro trocável ("Sistema" segue o SO), escala 1,10, casca do compacto e do celular, telas sem corte nos 4 tamanhos, som do gol adversário |
| Q | `1a22442` | clique não se perde (redesenho espera soltar), avanço não trava com jogos seguidos, toast de 2 s, erros do motor com mensagem clara em 3 idiomas (`game/src/erros.rs`) |
| C3 | `e2ed84f` (v64) | propostas de clubes de outros países (cota a partir de reputação 4000), exclusividade negociável de 3 formas, ranking de técnicos por nível e decaimento, clássicos (retrospecto e selo), amistosos no Calendário e sorteados, "Outras competições" com todas as do mundo |
| C1 | `c7fd0bb` (v65) | cartão da competição encerrada no dia, líder garantido (matemática exata), títulos de clube e de técnico no dia, rodada recomeça na temporada nova, ficha da competição só com a edição atual |
| C2 | `156fe0d` (v66) | prêmio por colocação e cotas de copa e continental, folha acompanha a receita, rescisão rara (4 meses insatisfeito, 6 de contrato) e com consequência, metas de patrocínio por competição com o mínimo em texto |
| M | `e5ecb26` | Início (G5), Caixa mestre-detalhe (G13) com 73/73b, Tática no arranjo do protótipo (item 1) e os mesmos componentes no ao vivo (item 11), Elenco uma linha por jogador (item 20), Novo jogo com países por continente, selecionar todos, busca e peso estimado, escudos no campo (item 10), gols por lado no pós-jogo (item 17), ajuda do convite da seleção (item 9) |

Capturas: `Docs/capturas-m-2026-12-16/`. Desvios da M registrados na seção 5.3.

**Abertos da décima rodada:**

- **M2 (telas que faltaram na M; não disparar sem o usuário pedir):** G7 (pré-jogo com camisa), G10 (pós-jogo com Efeitos e fim de temporada), G11 (proposta de contratação), G12 (Carreira com "+"), G15 (salas de troféus 45 e 46); telas 48, 70 a 72b, 77, 79 e 80 a 85; Comparar até 3; selo de E25 e de vaga real nas propostas de emprego; gaveta ao vivo em 270×400 com MEI→MC; troca de atalhos (G8); jornadas das tarefas diárias; capturas do item 17 e do escudo ao vivo; trocar o troféu padrão do cartão da C1 por `ui::trophy`.
- **Packs (frente de dados):** ~~Copa do Brasil, copa e supercopa de cada país, Sul-Americana e continentais secundárias, decisões entre campeões, copas regionais e seleções no pack do Brasfoot~~ (feito, `0ee94d8`, `dbcbe64`, `5d7bb26`, `116fdba`, `025e402`: o full passou de 1053 para 1383 competições e de 458 para 573 taças do Brasfoot). Em andamento: `rivais` em nenhum pack (frente RV). ~~Sobra: clubes "Sem Contrato N" assumíveis no pack completo (conferir); clubes estrangeiros no `brasfoot-bra` (conferir).~~ (feito, frente DP)
- **Paulista e Mineiro reais (Core, muda o save):** ~~decidido em 17/12/2026: fazer~~ (feito, frente FC, save v67).
- ~~**Meta de média de público no patrocínio:** o jogo não guarda o público por partida.~~ (feito, frente MK, save v69)
- **Valores calibrados de memória, a conferir:** premiação da CBF, cotas da Copa do Brasil e da Conmebol (C2); listas de nomes por país (N, montadas de rankings públicos, sem baixar as fontes).
- **Pasta `~/Downloads/Brasfoot/uaipacks/`:** esvaziada às 21:15 de 16/12; packs gerados de novo, cópias `.antes` perdidas.
- **Desvios da T:** sem cabeçalho fixo de tabela (o Bevy não tem `sticky`); a folha "Mais" mostra 14 telas, não 9; a fonte continua Noto Sans (decisão em aberto).

### Décima primeira rodada (feita, 17/12/2026, save v67)

Antes dela, entrou o importador completo do Brasfoot (`a1ba782`). Estas frentes são de core e dados e não mexem em tela. Cada uma roda numa worktree; a junção é uma por vez.

| Frente | Escopo | Muda o save |
|---|---|---|
| **RV** (feita, `57883b2`) | 96 clássicos curados em `crates/data-builder/data/classicos.txt` (39 do Brasil, com UF obrigatória; 57 de fora), casados pelo nome no `convert_to_pack` (Brasfoot e reais), nos dois sentidos, com aviso no resumo e no `cobertura.json`. Brasfoot com todos os países: 95 de 96 (fora Dinamo×Hajduk, pois a base tem dois "Hajduk Split"). Reais BRA: 35 de 39 (dois "América" em MG no Wikidata; Sergipe e Gama fora do pack). Fora de propósito: Mixto×Operário, Botafogo-PB×Treze, clássicos do ES | não |
| **FC** (feita, `af8bf19`, `173ff69`, save v67) | `Pairing::OtherGroups` no core (Paulista pela fórmula 7 com 12 jogos; Mineiro real pela `FORMULA_MINEIRO` = 100, com 3 grupos de 4, os 3 líderes e o melhor 2º na semifinal; ligas com `jogosDentroGrupo = false`) e o acesso pelo playoff (`f.B.BQ` lido no bytecode: os 4 abaixo do acesso direto, com semifinal e final para 1 vaga e só semifinal para 2), reaproveitando as fases `Playoff`/`Knockout`/`Final`. Na base real, em 2 temporadas, os clubes do Paulista fizeram 12 jogos e no Championship de 2027 o Sunderland subiu pelo playoff (`formatos_fc_na_base_real`, 29 min com o pack completo). `financas_vinte_temporadas` passa (154 s) | sim |
| **E9b** (feita) | acesso e rebaixamento da última temporada terminada no `build` dos reais (com `--date 2026-12-17`: caem Grêmio, Internacional, Remo e Chapecoense; sobem Cuiabá, Avaí, Goiás e Vila Nova, estimados pela Série B de 2025; o arquivo de 2026 só tem 277 de 380 placares); o pack lido entrada por entrada (`archive::read_stream`, validador arquivo por arquivo, instalação copiada para um temporário, validada e renomeada); pico ao importar, escolher o pack ou criar o jogo com o `brasfoot-full-assets` de 1.154 MB para 265 MB, no mesmo tempo; no desktop, escolher o pack e criar o jogo numa thread, com o toast "Carregando o pack…" ou "Criando o jogo…". Sobras: o "Abrir" do Editor (`PackEditor::open`) ainda lê o pack inteiro (pico de 1,07 GB); o pack é relido ao começar a carreira (~2 s); voltar ao título durante a criação ainda abre a carreira quando ela termina; o `pack validate` da CLI lê o arquivo inteiro; a Série B não manda ninguém para a C (a C não tem tabela) | não |

**Ordem da junção:** RV → E9b → FC. A FC sobe o `FORMAT_VERSION` e regenera os dourados.

~~**Achado na RV (bug do `a1ba782`, P1):** as eliminatórias de seleções com número ímpar de seleções dão `competitions.invalid_def: numero impar de clubes sem folga prevista` e o pack não fecha. Isso acontece em `data-builder brasfoot --countries BRA` (`eliminatorias-caf-2026`) e no `build` dos reais com países europeus ou vários países (`eliminatorias-afc/caf/conmebol-2030`). Só o Brasfoot com todos os países e os reais com BRA, ARG ou COL sozinhos geram o pack.~~ Corrigido: `selecoes::eliminatoria` agora prevê a folga quando a liga ou o grupo tem número ímpar. O teste `toda_fase_valida_com_qualquer_numero_de_selecoes` varre de 1 a 60 seleções. O `brasfoot-bra` fecha de novo (830 clubes, 2,3 s, 215 MB de pico) e passa no `pack validate`. A E9b tinha corrigido o mesmo defeito cortando a seleção mais fraca; na junção ficou a versão com folga, em que todas jogam.

### Desempenho com o pack full (feita, 17/12/2026, save v68, branch `perf/pack-full`)

Plano em `Docs/plano-perf-pack-full.md`, mais uma Fase 4 de paralelismo. Por fase:
- **Fase 1:** patrocínio, regras sem clone, seleções, ofertas e telas Partidas e Clubes.
- **Fase 2:** `IndicesDoMundo` por etapa, agenda em cache, mercado da IA, pack validado uma vez, dia e autosave fora da thread da tela, e finanças e ranking em paralelo.
- **Fase 3:**
  - mercado, patrocínio e treino semanais para clubes não vistos (`hash(clube) % 7`);
  - treino e recuperação em lote por clube (`AjustarJogadores`);
  - wasm com teto de 2 GB.
- **Fase 4:** validação do pack por temporada, carrossel de técnicos, estádio, virada, os passos do `MercadoDia`, a abertura de ligas e o índice, todos em paralelo e sem trabalho quadrático.

Medição final:
- **Sonda:** `simprobe`, com o pack `brasfoot-full-assets`, 18 threads e seed 42.
- **Versões:** a mesma sonda contra `82b6996` (antes) e contra a branch (depois), rodadas em sequência com a máquina parada.
- **Ritmo do mundo:** a sonda não tem técnico do usuário, então o mundo todo roda no ritmo semanal. Num jogo, o país e as competições do usuário seguem diários, e o ganho fica um pouco menor.

| Cenário | Antes | Depois |
|---|---|---|
| Novo jogo: `pack_countries` + criação (Brasil) | 4,9 s + 5,3 s | 1,3 s + 1,2 s |
| Brasil (1.054 clubes), 365 dias | 13,0 s (35 ms/dia; pior dia registrado 317 ms) | 3,9 s (11 ms/dia; 118 ms) |
| 8 países (2.021 clubes), 365 dias | 30,9 s (85 ms/dia; 1.249 ms) | 9,0 s (25 ms/dia; 250 ms) |
| Mundo inteiro (8.622 clubes), 30 dias | 56,0 s (1º dia do mês 29,9 s) | 6,0 s (1º dia do mês 1,2 s) |
| Pico de RAM, Brasil e 8 países | 1,25 GB e 1,35 GB | 0,78 GB |
| Pico de RAM, mundo inteiro | 1,56 GB | 1,09 GB |
| Web: pico de memória do wasm (Chrome) | sem teto | 976 MB, com teto de 2 GB |

Sobras:
- ~~**Primeiro dia do mês:** passa de 0,1 s no mundo inteiro (1,2 s) e nos 8 países (250 ms).~~ Feito na frente PF: não era o dia 1 (ver abaixo).
- ~~**`instantiate_pack`:** a varredura O(n²) em `generate_foreign_clubs` e `caixas_iniciais`/`contratos_iniciais` ainda em série, uns 300 ms com o mundo inteiro.~~ Feito na frente PF.
- ~~**`Box` no `Command`:** ainda com 240 B.~~ Dispensado na frente PF: `memmove` em 1,0%.
- **Web:** falta validar no Firefox e no celular, e numa temporada longa no navegador.

### Plano seguinte: décima segunda rodada (core, em sequência)

Ainda de core e dados, sem tela, numa ordem que evita conflito. As frentes de dados e de mercado rodam juntas; a de release fica por último.

1. **Frente MK (mercado e finanças, muda o save)** (feita, save v69; `financas_vinte_temporadas`, seed 42: 2 de 262 clubes no vermelho (antes 4), nenhum em crise, 78 metas de média de público em vigor, 345 livres contratados nas 2 últimas temporadas):
   - ~~a IA contrata livres: o banco de livres está fora da faixa de força dos elencos~~ (já resolvido em `0e2fe8c`: o livre vale até 5 pontos sob a média e até a idade de veterano mais 2; conferido em 17/12 no `financas_vinte_temporadas`, seed 42: 346 livres contratados nas 2 últimas temporadas);
   - ~~a folha do pack mini é ~13 vezes a cota de TV~~ (já resolvido em `0e2fe8c`: a liga de Valdória é a divisão 1; `pack_mini_folha_cabe_no_teto_da_ia` passa);
   - ~~a verba mínima do contrato do técnico (FR-27)~~ (feito: `FinancasClube::verba_garantida`, a verba do contrato do técnico do usuário reposta na assinatura e em cada virada, gasta por compras e luvas e válida com o contrato em vigor; a verba do dia é a maior entre a regra do caixa e ela; os contratos da IA não garantem verba);
   - ~~o público guardado por partida, para a meta de média de público do patrocínio~~ (feito: `Fixture::publico` gravado junto da bilheteria, `ClubStats::publico_casa`/`jogos_com_publico` no resumo da temporada e a meta `TipoMeta::MediaPublico` na liga, 5% acima da média em casa da temporada anterior);
   - ~~conferir se as só 2 propostas da UJ-3 depois da demissão são um bug do pool de clubes~~ (conferido: não reproduz; 14 sementes com demissão, inclusive a 7, dão de 3 a 5 propostas);
   - ~~bônus em dinheiro pela classificação para o mata-mata, em qualquer campeonato, e a notificação da diretoria agradecendo (4.3, itens 2 e 3)~~ (feito: `RegrasFinancas::premio_mata_mata` pela divisão e o evento `ClassificadoMataMata` com uma linha no feed).
2. ~~**Frente CT (continentais):** fase de grupos com mais clubes e ordem das ligas por coeficiente. O coeficiente (ranking internacional de clubes e de ligas) conta os títulos e as campanhas guardados no save (`CompetitionSummary`), como o ranking da CBF. Junta depois da FC, porque mexe nos mesmos formatos.~~ Feita (17/12/2026, save sem mudança, v68):
   - **Formato:** a copa continental do gerador aceita 32 vagas: 8 grupos de 4 (os 2 primeiros seguem), oitavas, quartas e semifinal em ida e volta e a final. O Brasfoot escolhe 32 quando as ligas de elite enchem. No `data/sample`, a Libertadores (5 brasileiros, 25 estrangeiros e 2 da prévia), a Sul-Americana (8 e 24) e a Liga dos Campeões vão a 32 nos grupos, com oitavas. As oitavas da Libertadores e da Sul-Americana caem em 22 e 29/07, porque 05/08 é da Copa do Brasil. O `recorte` encolhe a de 32 como a de 16.
   - **Coeficiente:** `classificados_por_coeficiente` ordena as ligas como a Uefa. Em cada uma das 5 temporadas anteriores, soma os pontos dos clubes da liga nos torneios internacionais: 2 por vitória, 1 por empate e 8 pelo título. Os pontos vêm do arquivo do save e das competições encerradas antes da virada, divididos pelos clubes que pontuaram. Os títulos internacionais do `HistoricoAnterior` contam desde o começo. Sem histórico, vale a força média do topo, como antes. `coeficiente_de_clubes` dá o ranking internacional de clubes da mesma janela, mas nenhuma tela o usa ainda.
   - **Sobras:** ~~a liga de cada clube é a da tabela de hoje, então quem sobe ou cai leva a campanha para a liga nova~~ (feito na SB). O sorteio dos grupos não evita dois clubes do mesmo país no mesmo grupo. Dourado `virada-session.hash` regenerado, porque o `data/sample` mudou.
3. **Frente DP (dados do pack):**
   - ~~escudo por id do clube, não pelo nome (dois homônimos dividem o PNG)~~ (feito: já era pelo id no pack e no `game/` desde `1c25770`; ficou o teste `homonimos_tem_cada_um_o_seu_escudo`);
   - ~~"Eliminatórias" com acento no pack de exemplo~~ (feito: muda o `pack_id` do `data/sample` e o dourado `virada-session.hash`; o `save-v68` não muda e o `FORMAT_VERSION` fica);
   - ~~clubes "Sem Contrato N" no pack completo~~ (feito: eram o banco de livres do Brasfoot, caíam na 1ª divisão do Afeganistão e eram assumíveis; agora vão para os arquivos ignorados. Full: 8396 → 8387 clubes);
   - ~~clubes estrangeiros no `brasfoot-bra`~~ (feito: a Libertadores e a Sul-Americana eram um mata-mata de 4 brasileiros; com `--countries`, cada continental tem o tamanho do pack completo e as vagas que sobram vão a clubes gerados pelos outros países da confederação. `brasfoot-bra`: 16 em cada, 28 gerados em 9 países; 2 temporadas no `uaifoot sim`, 50 s, 372 MB);
   - ~~elencos brasileiros ralos no Wikidata~~ (conferido: todo clube do Brasil fecha 23 + 7 com gerados de nome realista; mais atletas reais pedem outra consulta no `fetch`, sem a data de início do vínculo, e um cache novo);
   - ~~clubes que só estão no football.json~~ (feito em parte: já entravam no pack; o Estoril Praia, descartado como "time de praia", e o Toulouse, empatado com o clube extinto de 1937, agora casam com o Wikidata. Sobram 22, que não estão na consulta de clubes do cache (Boca Juniors, San Lorenzo, Fortuna Düsseldorf...): pedem um `fetch` novo).
4. **Frente AV (ao vivo no core e no engine)** (feita em 17/12/2026, save v70; dourados `save-v70` e `virada-session.hash` regenerados pelo campo novo do mercado; nenhum jogo sem o usuário muda de resultado):
   - ~~K1: fila de trocas ao vivo, aplicada na próxima bola parada, com desfazer enquanto estiver na fila (`core/match_sim/live.rs`);~~ (já feito na frente L: `EnfileirarTroca`/`DesfazerTroca`)
   - ~~K2: sugestões de reorganização na expulsão e batedor escolhido no pênalti (`core/match_sim/live.rs`, `core/tactics.rs`);~~ (já feito na frente L: `reorganizar_na_expulsao`, `MatchPause::Penalti` e `Batedor`)
   - ~~V1: os comandos de fila e de desfazer no `LiveCommandDto`;~~ (já feito na frente L)
   - ~~V2: avisos classificados no ao vivo (cansaço, pendurado, lesão leve, gol em outro campo);~~ (já feito na frente L: `MatchLiveDto.alerts`)
   - ~~V7: prévia "O que muda" de uma mudança tática ao vivo;~~ (já feito na frente L: `views::tactics::live_tactic_preview`)
   - ~~regra da tela 70: a renovação recusada só volta a ser negociada em 30 dias (V13, com campo no save);~~ (feito: `Mercado::renovacao_recusada` grava o dia da recusa do atleta; `PedidoMercado::Renovar` é recusado por 30 dias com "o atleta recusou a renovação há menos de 30 dias"; `mercado::renovacao_liberada_em` e `RenovacaoView::liberada_em` dão o dia em que volta)
   - ~~no `LiveMatchView`, a fase do mata-mata, ida ou volta e o placar agregado (4.3, item 4);~~ (feito: `MatchLiveDto::knockout` com `round`, `rounds_total`, `leg` (único, ida, volta), `first_leg`, `aggregate` e `decisive`)
   - ~~a disputa de pênaltis cobrança a cobrança, com evento e narração de cada uma (batedor, goleiro, gol, defesa ou erro), e a ordem dos batedores escolhida pelo usuário, junto com o K2 (4.3, item 5);~~ (feito: cada passo do motor é uma cobrança; `MatchLiveDto::shootout` traz placar, série, cobranças com batedor, goleiro e desfecho, a ordem do usuário, o próximo a cobrar e o vencedor; o lance da cobrança traz o goleiro em `other_id`/`other_name` e `shootout_outcome`; a ordem inteira por `LiveCommandDto::OrdemDosBatedores`, antes da 1ª cobrança do usuário)
   - ~~a partida e a disputa de pênaltis só começam com um comando do usuário (4.3, item 6).~~ (feito no motor: o apito já esperava no pré-jogo (`IniciarPartida` ou o 1º `match_step`); agora a entrada nos pênaltis devolve `MatchStepOutcomeDto::Shootout` sem nenhuma cobrança, e a disputa só anda no passo seguinte. O `End` (pular) segue sem esperar, como a IA e a CLI. O `game/` liga o `Shootout` a `Played` até a UA desenhar a tela)

   Sobras (abertas):
   - no `game/`, o ao vivo começa a correr assim que a tela abre e a disputa não para: a espera é da tela (UA), com o botão de começar e o de cobrar;
   - quem cobra primeiro só é sorteado na 1ª cobrança (`LiveShootoutDto::next_home` é `None` antes dela); sortear na entrada exige abrir a disputa no passo que encerra o jogo;
   - a renovação só fica bloqueada quando o atleta recusa; a contraproposta do atleta que o usuário deixa vencer não conta como recusa.

   Ela destrava as G2 e G3 da décima terceira rodada. Não mexe em tela: deixa só o contrato pronto.
5. **Frente TC (técnico, auxiliar, entrosamento e prêmios; muda o save; feita em 17/12/2026, formato 70):** os itens 10 a 17 da seção 4.3. Tudo desta frente é pago com o dinheiro do técnico, nunca com o do clube.
   - ~~cursos novos~~ **feito**: `UserCommand::Curso(CursoTecnico)` com seleções (licença A, R$ 60 mil, 120 dias), exterior (licença B, R$ 30 mil, 90 dias) e de atributo (R$ 10 mil, 60 dias, +2 pontos, repetível); vários ao mesmo tempo; sem o de seleções não há convite de seleção e sem o do exterior não há proposta nem candidatura fora do país da ficha; recusa com `CoreError::CursoRecusado(RecusaCurso)` e a view `cursos_view` para a UM;
   - ~~atributo do técnico que melhora a moral~~ **feito**: `lideranca` (5 de início, fora da soma da ficha), +1 de moral nas derrotas a cada 7 pontos;
   - ~~escolha do auxiliar~~ **feito**: `UserCommand::EscolherAuxiliar(PerfilAuxiliar)` (motivador, estrategista, disciplinador, cada um com forte e fraco na moral e no entrosamento) e o curso `CursoTecnico::Auxiliar` sobe o nível até 5;
   - ~~entrosamento do time~~ **feito**: 0 a 100 por clube, +3 por jogo com a mesma escalação, −2 por titular novo; até ±3% na força em campo e ±1 de moral;
   - ~~corrigir o ranking de técnicos~~ **feito**: os técnicos do pack entravam com reputação 0 e o alvo era absoluto; agora a reputação do pack vem da tática e o ranking mira a posição (1º → 10.000); os títulos do save entram na pontuação (teste);
   - ~~títulos do jogador, craque do campeonato e seleção do ano~~ **feito**: `Premiacoes::titulos_jogadores`, `TipoPremio::CraqueDoCampeonato` e `TipoPremio::SelecaoDoAno` (4-3-3 fixo, a geral e uma por campeonato), em lote e sem aviso no feed; `premios_view` passa a receber `FiltroPremios` (país e competição, item 20).
   - Fica para as telas: UM (cursos, auxiliar e entrosamento sobre `cursos_view`) e UP (prêmios por país e competição, títulos do jogador com `titulos_do_jogador_view`). ~~O entrosamento não aparece ainda em nenhuma view de elenco ou de partida.~~ (frente SB: `SquadView::entrosamento`, `PreMatchClubDto::entrosamento` e `LiveTeamDto::entrosamento`; a tela é da UM.)
6. **Frente PF (desempenho, só se a medida pedir; feita em 17/12/2026, sem mudar o save nem os dourados):**
   - ~~`Box` nas variantes grandes do `Command`~~ **dispensado**: `perf` da temporada com o pack bra e 1 thread (frame pointers) dá `memmove` em 1,0% e nenhuma ordenação de comandos acima de 0,5%, abaixo do corte de ~3%;
   - ~~medir o p95 do dia com o pack bra~~ **feito**: o `uaifoot bench` agora mostra o p95 e o máximo do dia na temporada. Com 18 threads: p95 de 25 a 36 ms (máximo 68 a 138 ms, que sobe com a máquina carregada). A T10 **já estava feita** na fase 2 do pack full (`Game::carreira_start` roda o dia e o save numa thread no desktop, com "Simulando o dia…"); nada a mudar no `game/`;
   - ~~o dia 1 do mês acima de 0,1 s com o pack full~~ **feito**. A sonda mostrou que o pico de 1,2 s do mundo inteiro era o 25/01, não o dia 1: dezenas de estaduais acabam juntos e o `EncerramentoDeCompeticoes` chamava `encerrar_temporada_de` uma vez por competição, cada uma indexando os elencos do mundo. Agora é uma chamada por temporada: o 25/01 caiu de 1,3–1,7 s para 0,2 s. Nos 8 países todo dia 1 já fica entre 23 e 76 ms; os 250 ms eram a virada (31/12), que segue em ~250–300 ms uma vez por temporada, com o custo espalhado (experiência e prêmios 22%, envelhecimento 19%, internacional 11%) e sem varredura quadrática; **dispensado** por ser um dia por ano e fora da thread da tela. O dia 0 do mundo inteiro (~0,6 s) tem `contratar_ia` quadrático (14% do dia: cada contrato da IA varre os contratos), uma vez por jogo; fica como está;
   - ~~a sobra do `instantiate_pack`~~ **feito**: `caixas_iniciais` e `contratos_iniciais` por `par_map_sorted` (mundo inteiro: 420 → ~105 ms) e as origens dos clubes estrangeiros num conjunto. De quebra, a agenda monta os estaduais uma vez em vez de a cada `antes_de` (validação do pack full: −15% de instruções).
7. **Frente RL (release do Épico 9, por último no core):** infraestrutura feita em 17/12/2026 (só CI, scripts e docs; nenhum workflow disparado):
   - ~~cada release em `/vX.Y.Z/`, com a raiz redirecionando (AD-13)~~ (feito: `scripts/build-web.sh --release X.Y.Z` gera em `vX.Y.Z/` e escreve o `index.html` da raiz com o redirecionamento; o job `web` do `release.yml` anexa `uaifoot-X.Y.Z-web.tar.gz` à release e remonta o site com as versões anteriores baixadas das outras releases, porque o deploy do Pages troca o site inteiro. O `sw.js` de cada versão só apaga os próprios caches. `ponytail:` o Pages aceita 1 GB, ~15-50 MB por versão);
   - ~~corrigir o AD-13 sobre o `data-builder` ir na distribuição~~ (feito: o texto já dizia que vai; agora cita `.tar.gz`, `.zip`, `.deb` e instalador como o workflow faz, o pack da distribuição, o site por versão, e marca o Tauri e o Vite como superados pelo AD-29);
   - ~~gerar o pack real na release (`UAIFOOT_PACK`)~~ (feito: com `UAIFOOT_PACK_URL` e `UAIFOOT_PACK_SHA256`, variável ou segredo do repositório, `scripts/pack-release.sh` baixa o pack, confere o SHA-256 e a atribuição `licencas.txt` do `data-builder build` e o desktop e a web embutem esse; sem elas segue o `data/sample`. Um pack do Brasfoot é recusado (conferido com o `brasfoot-bra`));
   - ~~conferir o `.zip` e o instalador do Windows no CI~~ (feito: o `.zip` e o instalador levam `uaifoot.exe`, `data-builder.exe` e `assets/`, e o pack vai embutido no `.exe`; o CI agora acha o `ISCC.exe` em qualquer versão do Inno Setup, extrai o `.zip`, instala o `.exe` em silêncio e confere os arquivos antes do upload. Só a primeira release confirma no Windows de verdade);
   - **ação do usuário:** ativar o GitHub Pages (Settings → Pages → fonte "GitHub Actions"); se quiser o pack real na release, publicar o `.uaipack` do `data-builder build` numa URL (por exemplo, o asset de uma release de dados) e criar `UAIFOOT_PACK_URL` e `UAIFOOT_PACK_SHA256` em Settings → Secrets and variables → Actions; mergear o primeiro PR de release e aprovar os jobs no environment `release`.
   - Sobras: ~~o PWA instalado numa versão fica nela (não avisa que há outra em `/vY/`)~~ (frente SB: o `--release` grava `versao.json` na raiz e cada versão mostra um aviso discreto com link para a mais nova; só vale a partir da primeira release com ele); o pack real embutido aumenta o download da web (o `reais-bra-rv` tem 18 MB); o `shellcheck` aponta `cp -r` e avisos antigos do `ci.yml`, de antes da RL.
8. ~~**Conferir com o usuário:** os valores calibrados de memória (premiação da CBF, cotas da Copa do Brasil e da Conmebol, listas de nomes da N, bônus de classificação ao mata-mata da MK).~~ (decidido em 17/12/2026: ficam como estão. Os packs de `~/Downloads/Brasfoot/uaipacks/` são gerados de novo depois da junção da SD.)
9. **Frente SD (sobras da CT e da DP, core e dados; adicionada em 17/12/2026)** (feita em 17/12/2026, sem mudar o save, v69; dourado `virada-session.hash` regenerado pelo sorteio novo dos grupos da Libertadores do `data/sample`):
   - ~~coeficiente: a campanha conta para a liga em que o clube estava na temporada, não para a da tabela de hoje~~ (feito na frente SB, sem mudar o save: a liga de cada clube em cada ano sai dos clubes do resumo arquivado da liga, pelo `serie_id`, que o save já guarda; sem ela, vale a tabela de hoje. Teste `a_campanha_conta_para_a_liga_daquela_temporada`);
   - ~~sorteio dos grupos continentais sem dois clubes do mesmo país no mesmo grupo~~ (feito: sem teto por UF e fora do `regional`, cada país tem teto de `ceil(clubes do país / grupos)` por grupo em `formar_grupos`; com um país só o resultado é o de antes. Testes `continental_nao_poe_dois_do_mesmo_pais_no_grupo` e `pais_com_mais_clubes_que_grupos_reparte_o_excedente`);
   - ~~clubes reais da base do Brasfoot nas vagas das continentais do `brasfoot-bra`~~ (feito: campo opcional `so_continental` no clube do pack, sem subir o `SCHEMA_VERSION`. O clube entra em `clubes_estrangeiros`, conta como gerado na demanda da confederação, fica no recorte de países e sai com as continentais desligadas; o validador o recusa como participante, no ranking ou sem confederação. O `brasfoot --countries` põe os clubes mais fortes de cada país e a seleção só gera os que faltam. `brasfoot-bra`: 60 clubes reais em 9 países da Conmebol, nenhum gerado (Boca Juniors, River Plate, Racing...); 2 temporadas no `uaifoot sim`, 17 s, 328 MB);
   - ~~os 22 clubes que só estão no football.json~~ (feito: o `fetch` procura pela busca por nome do Wikidata os nomes que a consulta por liga não casa (`clubes-<país>-nomes.json`). Cache novo em `~/Downloads/uaifoot-dados-reais/cache/2026-12-17`: sobravam 3, Belgrano, Central Córdoba e Catanzaro, que casam desde a frente SB com "atlético" e as siglas italianas nas genéricas e a sigla com pontos igual à sem; nenhum fica só no football.json, e o UD Almería deixou de casar com o AD Almería extinto);
   - ~~mais atletas reais no Brasil~~ (feito no mesmo `fetch`: o vínculo aberto sem data de início conta, com até 32 anos e sem outro clube recente; lotes de 20 clubes e a resposta cortada pelo endpoint é recusada. Brasil: de 104 a 710 atletas reais e de 32 a 95 clubes com elenco real; parte é vínculo velho que o Wikidata não fechou, posta depois dos datados);
   - ~~rodar os testes `#[ignore]` que dependem dos packs reais~~ (feito com `brasfoot-bra`, `brasfoot-full` e o pack de dados reais novos gerados no scratchpad: os 8 da `multi_pais` (com o novo `continentais_do_brasfoot_bra_tem_clubes_reais`), `estaduais_dos_packs_jogam_o_mata_mata`, `relatorio_dos_packs`, `formatos_fc_na_base_real` e `base_real_do_usuario`, todos verdes; nada quebrou);
   - ~~gerar de novo os packs de `~/Downloads/Brasfoot/uaipacks/`~~ (feito em 17/12/2026, depois da TC: `brasfoot-bra` 890 clubes, `brasfoot-full` e `brasfoot-full-assets` 8387 clubes e 289.822 jogadores, `reais-bra-rv` do cache de 17/12 com 317 clubes; todos passam no `pack validate`. `brasfoot-fc` e `brasfoot-rv` viraram cópias do `brasfoot-full`. ~~Avisos do importador: zona de rebaixamento não cabe em `arg-div-3` e `aut-div-3`; Gama×Brasiliense sem o Gama nos reais~~ (frente SB: o rebaixamento já saía certo, pelas últimas posições da ordem geral dos grupos; só a faixa não cabe com menos rebaixados que grupos, e o aviso agora diz isso. O Gama×Brasiliense fica: o Brasfoot casa, e o SE Gama não vem na consulta de clubes do Wikidata. Sobram no `build` dos reais o "América Mineiro" ambíguo (dois "América Futebol Clube" em MG) e o "Sergipe" não achado)). Frente SC: ~~"América Mineiro" ambíguo~~ (o clássico desempata homônimos da UF pelo nível da base: o América-MG, da Série B, ganha do de Teófilo Otoni); o "Sergipe" segue fora: não está no cache de 17/12/2026 (sem fetch novo).
10. ~~**Achado na TC (17/12/2026, anterior a ela):** `financas_vinte_temporadas` com `UAIFOOT_TEMPORADAS=10` falha em "patrocínio da div 5: 904 bps" (a base `9ac667e` falha igual, 911 bps).~~ (frente SB. Não era a MK: os clubes estrangeiros gerados caem na divisão 5 pela folha (C2) e viviam de cota continental; com os grupos de 32 da CT eram 52 dos 104 da divisão 5, com 59% da receita em premiação (R$ 5 mi por ano contra R$ 1,2 mi de TV) e 5% em patrocínio, contra 3% e 20% dos 52 clubes de liga. **Decisão do usuário (17/12/2026):** as faixas seguem com todos os clubes e os clubes sem liga ganham uma liga própria. Feito:
    - **ligas próprias** (`core/national/ligas_estrangeiras.rs`, criadas no `new_game`, valem para todo pack): os estrangeiros sem liga (gerados e `so_continental`) de um país com 4 ou mais jogam a `liga-ext-<confederação>-<país>`; os de menos, a `liga-ext-<confederação>`. Pontos corridos em turno e returno, abril a dezembro no fim de semana, divisão 5 (sem vaga continental nem meta de acesso), os mesmos clubes todo ano. O calendário as agenda por último e fora de qualquer data continental (o estrangeiro pode ser sorteado em qualquer uma). No `data/sample` só o clube da Oceania, sozinho na confederação, fica sem liga;
    - **calibração**, porque a liga sozinha subia a bilheteria da divisão 5 a 18% (o estádio gerado tinha 38 mil lugares contra 12 mil do clube de liga) e deixava o patrocínio em 9%: a cota continental por jogo passa a ser por divisão do clube (R$ 600, 300, 150, 80 e 50 mil; era R$ 600 mil a todos) e o estádio do clube gerado vai de `15_000 + 500 × força` a `1_000 × (força − 38)`, ao menos 5 mil;
    - 20 temporadas, seed 42, 99 s: verde; bilheteria 15/17/16/10/9% e patrocínio 19/21/18/19/15% por divisão; 6 de 308 clubes no vermelho (antes 2), nenhum em crise; folha/receita 56/55/63/100/46%. Formato 72.)
    - ~~Achado sem relação: o `uaifoot sim` com o `reais-bra-rv` (data 17/12/2026) para na primeira virada com "bra-copa: a origem nao terminou na temporada"; a base `fb0f067` falha igual.~~ (frente SC, item 12.)
11. **Frente SB (sobras de core e dados de 17/12/2026; feita em 17/12/2026, formato 72; dourados `save-v72` e `virada-session.hash` regenerados pelas ligas próprias e pela cota continental por divisão):** o coeficiente pela liga da temporada (item 9), os 3 clubes do football.json (item 3 e `Docs/dados-reais.md`), os avisos do importador (item 9), o entrosamento nas views (`SquadView`, `PreMatchClubDto` e `LiveTeamDto::entrosamento`, item 5), o aviso de versão nova do PWA (item 7) e o teste de finanças com as ligas próprias dos clubes estrangeiros (item 10).
12. **Frente SC (sobras de core e dados; feita em 17/12/2026, sem mudar o formato, v72; dourado `virada-session.hash` regenerado pelos clubes gerados do `data/sample`):**
    - ~~o `reais-bra-rv` para na primeira virada (item 10)~~: o jogo começa na data do manifesto, e o pack dos reais saiu com a data do `--date` (17/12/2026), com a Copa do Brasil e as Séries (março a dezembro) no passado: nunca terminavam e a virada não achava os participantes da Copa. O loader (logo o `pack validate`) recusa a data do manifesto depois do primeiro dia (início da `window` ou primeira data fixa) de uma competição do calendário sem virada própria de que a virada depende (com `renovacao` ou `divisao`, origem de `FromOutcome`/`StateQualifiers` de outra, liga ou copa das vagas continentais ou do ranking); a que ninguém usa pode perder datas, como antes. O `data-builder build` começa o jogo no 1/1 seguinte a `--date`. Pack novo no scratchpad (cache de 17/12): 2 temporadas no `uaifoot sim` em 12 s, 331 MB, sem erro. Teste `pack_que_comeca_depois_do_inicio_de_uma_competicao_e_recusado`;
    - ~~clubes "estrangeiros" do Brasil no `data/sample` (`liga-ext-conmebol-brasil`)~~: não era intencional. As vagas sorteadas que faltavam às continentais eram repartidas por todas as nações da confederação, a mais forte primeiro, e o Brasil ganhava 8 gerados. Os países com clube de liga no pack saem do rodízio (`com_clubes_que_faltam`); o `data/sample` fica com 10 ligas próprias. `financas_vinte_temporadas` (seed 42, 139 s): verde, 2 de 308 clubes no vermelho. Teste `clubes_gerados_nao_sao_de_pais_com_clube_de_liga`;
    - ~~clássico "América Mineiro" ambíguo~~ (item 9); "Sergipe" registrado, fora do cache;
    - ~~acesso e rebaixamento entre divisões estaduais~~ (decisão do usuário, 17/12/2026): sobem sempre os 4 primeiros da divisão de baixo e caem os 4 últimos da de cima (`convert::TROCA_ESTADUAL`), pela ordem final da divisão, agora com a chave das finais à frente (antes só a fase 0 contava, e o campeão das finais podia não subir). A faixa de rebaixamento da tabela acompanha. As Séries nacionais não mudam. Testes `estadual_troca_quatro_entre_divisoes` (conversor) e `campeao_da_segunda_sobe_e_ultimo_da_primeira_cai` (virada num pack pequeno); com `UAIFOOT_PACK_BRA`, `estaduais_do_pack_real_sobem_e_caem_na_virada` joga a virada do `brasfoot-bra` gerado de novo no scratchpad: 51 pares de divisões. **Decisões do usuário (17/12/2026), feitas na mesma frente:**
      - ~~AP, ES, MA e RN~~ e ~~divisões de menos de 8 clubes~~: a troca é de 4, ou de 2 (`TROCA_ESTADUAL_REDUZIDA`) quando uma das duas divisões vizinhas tem menos de 8 clubes ou, com 4 para cada vizinha, trocaria todos os seus (a do meio de 8). A regra fica em `convert::trocas_estaduais`, com os testes `troca_*`. No `brasfoot-bra` trocam 2 os 11 pares AC↔AC-2 (6/6), AP↔AP-2 e AP-2↔AP-3 (8/8/10), ES↔ES-2 e ES-2↔ES-3 (10/8/7), MA↔MA-2 e MA-2↔MA-3 (8/8/7), RN↔RN-2 e RN-2↔RN-3 (8/8/8), SC-2↔SC-3 (10/6) e SP-6↔SP-7 (16/7); os outros 40 trocam 4. Pela regra geral, AP-3↔AP-4 (10/9) troca 4;
      - ~~o campeonato avulso~~: a sobra que não forma outra divisão entra na última do estado, mesmo de grupos: os 2 do antigo `estadual-rj-5` entram no `estadual-rj-4`, que fica com 22. Quando os clubes não formam os grupos da fórmula, `formulas::grupos_iguais` usa o divisor mais perto (22: 2 grupos de 11, os mesmos 8 nas finais), e tabela única se não há divisor; vai ao relatório. Nenhum clube de estado com estadual fica sem jogo nem fora do acesso; só o estado com menos de 6 clubes no total segue sem estadual (regra do Brasfoot). Teste `sobra_entra_na_ultima_divisao_mesmo_de_grupos`. Virada do `brasfoot-bra` novo: 51 pares conferidos; 2 temporadas no `uaifoot sim` em 13,3 s, 337 MB.
13. **Frente LB (Libertadores pelo regulamento de 2026; feita em 17/12/2026, sem mudar o formato do save, 72; dourado `virada-session.hash` regenerado pelo `data/sample` novo).** O usuário viu só 4 grupos na Libertadores de um save. Regulamento e fontes estão em `Docs/regulamento-libertadores.md`.
    - **Causa dos "4 grupos":** os 4 saves de `~/.local/share/uaifoot/` (`técnico`, `técnico-2`, `técnico-3` e `técnicosaw`) usam o pack `brasfoot@2026-01-01+b415803…`, instalado em 16/12 às 22:35, antes da frente CT. Nesse pack a Libertadores e a Sul-Americana eram copas de 16 clubes em 4 grupos de 4, e o save guarda o formato de quando o jogo começou. Os packs de `~/Downloads/Brasfoot/uaipacks/` gerados em 17/12 já tinham 32 clubes em 8 grupos. Havia mais dois casos:
      - o `reais-bra-rv`, só com o Brasil, tinha uma Libertadores de 4 clubes em mata-mata, porque o `tamanho_da_copa` olhava só as vagas das ligas do pack;
      - o pack completo com só o Brasil ativo no Novo jogo tinha a copa encolhida pelo `recorte` para a semifinal dos 4 brasileiros.
    - **Feito:**
      - **`data/sample`:** a Libertadores tem 1ª, 2ª e 3ª fase em ida e volta, com 6, 16 e 8 clubes. Os grupos têm os brasileiros 1 a 5, 23 estrangeiros e os 4 da 3ª fase, em 8 grupos de 4. Os 2 primeiros vão às oitavas, com o 1º contra um 2º e o 1º mandando a volta; o 3º vai aos playoffs da Sul-Americana. Seguem as quartas e a semifinal em ida e volta e a final única em sede neutra.
      - **Sul-Americana do sample:** tem 6 brasileiros, 22 estrangeiros e os 4 perdedores da 3ª fase. Os playoffs juntam os 2ºs dela e os 3ºs da Libertadores, com o 2º mandando a volta. Depois vêm as oitavas (o 1º contra o vencedor do playoff), as quartas, a semifinal e a final única neutra.
      - **Vagas do Brasil no sample:** o campeão da Copa do Brasil e os 4 primeiros vão aos grupos, o 5º e o 6º à 2ª fase e 6 à Sul-Americana (antes eram 8 e o vice da copa ia à prévia).
      - **Desempate dos grupos:** confronto direto antes do saldo e cartões antes do sorteio, nas duas copas.
      - **Packs do Brasfoot e dos reais (`copa_conmebol`):** a Libertadores e a Sul-Americana têm sempre 32 clubes em 8 grupos de 4, com o mesmo mata-mata, os playoffs entre as duas e a final única no maior estádio da Conmebol no pack. As vagas que as ligas não enchem vão aos outros países da confederação: na base, ou gerados pela seleção quando o país não tem liga (o pack dos reais).
      - **Recorte:** a copa da Conmebol sem as vagas todas passa a gerar os clubes que faltam pelas seleções inativas, em vez de encolher. As outras confederações seguem encolhendo.
      - **Core:** o sorteio dos grupos continentais é feito por potes, pelo `coeficiente_de_clubes`, com os vindos da fase anterior no último. Nenhum grupo tem dois do mesmo país, exceto os da fase anterior.
      - **Calendário:** duas fases que recebem faixas disjuntas da mesma classificação podem dividir a data. Por isso a Sul-Americana joga nos dias da Libertadores, como antes, sem tomar datas novas dos regionais.
      - **Testes:**
        - `libertadores_do_sample_segue_o_regulamento`, `sul_americana_do_sample_recebe_os_da_libertadores` e `copas_conmebol_do_brasfoot_seguem_o_regulamento`;
        - `continental_sorteia_por_potes_sem_compatriotas` e `faixas_disjuntas_da_mesma_origem_dividem_a_data`;
        - no `national`, os tamanhos de cada fase e os 3ºs nos playoffs;
        - os `#[ignore]` `continentais_dos_dados_reais_tem_8_grupos`, `libertadores_so_com_o_brasil_tem_8_grupos` e `continentais_do_brasfoot_bra_tem_clubes_reais`, que imprimem os grupos e o mata-mata.
    - **Conferido com packs novos no scratchpad:** `brasfoot-bra`, `brasfoot-full` só com o Brasil ativo e os reais, com os 11 testes `#[ignore]` da `multi_pais` verdes. Para os saves antigos terem 8 grupos, é preciso começar um jogo novo com um pack gerado de novo; os packs de `~/Downloads/Brasfoot/uaipacks/` precisam ser regerados.
    - **Fora do modelo:** as vagas dos campeões da edição anterior (o motor não tem entrada por título de outra temporada), a 1ª fase da Sul-Americana, as preliminares nos packs do Brasfoot (a base não traz vagas por país) e a prorrogação nas finais.
    - ~~Achado sem relação: o pack dos reais parava na primeira virada~~ (corrigido pela SC, item 12).

**Ordem:**
- MK, DP e PF podem rodar juntas.
- A CT vai depois da junção da FC.
- A AV vai depois da MK, e a TC depois da AV, porque as três sobem o formato; o `FORMAT_VERSION` sobe uma vez por junção.
- A SD pode rodar junto com a AV ou a TC se não mudar o save; se a liga entrar no `CompetitionSummary`, ela entra na fila das que sobem o formato.
- A RL vai por último.

### Décima terceira rodada: UI/UX final (seção 5, depois do release)

Toda frente desta rodada carrega as skills `bevy-ecs` e `game-ui-ux`, segue o `Docs/prototipo-telas/` à risca e entrega screenshots em 1900×1000, 1000×620 e 360×640. As três frentes rodam em paralelo, cada uma em arquivos próprios do `game/src/screens/`.

| Frente | Escopo | Depende de |
|---|---|---|
| **UA (ao vivo)** | ~~G2 restante, G3, goleiro da Tática~~ (já feitos pelas frentes L e F2); ~~gaveta em 270×400 com MEI→MC~~ (minicampo de 276×400, `pitch::DRAWER`, corredores pela coluna da grade; teste sem sobreposição nas formações do pack); ~~celular ao vivo e tabela compacta~~ (telas 55 e 64: campo na largura toda, postura em segmentado, Formação F e Substituir T, painel com abas Lance a lance/Jogos agora/Classificação/Estatísticas; no celular Lances/Estatísticas/Tabela e Substituir fixo embaixo); ~~gol contra~~ (encenado no campo 2D); ~~mata-mata visível~~ (fase, jogo único/ida/volta, agregado e "empate vai aos pênaltis" no placar da tela 26); ~~tela da disputa~~ (modal da tela 74, cobrança a cobrança com narração e pausa curta de 2 s, peso da cobrança, ordem com ▲▼ antes da 1ª cobrança, Pular S e Ver pós-jogo); ~~botão para começar a partida e os pênaltis~~ (o ao vivo abre parado no 0' com "Começar"; a disputa espera "Começar a disputa"). **Ficou de fora:** força do reserva e linha do passe. Feito na frente UA (17/12/2026), capturas em `Docs/capturas-ua-2026-12-17/` | AV |
| **UM (modais e fluxos)** | telas 48, 70 a 72b, 77, 79 e 80 a 85; G11 (proposta de contratação); G12 (Carreira com "+", Aplicar e Desfazer); Comparar até 3; selo de E25 e de vaga real nas propostas de emprego; diálogo nativo (`rfd`) para importar e exportar; Cancelar e progresso no Brasfoot; erro das views na tela; cursos com resposta visual ao inscrever, cursos novos, escolha e cursos do auxiliar e indicador de entrosamento (4.3, itens 9 a 12 e 14) | TC |
| ~~**UP (pós-jogo e temporada)**~~ (feita, ver abaixo) | G7 (pré-jogo com camisa, força por setor, chance e banco); G10 (pós-jogo com "Efeitos", fim de temporada, demissão em modal); G15 (salas de troféus 45 e 46); taça na ficha da competição e no fim de temporada; trocar o troféu padrão do cartão da C1 por `ui::trophy`; texto do `ConviteTorneio` e Aceitar/Recusar; texto do dinheiro no feed; filtros de gols, lesões e cartões no Feed; Ranking CBF; fase de mata-mata na tela do campeonato; troféu na tela de campeão e títulos na galeria do clube; tela de fim de temporada com campeões, prêmios, seleção do ano, craques e títulos do jogador na ficha dele e tela de prêmios por temporada (4.3, itens 1, 7, 8 e 15 a 20); ranking internacional de clubes e de ligas (`coeficiente_de_clubes` e o coeficiente das ligas da CT, prontos no core); escudo real no cartão do save da tela inicial, que hoje usa só as cores | TC (prêmios novos) |

**Frente UP feita (17/12/2026)**, worktree `agent-ab8ef51306956b0a4`: G7, G10, G15, itens 1, 7, 8 e 15 a 20 da 4.3, convite de torneio com Aceitar/Recusar, dinheiro no feed (bônus do mata-mata e meta de patrocínio), filtros de gols, lesões e expulsões, Ranking CBF e rankings de clubes e ligas no mundo. Capturas em `Docs/capturas-up-2026-12-17/` (roteiro com os passos novos `Z` e `G:<tela>` do `playtest.rs`). Desvios para aprovar:
- a Prêmios lista todas as competições do país em chips (no Brasil são ~35); um seletor com busca ficaria mais limpo, mas o protótipo não tem esse desenho;
- no pré-jogo, a camisa escolhida vale só para o gramado ao vivo do jogo (o motor não guarda a camisa da partida no pré-jogo); a demissão mostra multa e reputação, sem o quadro de jogos (V/E/D), que o `DismissalView` não traz;
- o fim de temporada troca as "Metas" da 29 pela avaliação da diretoria, que é o que o motor tem.
Ficou de fora: o escudo real no cartão do save da tela inicial (os PNGs do pack só existem depois de abrir o save; ler o pack só para o escudo pesa na web).

**Andamento da UM (17/12/2026, worktree `agent-a997bb128c043177b`, capturas em `Docs/capturas-um-2026-12-17/`):**
- ~~cursos, auxiliar e entrosamento (itens 9, 10, 12 e 14), confirmação 71c do curso de licença~~; desenho novo 21b/221b (Carreira com cursos e auxiliar) feito no figcraft (`Docs/prototipo-telas/um-desenhos.figcraft`);
- ~~G12~~ (sete atributos, liderança por último, com "+", Desfazer e Aplicar);
- ~~Comparar até 3~~ (tela 80, sobre a `comparar_view`; Esc fecha e mantém os marcados, Limpar desmarca);
- ~~G11~~ (tela 41: valor com - e +, parcelas, chance de aceitar, verba e a recusa do motor antes do clique);
- ~~selo de E25 e de vaga real~~ nas propostas de emprego;
- ~~erro das views na tela~~ (fichas de clube, técnico, competição e jogador);
- ~~diálogo nativo (`rfd`)~~ para importar e exportar no desktop (o navegador segue com o seletor da página);
- ~~Cancelar e progresso no Brasfoot~~ (3 etapas com barra; o `data-builder` avisa quando acaba de ler a base);
- ~~telas 71 e 72~~ (pedir demissão e empréstimo) no componente das confirmações.
- Faltam: ~~telas 48, 70, 70b, 70c, 71b, 71d, 72b, 77, 79, 84, 85 e 85b~~ (feitas na FU2, abaixo), 83. As 81 e 82 (chave do mata-mata) ficaram com a UP (`screens/chave.rs`).
- Desvios para aprovar (os itens 1, 2, 3 e 5 resolvidos na FU2): (1) G11 sem os blocos de salário e anos ao jogador com - e + (o `PedidoMercado::Propor` não leva termos; o contrato se acerta depois que o clube aceita); a faixa âmbar mostra a recusa do motor (ex.: janela fechada) em vez de "se aceitarem, ele chega em"; (2) a regra dos dois cliques conta "contratar" na abertura do modal da proposta; (3) na 72, o "mês corrente com a parcela" sai como lista, não como tabela de dois lados; (4) ~~glifos trocados por texto~~: voltaram ✓ ▲ → − com a Inter; (5) o gerador `screens.py` do protótipo não foi atualizado com a 21b/221b.

**Decidido com o usuário (17/12/2026):**
- ~~fonte: **Inter**, como no protótipo~~ (feito na UA: Inter 4.1 com a licença OFL em `game/assets/fonts/`; a Noto Sans Mono fica nos números; o "⇄" virou "↔", que a Inter tem);
- ~~cabeçalho de tabela **fixo**~~ (feito na UA: o título fica preso no alto da área que rola enquanto a tabela passa, `FixedHead`; as colunas já eram de largura fixa);
- folha "Mais" com **14 telas** (o desvio fica aprovado; atualizar o protótipo; já feito pela frente T);
- ~~gaveta ao vivo: corredores próprios em 270×400 com fonte mínima de 12 px~~ (feito na UA);
- ~~tecla **M só para Meu clube**; Comparar passa para **C**~~ (feito na UA: C na ficha do jogador; o Comparar do Elenco fica sem tecla, porque C é o Calendário ali).

**Desvios da frente UA para aprovar (17/12/2026):**
- o ao vivo abre parado no 0' e o "Começar" (Espaço) solta a bola: do pré-jogo são dois Espaços ("Apito inicial" e "Começar"); a outra opção é o apito já começar;
- a ordem dos batedores tem ▲▼ por linha antes da 1ª cobrança (a tela 74 só mostra a lista); no celular e a 1000×620 a lista rola dentro do modal;
- no compacto o "Pular" do placar some (o S segue valendo) e no celular as velocidades também (1, 2 e 3 seguem valendo);
- no celular a postura corta à direita, como na tela 64, mas não rola de lado;
- os commits do ao vivo (disputa, mata-mata e o Começar) foram juntos num só;
- o pós-jogo de um jogo decidido nos pênaltis ainda diz "Empate" (fica para a UP).

**Depois, numa frente só:**
- ~~desvios deixados pela UA~~ (feito na FU3, 17/12/2026):
  - ~~do pré-jogo à bola rolar, um Espaço só: o "Apito inicial" já começa a partida~~;
  - ~~a ordem dos batedores com ▲▼: desenhar o estado de edição na tela 74 pelo `figcraft` e manter~~ (tela 74b);
  - ~~no compacto e no celular, o "Pular" e as velocidades voltam por um botão "⋯" no placar~~ (tela 155b);
  - ~~no celular, a barra de postura rola para o lado em vez de cortar~~ (tela 264b);
- desvios deixados pela UP (decidido em 17/12/2026: resolver nesta frente):
  - ~~Prêmios: as ~35 competições do país em chips viram um seletor com busca (desenhar no `figcraft` antes)~~ (FU2);
  - ~~a camisa escolhida no pré-jogo vale para a partida inteira~~ (FU2);
  - ~~a demissão mostra o quadro de jogos (V/E/D) do técnico~~ (FU2);
  - ~~o cartão "Metas" da tela 29 volta~~ (FU2);
  - ~~escudo real no cartão do save da tela de título~~ (FU2);
- ~~dividir o `screens.rs`;~~ (feito na frente FU1, 17/12/2026: o `screens.rs` ficou com o despacho por `Screen`, o toast e os blocos comuns; as telas foram para `screens/` — novos `casca`, `avanco`, `titulo`, `ofertas`, `competicoes`, `calendario`, `partida`, `partidas`, `selecao`, `tecnicos` e `config`; o resto entrou em `novo_jogo`, `caixa`, `elenco`, `tatica`, `carreira`, `dia_de_jogo` e `fim_temporada`. O `main.rs` cedeu o `impl Game` para `acoes.rs` e os sistemas de entrada e tela para `sistemas.rs`.)
- ~~colunas e filtros salvos (8.1);~~
- ~~regulamento e Estaduais (8.2 e 8.3);~~
- ~~amistosos com data e mando;~~
- ~~competições sem participação;~~
- ~~táticas na web (download e seletor de arquivo);~~
- ~~jornadas das tarefas diárias;~~
- ~~FR-50 restante~~ (menos o fim de temporada, que é da FU2).

**Frente FU3 (17/12/2026):** os itens acima, com telas novas no `figcraft` (`Docs/prototipo-telas/fu3-desenhos.figcraft`: 74b, 155b, 264b, 06b, 16b, 16c, 17b, 10b e 216b) e capturas em `Docs/capturas-fu3-2026-12-17/`. As jornadas ficam em `game/src/jornadas_fu3.rs`; as preferências das tabelas, em `tabelas.txt` na pasta de configuração (fora do save).

**Desvios da frente FU3 para aprovar:**
- 8.1 sem filtros salvos com nome: o jogo guarda a ordem, o filtro e as colunas de cada tela (e os filtros da Contratações) e os devolve na próxima sessão;
- a escolha de colunas só existe no Elenco (as outras tabelas guardam ordem e filtro); no celular o Elenco vira cartões e não tem a escolha;
- na 74b o rótulo "subiu" da linha movida saiu: a linha só fica destacada;
- no "Sobre", as zonas que não são acesso nem rebaixamento aparecem como "Classificação" com o rótulo da zona (ex.: "1º a 4º · Semifinal");
- na aba Estaduais, campeão e vice vêm só de edições encerradas (antes da 1ª, "—"); "Clubes" soma os participantes das divisões;
- na web, importar tática abre o seletor de arquivos e aplica a tática escolhida (não há lista das já importadas); exportar baixa o arquivo e ainda grava no IndexedDB;
- ~~ainda falta: acesso à classificação no ao vivo compacto e a narração com a última linha cortada (P2 do FR-50)~~ (14B).

**Achados do usuário (17/12/2026), para a mesma frente:**
1. ~~**Gol contra no ao vivo fala um time e mostra outro:**~~ (feito, frente 14A: `lado_do_gol`/`texto_gol_contra` em `screens/partida.rs`; "Gol contra de X (clube): gol do Y" na narração e na faixa, festa, som, modal e reinício do lado de quem ganhou o gol; jornada `gol_contra_conta_para_o_adversario_na_narracao_e_no_placar`, semente 12) a narração (`screens/partida.rs`, `"golContraMarcado"`) diz o clube do jogador que fez contra, e o placar/encenação credita o adversário (ou o contrário). O texto deve dizer quem marcou e a favor de quem o gol conta, coerente com o placar e o campo 2D; conferir também a linha "gol contra" da súmula (`partida.rs:807`). Teste de jornada com um gol contra.
2. ~~**Chance de vencer sem dizer de quem:**~~ (feito, frente 14A: "A pesquisa mostra as seguintes chances do {clube}:" no título; as colunas seguem vitória/empate/derrota; jornada `dia_de_jogo_nomeia_o_clube_da_chance_sem_falar_do_motor`) o cartão do Dia de Jogo (`screens/dia_de_jogo.rs`, `chance`) mostra vitória/empate/derrota sem o clube. Nomear o clube (o do usuário) no título e nas colunas.
3. ~~**Textos que falam do motor e dos saves:**~~ (feito, frente 14A: "Confrontos já ocorridos" e "Os dois ainda não se enfrentaram.", leilões "nas regras desta carreira", "A carreira continua" na demissão, erros "do jogo", aviso de países sem "save maior"; ficam "Threads do motor", o selo do título e as telas de arquivos: Saves, autosave, exportar/importar save) trocar a linguagem técnica pela do jogo. "Chance pelo motor" → "A pesquisa mostra as seguintes chances do {clube}: …"; "Primeiro encontro entre os dois nas temporadas guardadas" e afins → "Confrontos já ocorridos"; varrer os `tr!` com "motor", "salvo(s)", "save" nas telas de jogo (o "Threads do motor" das Configurações e o selo da tela de título podem ficar). Atualizar as traduções dos 3 idiomas.
4. ~~**A notificação não ficou em 2 s:**~~ (feito, frente 14A: `TOAST_INFO_SECS` saiu, todo sucesso fica `TOAST_SECS` (2 s); **erro com prazo de 4 s** (`TOAST_ERRO_SECS`, decisão da frente: o dobro do sucesso, para ler o motivo e achar o "Tentar de novo"), marcado por `Game::toast_erro`; o hover só segura depois de o mouse se mexer (`CursorMoved`) e a contagem usa o `Time<Real>`, que o avanço de dias não corta; teste `toast_some_em_2_s_com_o_ponteiro_parado_em_cima`) o `TOAST_SECS` já é 2.0 (`main.rs`), mas o toast segue demorando: conferir os que usam `TOAST_INFO_SECS` (6 s) ou erro sem prazo (`f32::INFINITY`), o "preso no hover" (`sistemas.rs`, o `held` pode ficar verdadeiro com o ponteiro parado onde o toast aparece) e o `dt` no avanço de dias. **Decisão do usuário (17/12/2026):** os avisos de 6 s também caem para 2 s (o `TOAST_INFO_SECS` some e todos usam o `TOAST_SECS`).
5. ~~**Dia de Jogo com os reservas à vista:**~~ (feito, frente 14A: o banco sempre aberto no pé de cada cartão, "Banco (n)" e uma linha por reserva; `Up::Banco` saiu; coube na tela 25 sem desenho novo, a página rola; jornada `dia_de_jogo_mostra_os_reservas_dos_dois_times`) hoje o banco abre e fecha por clique (`dia_de_jogo::banco`, `g.up.banco`); mostrar titulares e reservas dos dois times ao mesmo tempo, sem precisar abrir. Desenhar no `figcraft` se a tela 25 não couber.
6. ~~**Tática com expulso: arrastar um jogador para a vaga dele:**~~ (feito, frente 14A: comando `OcuparVaga` (core e engine, variante no fim, sem mudar o `FORMAT_VERSION`) e `LiveTeamDto::empty_cells`; a vaga aparece tracejada no campo da gaveta e da tela cheia e recebe o titular escolhido por clique (a gaveta já era clique-clique, não arrasto); reserva não entra nela; jornada `expulso_titular_vai_para_a_vaga_vazia_e_a_partida_segue_assim`, semente 53) na Tática do ao vivo (gaveta e tela cheia), a posição do expulso fica vazia e travada; o usuário quer arrastar outro titular para essa vaga e assim remontar a formação com 10 (ex.: o volante cobre o zagueiro expulso, e a vaga que sobra é a que fica sem ninguém). A vaga do expulso aceita a troca como alvo de arrasto, sem permitir pôr um reserva nela (a regra de não repor o expulso segue no motor). Teste de jornada: expulsão, arrasto para a vaga, formação nova aplicada na partida.
7. ~~**Satisfação, entrosamento e pedido de aumento caem/disparam rápido demais**~~ (feito, frente SE, save v73; resultado no fim do item) (core, não é UI; pode ir numa frente de core antes): o usuário vê a satisfação e o entrosamento despencarem e pedidos de aumento antes de 10 jogos. Onde está hoje:
   - **pedido de aumento** (`mercado/satisfacao.rs`, `gatilho`): sai na segunda-feira se a forma das últimas 5 notas for ≥ 14 meias-estrelas e o salário estiver abaixo da média do elenco, **mesmo com a satisfação alta** e sem mínimo de jogos no clube; o único freio é `DIAS_ENTRE_PEDIDOS` (30). O pedido de saída por banco sai com 4 jogos sem atuar (`banco`);
   - **satisfação** (`semana`): por semana, −2 (estrela −4) para quem jogou menos que o esperado nos últimos 28 dias, −2 se ganha menos de 70% da média de quem rende igual ou mais, −1 improvisado, −1 líder infeliz, −2 número da estrela, ± resultado (até ±2). Somadas, um titular mal pago numa fase ruim perde 5 a 7 pontos por semana;
   - **entrosamento** (`gestao/entrosamento.rs`): +3 por jogo com a mesma escalação, −2 por titular novo; com 3 trocas o time perde 3 por jogo, e a rotação normal de uma semana com dois jogos já derruba.
   - **Decidido com o usuário (17/12/2026):**
     - o pedido de aumento sai **no máximo uma vez por semestre** por atleta, ou quando o contrato está perto de vencer (dentro do primeiro alerta, `alertas_meses[0]`), e nunca antes de 10 jogos no clube; o `DIAS_ENTRE_PEDIDOS` (30) segue para os outros pedidos;
     - **o titular que ficou de fora lesionado, suspenso ou cansado não conta como troca**: nem o entrosamento perde os 2 pontos pelo substituto dele (`gestao/entrosamento.rs`, a comparação com os titulares do jogo anterior ignora quem não estava apto: `lesao > 0`, suspensão ou `condicao` abaixo do limiar de cansaço da escalação automática), nem o próprio atleta perde satisfação por não jogar nesse período (`semana`: os jogos em que ele estava lesionado/suspenso/cansado saem do `jogos` esperado dele);
   - **A fazer também:** mínimo de 10 jogos do atleta no clube (ou desde o último pedido/contrato) antes de qualquer pedido de aumento; aumento só com a satisfação abaixo de um limiar, mesmo jogando bem; teto de queda semanal da satisfação (ex.: −3) e "ancoragem" que puxa de volta ao neutro devagar; entrosamento perdendo menos por troca (ex.: só conta a partir da 3ª troca, ou −1 por troca) e sem cair abaixo de um piso enquanto o núcleo do time (8 dos 11) se mantém. Calibrar com o `uaifoot sim` (pedidos por temporada e satisfação média do elenco do usuário, pack de amostra, seed 3, como no item 14 de 16/12/2026) e registrar os números antes e depois. Testes: nenhum pedido de aumento antes de 10 jogos nem dois no mesmo semestre (salvo contrato perto do fim); titular lesionado substituído não derruba o entrosamento nem a satisfação dele; queda semanal limitada.
   - **Feito (frente SE, 17/12/2026, save v73):**
     - **pedido de aumento** (`satisfacao::gatilho`): no máximo um a cada `DIAS_ENTRE_AUMENTOS` (182) por atleta (`Mercado::ultimo_aumento`, gravado ao abrir o pedido), salvo com o contrato dentro de `alertas_meses[0]`; nunca antes de `JOGOS_ANTES_DO_AUMENTO` (10) atuações desde o contrato ou o último pedido de aumento; quem joga bem e ganha abaixo da média só pede com a satisfação abaixo de `SATISFACAO_AUMENTO_CRAQUE` (60), os demais abaixo de `satisfacao_pedido` (35). Bloqueado, o aumento não vira outro pedido (a renovação perto do fim segue);
     - **indisponível não é troca nem falta**: na `PostMatch` (`recovery::ausentes`), o atleta do clube que não atuou com lesão, suspensão, convocação ou condição abaixo da `condicao_rodizio` das Leis da partida conta como ausente. No entrosamento, o substituto dele não é troca e ele segue na referência (a volta também não é troca). No clube do usuário as ausências dos últimos 28 dias ficam em `Entrosamento::ausencias` e saem do esperado dele na satisfação semanal (e do pedido de saída por banco);
     - **satisfação semanal**: `ANCORA_SEMANA` (1 ponto por semana em direção à `satisfacao_inicial`, 70) e `QUEDA_MAXIMA_SEMANA` (3); as respostas aos pedidos e as promessas quebradas não entram no teto;
     - **entrosamento**: `PERDA_POR_TROCA` 1 (eram 2) e, com no máximo 3 trocas (8 dos 11 mantidos), o jogo não derruba abaixo de `PISO_DO_NUCLEO` (40);
     - **calibração** (`rescisao_por_temporada`, pack de amostra, seed 3, usuário no clube 0, Caixa vencendo na opção padrão, 2 temporadas):

       | | pedidos 2027 | pedidos 2028 | satisfação média do elenco (2027/2028) | entrosamento médio (2027/2028) |
       |---|---|---|---|---|
       | antes | 16 aumento, 42 saída, 4 rescisão | 1 aumento, 1 renovação, 38 saída, 16 rescisão | 61 / 50 | 47 / 14 |
       | depois | 13 saída, 1 rescisão | 1 aumento, 20 saída, 3 rescisão | 66 / 66 | 88 / 100 |
       | antes, `data/sample` da LB | 9 aumento, 26 saída, 3 rescisão | 5 aumento, 2 renovação, 58 saída, 17 rescisão | 66 / 54 | 22 / 4 |
       | depois, `data/sample` da LB | 6 saída | 1 aumento, 17 saída, 2 rescisão | 70 / 67 | 88 / 100 |

       As duas primeiras linhas são do `data/sample` de antes da frente LB; as duas últimas, do novo (rebase sobre `de335a3`).

       Com `PERDA_POR_TROCA` 2 e o resto igual, o entrosamento ficou em 88/99: quem segura o número é o titular indisponível não contar troca. A menor satisfação do elenco segue chegando a 0 (reserva que não joga por meses);
     - testes: `semana_do_usuario` em `mercado/tests.rs` (aumento antes de 10 jogos, semestre e contrato perto do fim, lesionado sem queda pelos jogos, teto semanal), `entrosamento::tests` (troca custa 1, lesionado e volta, piso do núcleo, janela das ausências) e `recovery::tests::substituto_do_lesionado_nao_derruba_o_entrosamento`. O `financas_vinte_temporadas` (`--release --ignored`) passa em 104 s com o sample da LB, nível por divisão estável (69/67/64/56/43 em 2027 → 73/67/60/56/43 em 2047).
     - **achado na junção com a LB** (commit `fix(core): liga própria do estrangeiro evita o que vem da continental`): o `the_national_sample_pack_plays_three_seasons` acusou o clube 240 (`ext-argental`) duas vezes em 18/11/2029, na `liga-ext-conmebol-argental` e no Super Mundial. Ele veio do sorteio de estrangeiros da Libertadores, chegou à final e se classificou ao Mundial; a liga própria (frente SB) só evitava as datas das competições com fonte continental, não as de quem se classifica por elas (Super Mundial, Recopa). O `agendar` agora fecha esse conjunto na ordem das origens. Teste `liga_propria_evita_as_datas_do_que_vem_da_continental`.

**Frente FU2 feita (17/12/2026)**, worktree `agent-a4b78eb870efbcdb9`, capturas em `Docs/capturas-fu2-2026-12-17/`:
- telas 48 (faixa do pré-jogo inválido com "Trocar por" e "Corrigir na Tática", perda de encaixe, selo por jogador, Simular travado), 70, 70b, 70c, 71b, 71d e 72b (confirmações), 77 e 79 (assistente: Técnico com atributos e "Mais da ficha", Resumo com cartões e Editar), 84 (autosave que falha avisa no canto), 85 (save estragado abre a `.bak` com o motivo) e 85b (abrindo o save em etapas, com Cancelar);
- desvios da UM: G11 com salário e anos (`PedidoMercado::ProporComTermos`), a tabela de dois lados da 72, o `screens.py` com a 21b/221b, o texto do Comparar;
- desvios da UP: Prêmios com seletor e busca (desenho `Docs/prototipo-telas/fu2-premios-seletor.png`, `fu2-desenhos.figcraft`), camisa do pré-jogo no motor (`LiveCommandDto::Camisa`), V/E/D na demissão (`DismissalView`), cartão Metas na 29, escudo real no cartão do save (PNG `<slot>.escudo.png` ao lado do `.meta`, sem mexer no `FORMAT_VERSION`).
- Capturas: 29, Prêmios com o seletor, 41 (G11), 71d, 72, 77, 79, 84, 85 e o escudo do título nos três tamanhos; a 70 só em 1900 (no compacto o Renovar sai da linha). As 48, 70b, 70c, 71b, 72b, 85b e a demissão ficam cobertas pelas jornadas (`jornadas_fu2.rs`), sem captura: o roteiro do `playtest.rs` não chega nelas sem preparar o mundo (lesão no titular, veterano, caixa para obra). Passos novos no roteiro: `A:<salvar|sair|falha|estraga>`, `V:<Variante>` e `X:<n>`.
- Ficou de fora: ~~a tela 83 (atalhos remapeáveis)~~ (feita na 14B).
- Desvios para aprovar:
  - 71b mostra a meta em vez da mudança de reputação;
  - 77: os campos extras ficam em "Mais da ficha" e os passos são Mundo/Técnico/Opções/Resumo (sem o passo Clube);
  - 79: o nome do save não se edita no Resumo; "Pesa uns X MiB" no lugar do tempo de geração;
  - 84 sem "Salvar em outro lugar…"; 85b com 3 etapas, sem "Conferindo o pack";
  - a regra dos dois cliques segue contando a abertura do modal (o Enter confirma);
  - ~~os termos do G11 se perdem numa contraproposta do clube~~ (14B);
  - o V/E/D da demissão só conta as partidas que o mundo ainda guarda;
  - o PNG do escudo vai como está no pack (sem reduzir);
  - Metas da 29: a meta da diretoria (liga) e as de patrocínio batidas; as metas de copa não ficam guardadas depois da virada;
  - o seletor de competição fecha ao escolher ou ao clicar nele de novo (o Esc só tira o foco da busca);
  - no gerador, a 21b/221b no celular corta em 640.

### Décima quarta rodada: ícones, sons e revalidação

**Plano aprovado pelo usuário (17/12/2026):** A, B e C em paralelo; D no fim.
- **A (achados de tela):** itens 1 a 6 dos "Achados do usuário (17/12/2026)" acima. **Feita (frente 14A, 17/12/2026)**, capturas em `Docs/capturas-14a-2026-12-17/` (passos novos do roteiro: `jogo:<semente>`, `ate:<golContraMarcado|vermelho>`, `vaga`). Desvios: a vaga do expulso recebe o titular por clique (como a troca de vagas da gaveta), não por arrasto; a chance nomeia o clube só no título; a faixa de avisos do ao vivo (gols de outros jogos, "some em 6 s") não é toast e ficou como estava; com a recomposição automática da IA na expulsão (usuário que ainda não mexeu no time), a vaga vazia é a de quem a IA desceu, não a do expulso.
- **B (sobras de tela):** tela 83 (atalhos remapeáveis); classificação no ao vivo compacto e a última linha da narração cortada (P2 do FR-50); fim de temporada no teste de encaixe do FR-50; foco do teclado com diálogo aberto (seção 1); os termos do G11 mantidos numa contraproposta do clube.
- **C (fase 6):** abaixo.
- **Frente 14B feita (17/12/2026)**, capturas em `Docs/capturas-14b-2026-12-17/` (passos novos no roteiro: `I:<semente>` ao 1º jogo de liga, `aba:<n>`, `tabela`, `G:atalhos`, `atalho:<id>`, `tecla:<K>`); jornadas em `game/src/jornadas_14b.rs`:
  - tela 83: Configurações › Atalhos do teclado (`game/src/atalhos.rs`, `screens/atalhos.rs`): telas, +1 dia, Salvar, Buscar (Ctrl+letra), postura (5 teclas), velocidade (3) e Substituir; Espaço, Esc e Tab fixos; conflito com "Trocar os dois"/"Cancelar"; "Restaurar padrões"; `atalhos.txt` no aparelho; o `?` mostra as teclas atuais;
  - ao vivo compacto e celular: aba Classificação com o clube do usuário entre o de cima e o de baixo e "Tabela completa" num modal (no mata-mata, "sem classificação"); a narração só mostra lances inteiros (`LinhasInteiras`);
  - fim de temporada no teste de encaixe do FR-50, nos 4 tamanhos;
  - foco: só a camada modal de maior `GlobalZIndex` recebe foco e atalhos; abrir ou fechar um diálogo solta o foco; o Tab rola a área até o item;
  - G11: a contraproposta do clube a uma proposta com termos vira `Etapa::ContrapropostaClubeComTermos` (variante no fim, sem subir o `FORMAT_VERSION`, como a `ClubeComTermos` da FU2); aceita, os termos vão direto ao atleta.
  - Desvios para aprovar: a aba Classificação com "Tabela completa" e o modal não têm desenho no protótipo (o modal reusa a tabela ao vivo da tela 26; no celular vira folha de baixo); na tela 83 não há o rodapé "mostrando 9 de 16 telas" (a lista inteira rola com a tela) e são 18 telas, como no menu; "C" (comparar na ficha), "F" e "S" do ao vivo e Ctrl+Q seguem fixos (F, S e Q não podem ser tomados); o Esc com um conflito aberto volta às Configurações (pelo rastro) em vez de cancelar.
- **D (fase 7):** abaixo, depois de A, B e C. **Feita (frente 14D, 17/12/2026).**
- **Desvios das frentes UA, UP, UM, FU2 e FU3 ainda abertos:** aceitos como estão (decisão de 17/12/2026), menos os termos do G11 na contraproposta, que vão na B.

- ~~**Fase 6 da seção 5.2:**~~ (feita, frente 14C, 17/12/2026; detalhes abaixo)
  - ~~ícone do jogo na janela, no favicon e no PWA;~~
  - ~~ícones de interface pelo `vectorcraft`/`figcraft`;~~
  - ~~17 sons pelo `soundcraft`, tocados pelo `bevy_audio`.~~
**Frente 14C feita (17/12/2026)**, capturas em `Docs/capturas-14c-2026-12-17/`, fontes dos desenhos e dos sons em `Docs/fontes-14c/`:
- **Ícone do jogo** (`vectorcraft`, `uaifoot-icone-jogo.vectorcraft`): escudo verde (`#4ADE80`) com a bola no fundo `#0F1512`, cantos arredondados; versão maskable de fundo cheio para o PWA. Entra na janela do desktop (PNG de 256 embutido, `winit::Icon`; `Window::name = "uaifoot"` para o Wayland/X11 achar o `.desktop`), no favicon (`favicon.svg` e `favicon-32.png`), no manifest (192 e 512 `any`, 192 e 512 `maskable`, mais o SVG), no `apple-touch-icon`, no `.deb` (hicolor de 16 a 512, `StartupWMClass=uaifoot`) e no instalador do Windows (`.github/installer/uaifoot.ico` com 16, 32, 48 e 256: `SetupIconFile`, atalhos e desinstalar). ~~O `.exe` em si segue sem ícone embutido (precisaria de um recurso no build; o atalho e a janela já mostram o ícone).~~ (feito, frente F1: recurso de ícone pelo `embed-resource` no `game/build.rs`, só no build Windows)
- **Ícones de interface** (`vectorcraft`, `uaifoot-icones.vectorcraft`): os 22 de `ui::ICONS` redesenhados dos caminhos de `gerador/comps.py`, traço 1,8 de ponta redonda, agora em 64 px (eram 48, borravam a 22 px no escala 1,1 de tela densa). Os glifos de texto que sobram (`✓` nas pílulas, `···` do placar, setas ▲▼) ficam: são texto dentro de rótulo, como no protótipo.
- **17 sons** (`soundcraft`, sessão `uaifoot-sfx.session`; Ogg Vorbis mono 44,1 kHz, 140 KB ao todo), em `game/assets/sfx/`, tocados pelo `bevy_audio` (features `bevy_audio` e `vorbis`) no desktop e na web; o tocador externo (`paplay`/`afplay`/PowerShell) e o Web Audio à mão saíram. Pico de -6 a -14 dBFS (true peak abaixo de -1 dBTP). A fila fica no `Game` (`Game::som`) e `audio::tocar_fila` toca cada som uma vez por quadro, no volume das Configurações ao quadrado (Baixo -21 dB, Médio -9 dB; Desligado é mudo):
  - interface ("Sons da interface"): `clique` (toda ação sem som próprio), `confirmar` (ação com o diálogo de confirmação aberto), `cancelar` (Voltar, Cancelar do diálogo), `erro` (faixa de erro), `toast` (aviso de sucesso), `mensagem` (mensagem ou proposta nova no resumo do avanço), `avanco` (o avanço parou com o resumo), `conquista` (o clube do usuário foi campeão);
  - partida ("Som da partida"): `apito` (início de cada tempo), `intervalo`, `fim`, `gol`, `gol-adversario`, `cartao`, `cartao-vermelho`, `substituicao`, `lesao`.
- Testes: `audio::tests` (todo som tem `.ogg` < 16 KB, a pasta não tem som órfão, a fila respeita o mudo e não repete) e `assets_testes` (os 22 ícones em 64 px, o ícone da janela decodifica, o manifest aponta para PNGs do tamanho declarado e tem o maskable, o `sw.js` guarda todos os ícones e sons e nada que não exista).
- Corrigido de passagem: o `sw.js` guardava `NotoSans-*.ttf`, que não existem mais (o `addAll` falhava e o jogo não abria sem rede); a lista agora sai dos arquivos reais e o teste a confere.
- **Dependências:** `lewton` e `ogg` (decodificar Vorbis) e `winit` direto (já estava no `Cargo.lock` pelo Bevy). No Linux o build pede `libasound2-dev` (CI, `release.yml` e `scripts/setup-linux.sh` atualizados) e o `.deb` passa a depender de `libasound2t64 | libasound2`. Na web o `main.js` retoma o `AudioContext` no primeiro gesto (o navegador o cria suspenso).
- **Achado para a A/B:** o cartão "Sobre" das Configurações quebra a versão e o `pack_id` uma letra por linha (a coluna do valor encolhe a zero), nos três tamanhos (capturas `*-config-som.png`).

- ~~**Fase 7:**~~ (feita, frente 14D, 17/12/2026; detalhes abaixo)
  - ~~rodar de novo os quatro agentes de revisão e comparar com os relatórios de 16/12/2026;~~
  - ~~refazer a contagem de cliques e a varredura `r:LxA` nos três tamanhos e em 2560×1080.~~

**Frente 14D feita (17/12/2026).** O relatório comparado está em `Docs/revisao-14d-2026-12-17.md` e as capturas em `Docs/capturas-14d-2026-12-17/`.
- **Revisões refeitas:** `game-ui-ux`, `rust-best-practices`, `rust-async-patterns` e `rust-testing`. Os achados graves (A) de 16/12 estão todos resolvidos nas quatro. Ficaram abertos só itens B ou C e decisões de desenho.
- **Cliques:** toda tarefa frequente fica em até 2 cliques do Início. A exceção é escalar à mão (3), aceita em 16/12. Contratar e renovar abrem a proposta em 2 cliques; a confirmação é o 3º. Mudou desde 16/12: responder à Caixa e aceitar patrocínio caíram de 2 para 1; substituir, de 3 para 2; escalar com o auxiliar, de 3 para 2.
- **Varredura:** nenhuma tela sai da janela nos 4 tamanhos. O teste do FR-50 roda agora também em 2560×1080 e pega texto espremido e texto rente à borda.
- **Corrigido, um commit por correção, com teste:**
  - o cartão Sobre quebrando letra a letra;
  - o nome da camisa da Tática cortado nas duas pontas;
  - o título rente à borda no celular, com o "1.0" caindo sobre o subtítulo;
  - o "GOL do <adversário>" ilegível com clube de cor escura;
  - a posição separada do nome no pré-jogo do celular.

**Achados da 14D para a próxima rodada** (relatório 14D, seção 1):
1. ~~**Início no arranjo largo (N6, M, pede decisão):** "Metas da temporada" lista todas as metas de patrocínio (16 linhas no pack de exemplo) e empurra o "Próximo jogo" para baixo da dobra em 1900×1000. Resumir as de patrocínio numa linha ("12 metas de patrocínio · 3 em risco", com a lista num "ver todas") ou recolher o cartão.~~ (feito, frente AB)
2. ~~**Faixas que rolam de lado no celular (N7, M):** Contratações, Clubes e Técnicos cortam a última coluna rente à borda, sem indicar que há mais. Pôr o degradê na borda direita da `ScrollX`, como o da rolagem vertical.~~ (feito, frente AB)
3. ~~**Técnicos no celular (N8, B):** a linha do ranking vira 4 linhas soltas. Usar o cartão de linha do Elenco no celular.~~ (feito, frente AB)
4. ~~**Calendário no celular (N8, B):** a dica "o dia aberto no detalhe ao lado" não vale, porque o detalhe fica abaixo. Precisa de um texto próprio do celular, nos três idiomas.~~ (feito, frente AB)
5. ~~**Toasts genéricos (F9 de 16/12, B):** "Resposta enviada." e "Substituição feita." devem nomear o objeto ("Saiu X, entrou Y").~~ (feito, frente AB)
6. ~~**Feed sem agrupar (F10 de 16/12, B):** o Início já agrupa no cartão "Ontem"; a tela Feed ainda mostra uma linha por evento.~~ (feito, frente PQ)
7. **Modal de avanço (R4 de 16/12, B):** falta a barra "faltam N dias para o jogo". *(AB: a data grande e a barra "faltam N dias" já estão no modal desde a G6; falta só o dia novo entrando animado, ver abaixo.)*
8. **Rust, sem urgência (B/C):**
   - ~~`injury_modal` com o parâmetro `g` sem uso (`let _ = g;`);~~ (AB)
   - `Res<T>` colide com o `bevy::prelude::Res`;
   - ~~33 `#[allow]` no workspace e 16 no `game/` que poderiam ser `#[expect]`;~~ (AB)
   - ~~`BTreeMap<_, ()>` em `pack/src/recorte.rs:467`;~~ (AB)
   - 16 `assert!(x.is_err())` que aceitam qualquer erro; *(AB: os 6 de `painel_tests` feitos; restam 10)*
   - ~~o diálogo nativo síncrono (`rfd`) segura o quadro enquanto está aberto.~~ (AB)

**Frente AB feita (17/12/2026): os achados abertos da 14D.** Capturas em `Docs/capturas-ab-2026-12-17/`. Um commit por item, cada um com o teste que falha se ele voltar; nada muda o formato do save.
- **N6, Início largo:** as metas de patrocínio viram uma linha ("12 metas de patrocínio · até R$ 479,9 mil em bônus") com "Ver todas (12) ›" para o Meu clube, que as lista. O "Próximo jogo" volta acima da dobra em 1900×1000. Desenho novo `Docs/prototipo-telas/ab-01-inicio-metas-resumidas.png` (`ab-desenhos.figcraft`). Teste `inicio_largo_mostra_o_proximo_jogo_acima_da_dobra`.
- **N7:** `ui::scroll_x_fades` põe o degradê de 24 px na borda direita de toda faixa `ScrollX` enquanto há mais à direita, na cor do fundo de trás. Teste `faixa_que_rola_de_lado_avisa_que_ha_mais` (Contratações e Clubes a 360×640; em Técnicos, no cartão novo, a faixa já cabe inteira).
- **N8:** Técnicos no celular em cartão, como a tela 218 (posição, iniciais, nome e clube, reputação; o cartão abre a ficha); a dica do Calendário diz "abaixo" no celular. Testes `tecnicos_no_celular_em_cartao_numa_faixa` e `dica_do_calendario_segue_o_arranjo`.
- **F9:** "Resposta enviada: Aceitar · Proposta de clube." e "Saiu X, entrou Y.". Testes `substituicao_avisa_quem_saiu_e_quem_entrou` e a checagem nova em `responder_a_caixa_mantem_a_tela`.
- **N11, diálogo nativo:** o `rfd` abre numa thread (`Game::dialogo`, um por vez) e o fluxo segue no quadro pelo `Game::dialogo_poll`; o wasm segue com o seletor da página. Teste `dialogo_de_arquivos_nao_segura_o_quadro`.
- **N9, N10 e achados 12 e 3 (em parte) de boas práticas:** `injury_modal` sem o `g`; `allow_attributes = "deny"` no workspace e no `game/` (com `allow_attributes_without_reason` no `game/`), os `#[allow]` viraram `#[expect]` e os que nunca disparavam saíram; `BTreeSet` no recorte; os 6 `is_err()` de `painel_tests` conferem o motivo.
- **N12:** o FR-50 mede também 1900×1000, a folha "Mais" e um modal de confirmação (`mais_e_confirmacao_cabem_nos_tamanhos_padrao`).
- **Desvios (aprovados pelo usuário em 17/12/2026):** (1) N6: a meta de patrocínio não tem estado no motor (só alvo e bônus), então o resumo não mostra "as mais próximas de vencer" nem "N em risco": traz a contagem e a soma dos bônus; (2) no Início largo o "Ver todas (12)" quebra para a linha de baixo do resumo quando não cabe ao lado.
- **Ficou aberto, com o motivo:**
  - R4, o dia novo entrando animado no modal de avanço: a árvore da UI é refeita a cada mudança e o Bevy não tem opacidade de subárvore; a animação dispararia de novo a cada redesenho. Pede um componente de entrada que sobreviva ao redesenho.
  - ~~F10, o Feed agrupado: decisão de desenho (agrupar por dia e tipo, com expandir) sem prancha; o Início já agrupa no "Ontem".~~ (feito, frente PQ)
  - `Res<T>` que colide com o `bevy::prelude::Res`: renomear mexe em todo o `career.rs`, que a frente FE está mudando (16.1/16.2, 17.3); fica para depois da FE.
  - os outros 10 `assert!(x.is_err())` (`gestao_tests`, `storage`, `session_live_tests`, `offers_tests`, `classicos`): pedem descobrir o erro de cada um; sem urgência.
  - clones redundantes, passagem por valor, clamp + cast e o `unwrap_or(0)` do recorte (C), o autosave síncrono e as closures do `web.rs` (async, desprezíveis), o dourado até o 1.0: como estavam na 14D.
  - o `CLAUDE.md` ainda diz "opt out with a narrow `#[allow]`" para os hosts; agora é `#[expect]` (o lint nega `#[allow]`). Não foi mudado nesta frente.

**Frente PQ feita (17/12/2026): pendentes pequenos antes do formato 1.0.0.** Um commit por item, cada um com o teste que falha se ele voltar; nada muda o formato do save (`FORMAT_VERSION` e dourados intactos). Capturas em `Docs/capturas-pq-2026-12-17/`.
- **Artigo da competição:** `i18n::comp` põe o artigo pelo gênero da primeira palavra do nome (o/a, do/da, no/na e plurais; el/la em espanhol; nada em inglês): "7º no Campeonato Maranhense", "Artilheiro do Campeonato…", "Seleção da Copa…". Sem campo novo no pack: masculino nas palavras da lista (Torneio, Troféu, Mundial…) e nas terminadas em "o"/"ão" (menos "ção"); o resto é feminino ("a Premier League"). Teste `artigo_da_competicao_segue_o_genero_do_nome`.
- **Meta "passar 0 fase(s)":** quando a previsão é cair na 1ª fase, a competição fica sem meta; a fase única de grupos vira meta de colocação no grupo, como a liga de fase única. Teste `copa_sem_fase_a_passar_nao_vira_meta`.
- **Diálogos de tática e de PNG:** o "Importar tática" e o PNG do editor de packs abrem o `rfd` numa thread, pelo `Game::abrir_dialogo`/`dialogo_poll` da AB (`Escolha::Tatica` e `Escolha::Png`). Teste `dialogo_de_tatica_e_de_png_nao_segura_o_quadro`.
- **Grupos por potes:** com `GroupConstraint::potes`, os mesmos clubes da lista do pack seguem a ordem dela (1ª temporada e grupos padrão do Paulista enquanto os 16 estão na divisão); com outros clubes (acesso e rebaixamento), do mais forte ao mais fraco pela força do elenco, como o `f.s.j` do Brasfoot. O importador passa a pôr potes nas ligas nacionais com grupos (antes sorteadas); vale para os packs gerados de novo (os de `uaipacks/` não foram regerados). `brasfoot-bra` joga 3 temporadas no `uaifoot sim` sem erro. Testes `potes_seguem_o_pack_e_depois_a_forca` e `liga_nacional_com_grupos_usa_potes`.
- **Feed agrupado (F10):** desenho `Docs/prototipo-telas/pq-01-feed-agrupado.png` (`pq-desenhos.figcraft`). Cabeçalho por dia ("Hoje · 02/01", "Ontem · 01/01", "dd/mm") e, no dia, as notícias da mesma etiqueta num grupo ("3 notícias de mercado", a primeira e "e mais 2", "Ver 3 ›") que abre no lugar e recolhe; evento sozinho segue como linha. Teste `feed_agrupa_por_dia_e_tipo`.
- **Web no navegador:** `brasfoot-bra` e `brasfoot-full` no Chrome headless, do "Importar .uaipack" à virada e ao save: pico de 203 e 559 MB de memória wasm (703 e 937 MB na aba), abaixo do teto de 2 GB. Tabela e roteiro em `Docs/importador-brasfoot-testes.md` (seção da frente PQ), script `scripts/medir-web.mjs`.
- **Desvios para aprovar:** (1) F10: o grupo junta pela etiqueta que a linha mostra, não pelo tipo do motor (o "mercado" do motor traz compras e rumores, que viram dois grupos); o cabeçalho "N evento(s)" ficou acima do primeiro dia; (2) potes: a 1ª temporada das ligas nacionais segue a ordem do `.cfg` (como a nota da S7) e as seguintes a força do elenco, que é a do `f.s.j`; (3) o artigo sai de uma regra pelo nome, sem campo no pack: nomes de país sem artigo em português ("Israel 1") ganham o feminino.
- **Ficou aberto:** a captura do fim de temporada com o artigo (o passo `Z` do playtest parou antes da virada com o pack de exemplo; a regra tem o teste); o `brasfoot-full-assets` na web; os tempos de importar e escolher na web (o roteiro espera tempo fixo).

Depois: seção 7 (Brasfoot local, só no PC do usuário) e o formato 1.0.0 de verdade ("Depois, em ordem", item 5).

### Fechamentos

- **15.6** (feito, menos o release estável, que é do Épico 9)**:** formato do save congelado no 1.0.0, cadeia de migração a partir dele, pack editado jogável, tela Sobre com versão e `pack_id`, release estável.
- **19.3** (feito; a jornada do comparador 21.1 entrou)**:** todos os critérios da 1.0.0 mais multi-país, leilão, peneiras, continentais globais, Live Table, Overhaul, rivalidades, comparador, recordes, táticas portáveis (21.3), idioma (21.4) e migração 1.0.0→1.1.0.
- Antes deles, fechar o que ficou parcial: ~~10.10 (nível médio por liga)~~, ~~16.1 e 16.2 (Continuar e Saves), 17.1, 17.3 e 17.5 (PNGs na UI, importar do Brasfoot no `game/`, teste do editor), 21.3 e 21.4~~ (feito, frente FE, 17/12/2026; o que cada história tinha e o que entrou está nas notas de cada spec em `_bmad-output/implementation-artifacts/`; desenhos em `Docs/prototipo-telas/fe-fechamentos.*`, capturas em `Docs/capturas-fe-2026-12-17/`).
  - **16.1:** `pack_id` no cartão Continuar; Continuar pula o save mais novo de outro formato (ou estragado) com aviso; sem save que abra, o botão fica desabilitado com o motivo e o Novo jogo vira a ação primária.
  - **16.2:** filtro Todos/Manuais/Autosaves; o save de outro formato aparece com a etiqueta e o Carregar desabilitado.
  - **17.1:** `PackEdit::Imagem` no motor (só PNG até 1 MB, camisa 1 a 3, clube que existe) e, no editor, prévia, "Trocar…" e "Remover" de escudo, mini-escudo e camisas.
  - **17.3:** países por código (vazio = todos) e com ou sem as imagens na importação. Ficou: barra por registro (o importador só avisa o fim da leitura).
  - **17.5:** jornada sem `#[ignore]` do Editor ao jogo pelos botões (`jornadas::fe::editor_troca_escudo_exporta_e_vira_jogo`). Ficou: importar *save* do Brasfoot (a 17.4 foi reescrita).
  - **21.3:** no desktop o Importar tática abre o diálogo e aplica a escolhida (antes, a mais recente); exceção dos `PlayerId` registrada no AD-26.
  - **21.4:** erros do IndexedDB (web) no catálogo, nos três idiomas. Ficou, como decidido em 16/12/2026: datas e moeda no formato brasileiro e sem revisão por falante nativo.
  - ~~**Achado:** o nome do arquivo do pack instalado (`career::pack_file`) corta o `pack_id` em 60 caracteres, o que deixa só parte do hash: dois packs editados do mesmo pack no mesmo dia podem cair no mesmo arquivo.~~ (feito, frente VI: com nome longo, 43 caracteres e um FNV-1a do `pack_id`; os já instalados seguem achados pelo nome antigo)

### Depois, em ordem

1. Épico 9 (seção 3): dados reais, `fetch`/`build`, escudos, exclusão, release com o pack embutido, instaladores, CSP e aviso de versão nova no site, tela Sobre, relatório de erro, e a fase 0d da seção 5.2 (imagens sob demanda, junto com os escudos reais).
2. Seção 5: refinamento de UI/UX.
3. Seção 6: limpeza (só depois da frente M).
4. Seção 7: Brasfoot local.
5. ~~**Por último: o formato 1.0.0 de verdade.** O 1.0.0 é a primeira versão liberada. **Parte adiantada em 16/12/2026 (junção da frente G, save v56):** o 1.1.0 artificial saiu (passo `v54_para_v55`, `formatos_anteriores`, dourados `save-1.0.0.*`, `save-1.1.0.*` e o `save-v55.*` da frente K, `FORMATOS`/`FORMAT_1_0_0`); `PASSOS` ficou vazio e a infraestrutura da cadeia segue coberta por testes com cadeia sintética em `crates/save/src/migration.rs`; o cartão Sobre mostra só o número do formato. Até o release, cada junção que muda o formato sobe `FORMAT_VERSION` uma vez e regenera os dourados, sem passo de migração. **Sobra para o release:** congelar o dourado do formato que sair (com a versão semântica 1.0.0 no Sobre) e começar a cadeia por ele. Texto original: Tirar o 1.1.0 artificial da frente K (passo `v54_para_v55` em `crates/save/src/migration.rs`, campo `formatos_anteriores` no `SimState`, dourados `save-1.0.0.*`, `save-1.1.0.*` e `save-v55.*`, tabela `FORMATOS`/`FORMAT_1_0_0` em `crates/save/src/format.rs`); manter a cadeia de migração, o teste do pack editado, o cartão Sobre e a migração no `uaifoot sim`. No release, congelar o dourado 1.0.0 com o formato que sair e começar a cadeia por ele; um 1.1.0 só existe quando houver mudança real de formato depois do release.~~ **Feito (frente F1, 17/12/2026):** o formato 74 virou o `1.0.0` (`FORMAT_1_0_0`, `FORMATOS`, `formato_semver`); o dourado `save-v74` passou a `tests/golden/save-1.0.0.*`, que nunca mais se regenera (o `content_hash` também fica fixo no teste); `PASSOS` começa nele, vazio, e o teste `cadeia_real_vai_do_1_0_0_ate_a_atual` exige o passo a cada formato novo; o guarda `released_formats_load_forever` abre, reproduz e joga 5 dias com o dourado de cada formato liberado; os `save-v<N>` são todos anteriores e recusados; o `uaifoot sim` joga um save `1.0.0` (com `.v74.bak` quando migrar); o Sobre mostra "1.0.0 (74)". O `virada-session.hash` não mudou (o estado é o mesmo). O `CLAUDE.md` passou a pedir formato novo, passo de migração e dourado novo a cada mudança de formato. De quebra, o `.exe` do Windows ganhou o ícone embutido (`embed-resource` no `game/build.rs`, só com host Windows; conferido no CI `windows-latest`).

## 4.3 Achados jogando (17/12/2026, a fazer)

Anotados pelo usuário numa partida de teste. Distribuídos nas rodadas da seção 4.2: a parte de core vai na décima segunda (frentes MK, AV e a nova TC) e a de tela na décima terceira (UA, UM e UP). O destino está entre colchetes em cada item.

### Mata-mata e pênaltis

1. ~~A tela do campeonato não mostra direito a fase de mata-mata (chaves, confrontos, quem passou). [UP]~~ (feito, frente UP: `screens/chave.rs`, chave em colunas da tela 82 com "A definir" e o vencedor herdado, e uma rodada por vez no celular (282); na ficha da competição e na tela do campeonato, onde as copas só de mata-mata do clube viram abas)
2. ~~A classificação para o mata-mata de qualquer campeonato dá um bônus em dinheiro ao clube. [MK]~~ (feito, frente MK: `premio_mata_mata` na abertura da chave ou final que vem do topo da fase de pontos da própria competição; playoff e entrada fixa não contam)
3. ~~A diretoria manda uma notificação agradecendo a classificação para o mata-mata, em qualquer campeonato. [MK]~~ (feito, frente MK: evento `ClassificadoMataMata`, só para o clube do usuário)
4. O jogo ao vivo não deixa claro que a partida é de mata-mata (fase, ida/volta, placar agregado). [AV no contrato, UA na tela] (contrato feito na frente AV: `MatchLiveDto::knockout`)
5. O jogo ao vivo não mostra a disputa de pênaltis (cobrança a cobrança, quem converteu ou errou, quem passou) nem deixa escolher a ordem dos batedores. Quer uma tela própria da disputa, mostrando cada cobrança uma a uma com narração (batedor, goleiro, gol, defesa ou erro), no ritmo de quem acompanha, para dar emoção. [AV no contrato, UA na tela] (contrato feito na frente AV: `MatchLiveDto::shootout`, `shootout_outcome` no lance e `LiveCommandDto::OrdemDosBatedores`)
6. A partida só começa quando o usuário mandar; os pênaltis também. [AV no contrato, UA na tela] (contrato feito na frente AV: pré-jogo e `MatchStepOutcomeDto::Shootout`, a disputa espera o passo seguinte)

### Troféus

Regra: o save guarda o campeão de cada campeonato em toda temporada, e esse título conta na pontuação dos clubes e dos técnicos e nos rankings nacional e internacional. Conferido no código em 17/12/2026: o campeão já fica no save (`CompetitionSummary::campeao` em `crates/core/src/competitions/history.rs`, que sobrevive à compactação; `TituloTecnico` no técnico; `HistoricoAnterior` com os títulos do pack). O ranking da CBF e o de técnicos já contam títulos. ~~O ranking internacional ainda não usa títulos: o coeficiente de `crates/core/src/competitions/continental.rs` é a força média dos primeiros da liga, sem campanha continental. A troca vai na frente CT.~~ Feito na frente CT: o coeficiente conta as campanhas e os títulos internacionais do save e do pack. Então os itens 7 e 8 são de tela.

7. ~~A tela de campeão não mostra o troféu, e a galeria também não. [UP]~~ (feito, frente UP: `ui::trophy` no cartão da competição encerrada, também no celular, nas estantes da sala de troféus, nos títulos e campeões do fim de temporada e na ficha do clube)
8. ~~A galeria de troféus do clube não mostra o que o clube ganhou. [UP]~~ (feito, frente UP: salas de troféus do clube (tela 45, estantes com taça e anos, linha do tempo com vices) e do técnico (tela 46), em `screens/salas.rs`, abertas pela ficha)

### Técnico, cursos e auxiliar

Regra: tudo desta parte (cursos do técnico, escolha do auxiliar e cursos do auxiliar) é pago com o dinheiro do técnico, nunca com o do clube.

9. ~~Ao clicar em inscrever num curso, a tela não indica o que aconteceu e fica no mesmo estado (falta resposta visual: inscrito, sem dinheiro, já feito etc.).~~ **Feito** na UM (17/12/2026): o estado aparece antes do clique (botão desabilitado com quanto falta, o requisito, já feito ou no teto) e depois ("Inscrito · começa amanhã", "Em andamento até dd/mm"). [UM]
10. ~~Novos cursos~~ (core feito na TC, 17/12/2026; tela feita na UM, Carreira 21b): para poder treinar seleções e clubes no exterior, e cursos que dão pontos de atributos do técnico, com efeito no time. O técnico pode fazer mais de um curso. [TC no core, UM na tela]
11. ~~Novo atributo do técnico que ajuda a melhorar a moral dos jogadores.~~ **Feito** na TC: liderança. [TC]
12. ~~Escolher o auxiliar~~ (core feito na TC; tela feita na UM: 3 perfis com forte e fraco, contratar e trocar; o curso do auxiliar entra na lista de cursos): na carreira do técnico, poder escolher o auxiliar (com pontos fortes e fracos que ajudam no controle do time) e comprar cursos para ele. [TC no core, UM na tela]
13. ~~O ranking de técnicos não faz sentido: o 1º da lista tem reputação 0,3.~~ **Feito** na TC: com o pack bra, o top 6 fica entre 4,5 e 6,0. [TC; ranking da C3]

### Time

14. ~~Entrosamento~~ (core feito na TC; indicador feito na UM, no card do auxiliar na Carreira): indicador de entrosamento do time, que afeta o desempenho e melhora a moral. [TC no core, UM na tela]

### Prêmios e fim de temporada

Já existem (`crates/core/src/career/premios.rs`, guardados para sempre no save): Bola de Ouro, técnico do mês, do ano e revelação, melhor clube, melhor país, melhor de cada posição, artilheiro de cada competição e o melhor em campo de cada partida (`is_man_of_the_match`). Faltam:

15. ~~Títulos do jogador~~ (core feito na TC; tela feita na UP: cartão "Títulos" na ficha do jogador): no fim de cada campeonato, gravar o título no histórico de cada jogador do elenco campeão (muda o save). [TC no core, UP na tela]
16. ~~Craque do campeonato~~ (core feito na TC, mínimo de 3 jogos; tela feita na UP: prêmios e fim de temporada): o melhor jogador de cada competição, pela soma dos melhores em campo e pelas notas. [TC no core, UP na tela]
17. ~~Seleção do ano~~ (core feito na TC, 4-3-3; tela feita na UP: campo 4-3-3 por campeonato e a geral em lista, na tela de prêmios): 11 jogadores numa formação fechada, pelas notas da temporada, a geral e uma por campeonato. Hoje há só um melhor por posição, sem formação. [TC no core, UP na tela]
18. ~~Tela de fim de temporada: o usuário jogou uma temporada inteira e ela não apareceu. Deve mostrar campeões, prêmios (Bola de Ouro, técnico do ano, craques, seleção do ano, artilheiros), títulos do clube e do técnico, acessos e rebaixamentos. É a G10 da UP; se a virada não abre nada hoje, corrigir antes como bug. [UP]~~ (feito, frente UP: o bug era a virada própria das ligas europeias, que não emitia `ViradaDeTemporada`; o `advance_step` agora para com `SeasonEnd` no dia dela. A tela segue a 29 e o desenho `up/29b`: campanha por competição, diretoria, destaques, títulos do clube e do técnico, e "O mundo em AAAA" com campeões, acessos e prêmios do país do clube)
19. ~~Tela de prêmios: não existe.~~ (feito, frente UP: tela Prêmios com seletor de ano, prêmios gerais, país e competição, seleção 4-3-3, craque e artilheiro; e tela Rankings com CBF, clubes e ligas no mundo; botões em Competições e "Ver todos os prêmios" no fim de temporada) Hoje os prêmios aparecem só no filtro "Prêmios" do feed e, os do próprio técnico, na Carreira (`game/src/screens.rs`). Falta uma tela que mostre os prêmios de cada temporada, com seletor de ano: Bola de Ouro, técnico do ano, melhores por posição, seleção do ano, craques e artilheiros de cada campeonato. Os dados já estão no save (`Premiacoes`, nunca podado). [UP]
20. Regra para toda tela com várias competições e países (prêmios, artilharia, campeões, competições, galerias): escolher primeiro o país e depois a competição, e só então carregar e mostrar os dados daquela competição. Nunca montar a lista de todas de uma vez (memória e tempo, ver o teto de RAM da web). Começa no país e na competição do clube do usuário. [UP e UM; ~~a view do engine passa a receber país e competição~~ feito na TC para os prêmios (`FiltroPremios`, `competicoes_premiadas_view`); a UP segue a regra nos prêmios (país e competição em chips, começando no do clube) e no fim de temporada (só o país do clube e as competições que ele jogou); artilharia e a lista de competições ainda devolvem tudo]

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
6. **Pedidos de 16/12/2026.**
   - **Skill obrigatória:** todo o trabalho de UI/UX desta seção passa pela skill `/game-ui-ux`.
   - **Modal de mudança de dia mais lento**, para dar tempo de ver o que está acontecendo (jogos do dia, resultados, eventos).
   - **Layout que se adapta, não só escala.** Em tela grande a interface não pode só aumentar o texto: manter o mesmo padrão de visualização (densidade, proporções, largura de conteúdo) em telas pequenas e grandes.
   - **Sons e ícones gerados por MCP** (ex.: `soundcraft` para sons, `vectorcraft`/`figcraft` para ícones), e criar **um ícone para o jogo** (janela, favicon do wasm e atalho).
   - **Rolagem visível.** Toda tela com conteúdo maior que a janela deve rolar e indicar que há mais para ver (barra de rolagem, sombra ou degradê na borda); hoje parece página única sem indicação.
   - **Importar e exportar com navegação de pastas** (pedido de 16/12/2026). No PC, toda tela que importa ou exporta abre uma tela para navegar nas pastas. Ao importar, escolhe-se o arquivo ou a pasta; ao exportar, o destino e o nome. Vale para a base do Brasfoot, o `.uaipack` (Novo jogo e Saves), os saves (hoje pela pasta `troca/`, sem aviso de onde fica), as táticas e o pack exportado pelo Editor. **Decidido em 16/12/2026: diálogo nativo do sistema** (crate `rfd`, dependência nova). Na web continua o seletor de arquivo do navegador.
   - **Foco de toda a seção 5** (pedido de 16/12/2026): qualidade visual, resposta visual a cada ação, minimalismo e usabilidade. Na dúvida entre mostrar mais ou mostrar melhor, mostrar melhor; tirar o que não ajuda a decidir.
   - **Início com as competições em disputa** (pedido de 16/12/2026): o Início mostra os campeonatos que o clube está disputando nesta temporada (estadual, Série, copas, continentais), com a posição ou a fase atual de cada um e o próximo jogo; um clique abre a ficha da competição.
   - ~~**Tática e campo mais legíveis**~~ (pedido de 16/12/2026; feito, frente F). Campo em pé na proporção do protótipo, com faixas, áreas e círculo; camisas com número, nome, funções C F P E, lesão e o selo de perda por posição (classe da P2); goleiro cinza com contorno duplo; discos ao vivo de 26 px com número de 11 px; reservas ligadas ao escolhido. As posições vêm de `pitch::Spread` (linha pela grade, corredor pela função), conferidas contra as faixas reais de `Docs/formacoes-referencia.md` §7; o 4-3-3 do pack virou o clássico (VOL e dois MC). Capturas antes e depois em `Docs/capturas-campo-2026-12-16/`. As sobras foram feitas na frente F2: número da camisa na Tática desde o dia 1 (a Tática usa a numeração exibida do Elenco e do ao vivo), pendurado na Tática (view com `yellowCards`/`hanging`, cartão âmbar na camisa, na lista e na legenda), camisa legível no gramado nos dois campos (contraste WCAG 3:1, secundária ou reserva quando a camisa se perde no gramado; ao vivo com a camisa da partida), ao vivo em pé no celular e discos do mesmo time sem encostar em movimento (folga em px do campo desenhado). Capturas `*-f2` na mesma pasta. Restam: o arranjo de celular do ao vivo segue o do desktop empilhado (placar, controles e abas de `64-m-ao-vivo` ainda não); pendurado sem desenho no pré-jogo (25) e na prancha de estados (40).
     - **Identidade dos times no campo:** o escudo de cada time no seu lado do campo; os discos dos jogadores com a camisa do time (ou o escudo), usando os PNGs do pack sob demanda (frente W) e as cores do clube quando não houver PNG; os dois times sempre distinguíveis (camisa reserva quando as cores se confundem).
     - **Escolher a camisa da partida:** no pré-jogo, o técnico escolhe com qual camisa (1, 2 ou 3) o time joga; o adversário da IA escolhe uma que não se confunda. Precisa de motor: um comando para a camisa da partida, guardado no jogo e mostrado nas views do pré-jogo e do ao vivo (pode mudar o formato do save). Fazer o comando antes, numa frente de Core.
   - **Nenhuma tela chapada.** Toda tela tem indicação visual de estrutura (cartões, separadores, profundidade, destaque do que está ativo), nada de blocos planos sem hierarquia.

### 5.0 Protótipo das telas (16/12/2026): o padrão a implementar

**Regra de implementação (16/12/2026): seguir o protótipo fielmente.** O `game/` reproduz as telas de `Docs/prototipo-telas/` com fidelidade: arranjo, componentes, cores, tamanhos, textos e estados. Vale para os três tamanhos (1440×900, 1000×620 e 360×640). Desvios só com aprovação do usuário, registrados nesta seção. Se faltar o desenho de uma tela, estado ou variação, ele é criado antes de implementar, pelo MCP de design (`figcraft`, ou `vectorcraft` para ícones), seguindo o mesmo padrão. O desenho novo entra no gerador (`gerador/screens.py`) e em `Docs/prototipo-telas/`.

O protótipo em `Docs/prototipo-telas/` é a referência visual e de interação da seção 5, no lugar do `Docs/prototipo-final-uaifoot.html`. Ele foi feito no figcraft a partir das telas atuais do jogo (capturas em `atual/`).

**Arquivos:**
- 101 PNGs, mais o `prototipo-telas.figcraft` (os PNGs das telas novas da frente D, 16/12/2026, saem do SVG pelo Chrome headless com a fonte Inter);
- os SVGs, e o gerador em Python (`gerador/`, com `python3 gerador/screens.py`).

**Telas:**

| Faixa | Conteúdo |
|---|---|
| 00 a 39 | as telas do jogo, inclusive os alertas do ao vivo (33 a 39) |
| 40 | a prancha de estados |
| 41 a 44 | proposta de contratação, busca Ctrl+K, atalhos do `?` e estado vazio |
| 45 e 46 | salas de troféus do clube e do técnico |
| 47 a 49 | encaixe de posição (Natural, Boa, Aceitável, Ruim, Emergência, §3.1 de `Docs/regras-posicoes-taticas.md`) e escalação inválida: Tática, pré-jogo com o Apito travado e substituição; variações 53b, 54b, 63b e 65b no compacto e no celular. Na 47, o cartão "Auxiliar sugere" com remanejamento (sai, muda de vaga, entra) e a dica do Apito travado; na 49, o reserva com troca travada a 40% e o motivo legível |
| 39b | faixa de aviso do ao vivo com a sugestão do auxiliar e "Trocar" num clique |
| 70 a 73 | confirmações: renovar contrato, pedir demissão, empréstimo bancário e recusar patrocínio |
| 74 a 76 | ao vivo: disputa de pênaltis, revisão do VAR (75b com a decisão na faixa de avisos) e aba "Funções" da gaveta |
| 77 a 79 | Novo jogo, passos 2 a 4: técnico, clube e resumo (mesma moldura do passo 1) |
| 80 | comparar jogadores (atalho `X`), até 3 lado a lado |
| 81 e 82 | ficha da competição com fases: fase de grupos e chave do mata-mata da Liga dos Campeões |
| 57 e 67 | menu "Mais" aberto no compacto (popover do trilho) e no celular (folha inferior) |
| 83 | Configurações › Atalhos do teclado: troca, captura da tecla e conflito |
| 84, 85 e 85b | erro de autosave (aviso fixo até resolver), erro ao abrir o save (com a cópia .bak) e o carregamento do save |
| 86 a 88 | tema claro, só para decisão: prancha de tokens com o contraste calculado, Início e Tática no claro |
| 50 a 56 | compacto 1000×620 |
| 90 a 93 | compacto 1000×620 de Contratações, Calendário (mês + agenda), Classificação e Finanças |
| 60 a 66 | celular 360×640 |
| 94 a 97 | celular 360×640 de Contratações, Calendário (semana + agenda), Classificação e Finanças |

**Validação.** Foi validado com a `/game-ui-ux` em `Docs/revisao-prototipo-ui-ux-2026-12-16.md`: aprovado com ressalvas, com 38 achados (8 A, 17 M e 13 B). **Os 38 achados já foram corrigidos no próprio protótipo**, tanto os de impacto A quanto os de M e B. A tabela de correspondência está no fim do relatório.

**Decisões de 16/12/2026:**

1. **Alerta de gol.** É um modal de 3 s, para os dois times (o do adversário leva a cor dele).
2. **Substituição.** A troca vai direto para a fila, com Desfazer e sem "Confirmar trocas": o aviso "Trocar" mais quem entra somam 2 cliques.
3. **Avisos do ao vivo que não pausam.** Aparecem numa faixa sob o placar, um por vez, e somem em 6 s. Nunca cobrem o campo nem a narração; a fila de avisos abre com Tab.
4. **Faixa "AO VIVO" do mundo no rodapé.** Sai. O cartão "Ontem" no Início e o Feed cobrem esse conteúdo.
5. **Tema claro.** Entra no jogo, com o escuro como padrão. A referência é a prancha de tokens e as telas 86 a 88. Nas Configurações, as opções são Escuro (padrão), Claro e Sistema.
6. **Cores da condição** (16/12/2026). Cortes do protótipo em todo o jogo: verde a partir de 86%, âmbar de 66 a 85%, vermelho em 65% ou menos ou lesionado. O `tone()` do `game/` deixa os cortes 55 e 35. Feito na frente F2: `condition_tone()` em camisas, listas da gaveta, Elenco, ficha e pré-jogo (`tone()` segue para moral, forma e confiança).
7. **Padrões da frente D3 aprovados** (16/12/2026): ficha do técnico novo com soma fixa de 30, todos os atributos começando em 5 e ajustados com − e +; no celular, alertas e confirmações em folha que sobe de baixo, com a ação principal em largura total, e no compacto em modal sobre a partida; renovar e emprestar com termos fixos no compacto e no celular, com − e + só no desktop; mini-campo da gaveta ao vivo de 270×400 com os 11 nomes e a força já com a perda por posição.
8. **Patrocínio** (16/12/2026): na Caixa, o usuário escolhe qualquer oferta da cota, com Aceitar e Recusar em cada uma.
9. **Propostas de emprego ao desempregado** (16/12/2026): vagas reais primeiro (clube sem técnico ou com o técnico ameaçado); convites de clubes com técnico empregado só completam a lista.
10. **Gaveta ao vivo** (16/12/2026): chega aos 270×400 do protótipo com posições próprias da gaveta (corredores mais estreitos que funcionem nas 8 formações), mantendo a fonte mínima de 12 px. Até lá fica em 325 px.
11. **Camisa no campo pequeno** (16/12/2026): a linha "100 62" (condição colorida e força, sem % nem ponto) com a legenda da Tática fica aprovada para celular, Tática a 1000 px e gaveta.

**Regras que viram componente no `game/`:**

- **Três classes de alerta no ao vivo.**
  - Pausa até decidir: lesão que tira de campo e expulsão. Têm o selo "Jogo pausado", sem relógio, e sempre "Decidir depois".
  - Pausa curta: gol e pênalti. Têm a mesma barra de contagem e "Esperar".
  - Aviso: faixa sob o placar.
  - Nas Configurações entra "Pausar a partida em".
- **Cor neutra para o goleiro** (`#d1d5db`), com contorno duplo da cor do time.
- **Contraste e tamanho de texto.** Nenhum texto com alfa, piso de 11 px, e vermelho de texto `#fca5a5`.
- **Rolagem visível em toda lista.** Barra de 6 px, degradê na borda e "mostrando N de M".
- **Cinco estados em todo componente**: repouso, hover, pressionado, foco e desabilitado (com o motivo na dica). Toda ação tem um toast de resultado.
- **Barra lateral.**
  - Ícones em todos os itens.
  - "Sair ao título" ao lado de "Salvar".
  - No compacto vira um trilho de 60 px com "Mais"; no celular, uma barra inferior com 5 itens e o botão principal fixo acima dela.
- **"Saldo" para dinheiro;** "Caixa" fica só para a Caixa de entrada.
- **Contagem de pendentes com uma fonte só**: o selo, a aba e o Início mostram o mesmo número.
- **Dois componentes de aba**: abas sublinhadas para trocar de vista, segmentado para filtro.
- **Seta ▼ na coluna ordenada.** A borda verde na força só aparece quando o jogador é melhor que o seu titular na posição.
- **Vírgula decimal** em todos os números.
- **Fichas com rastro** (Clubes › União Zanto), sem um segundo "Voltar".
- **Barra de cima.**
  - Mostra a data e o próximo jogo de cada momento.
  - "+1 dia" fica desabilitado no pré-jogo, no pós-jogo e no fim da temporada.
  - Nas propostas de emprego, a casca é "sem clube".
- **Atalhos.**
  - Comparar passa a ser `X`.
  - Postura `Q W E R Y`, velocidade `1 2 3`, pausar `Espaço`.
  - Com um modal aberto, só valem os atalhos dele.

**Funções novas no protótipo, ainda sem motor ou sem tela no `game/`:**

- Sala de troféus do clube: títulos por competição, anos e linha do tempo.
- Sala de troféus do técnico: títulos por clube e prêmios individuais, como técnico do ano.
- Ordem dos batedores de pênalti.
- "Aceitar a melhor" proposta direto no Início.
- Distribuir pontos de atributo do técnico na Carreira.
- Banco recolhido no pré-jogo.
- Nível de caos nas Configurações.
- Proposta de contratação com valor, parcelas, salário, contrato e chance de aceitar.

**Ainda em aberto:**

- **Fonte.** O protótipo usa Inter e o jogo usa Noto Sans: adotar a Inter, ou redesenhar o protótipo na Noto Sans?
- **Ícones da barra lateral.** O protótipo os mostra sempre: confirmar.

### 5.1 Revisão do código Rust (junto da seção 5)

Uma revisão de todo o Rust (`crates/` e `game/`), com **um agente por skill**, cada um gerando um relatório de achados ordenado por impacto antes de qualquer correção:

1. `/rust-testing`: cobertura, testes de unidade e integração, property-based, testes headless do `game/`.
2. `/rust-best-practices`: idiomas, erros, ownership, APIs públicas, clippy além do `-D warnings`.
3. `/rust-async-patterns`: uso de async/concorrência onde existir (wasm, IndexedDB, I/O dos hosts) e se faz sentido onde não existe; respeitando as regras de determinismo do `core`.

Feita em 16/12/2026. Relatórios: `Docs/revisao-ui-ux-2026-12-16.md`, `Docs/revisao-rust-best-practices-2026-12-16.md`, `Docs/revisao-rust-async-2026-12-16.md` e `Docs/revisao-rust-testing-2026-12-16.md`.

### 5.2 Próximos passos (decididos em 16/12/2026)

**Decisões:**

1. **Sons de interface no desktop:** usar `bevy_audio`, aceitando a dependência ALSA; o tocador externo deixa de ser o caminho dos sons de interface.
2. **Teto da escala:** testar 1,10 e 1,15 com screenshots em 1900×1000, 2560×1080 e 1000×620, e definir pelo que mostrar mais conteúdo sem perder a leitura. **Escolhido: 1,10** (frente T, 16/12/2026; `MAX_SCALE` em `game/src/main.rs`). Em 1900×1000 o Elenco mostra 15 linhas com 1,10 contra 14 com 1,15, e o corpo de 14 px fica com ~15 px, ainda confortável; em 2560×1080 a diferença é a mesma (a altura limita); em 1000×620 os dois dão 0,917 (o piso). Capturas `teto110-*` e `teto115-*` em `Docs/capturas-t-2026-12-16/`.
3. **Avanço de dias:** o modal de avanço **só fecha quando o usuário confirma** e mostra o resumo de tudo o que aconteceu nos dias pulados (resultados, eventos do clube, mercado, lesões). O resumo do "+1 dia" fica num **cartão fixo no Início**, sem toast.

**Princípio de memória (16/12/2026):** o jogo precisa economizar RAM. Carregar só o que vai ser usado, na hora em que vai ser usado, e soltar o que saiu de uso. Vale para o pack, para as imagens, para as views e para os saves, no desktop e principalmente na web. Tetos: **web, 2 GB (subido de 512 MB em 17/12/2026, para caber o pack full do Brasfoot); PC, mínimo de 2 GB e máximo de 8 GB** (16/12/2026). Na web o teto é imposto pelo próprio wasm: `game/build.rs` liga com `--max-memory=2147483648` (32.768 páginas de 64 KiB; sem isso o wasm32 crescia até 4 GiB), e o seletor de arquivos aceita um `.uaipack` até o teto do pack (1 GB; saves seguem em 64 MiB). **Validado no Chrome em 17/12/2026** (build do `scripts/build-web.sh`, perfil novo): importar o `brasfoot-full-assets` (372 MB), criar um jogo no Brasil, avançar 13 dias e simular o 1º jogo. A memória do wasm vai de 40 MB a 976 MB (931 MiB) na importação e não sobe mais (escolher o pack, criar o jogo e avançar os dias reusam a mesma memória); o processo da aba chega a 2,28 GB só durante a importação (o arquivo também fica no JS e no IndexedDB) e fica em ~1,2 GB depois.

> As fases 0, 0b e 0c, os itens de desempenho da fase 2 e as sobras dos relatórios Rust foram para a **nona rodada** (seção 4.2). A fase 0d vai junto com o Épico 9.

**Ordem de execução** (fases do relatório de UI/UX; cada fase fecha com `./scripts/gates.sh` e screenshots antes e depois em 1900×1000, 1000×620 e 360×640):

| Fase | Conteúdo |
|---|---|
| **0. Saves confiáveis (Rust)** | autosave do avanço avisa quando falha (`game/src/career.rs:1418`); `.bak` só recebe um save que decodifica (`career.rs:696-698`); `fsync` antes do `rename` em `FileStorage::write` (`crates/engine/src/storage.rs:60-66`); IndexedDB trata `abort` na gravação e na leitura inicial (`game/src/web.rs:104`, `:166`); fatia por byte do assistente (`game/src/screens.rs:1798`); lints `deny` do workspace no `game/Cargo.toml` |
| **0b. Testes confiáveis (Rust)** | `[profile.test] opt-level = 1` e `[profile.dev.package."*"] opt-level = 2` na raiz (`national.rs:277`/`:441` e `multi_pais.rs:447` levam 300 s sem otimização); nome de técnico único e limpeza da pasta de saves nos testes do `game/` (colisão de slot em `career.rs:266-275`); `--locked` no `cargo build` de `game/src/career.rs:1586`; `#[ignore]` no limite de 3 s de `crates/engine/src/lib.rs:395` e em `game/tests/probe.rs` |
| **0c. Desempenho do motor** (sem mudar o formato do save; medido em 16/12/2026 com o pack bra: dia cheio 186–281 ms, temporada 45–54 s, **reprova os tetos do NFR-1 no desktop**; pack full: ~5,2 s por dia, não fecha uma temporada) | em ordem: (1) o carrossel de técnicos da IA varre todos os jogos para cada clube todo dia, 31% da temporada (`jogos_do_clube`, `core/src/career/confidence.rs:34`): indexar os jogos por clube; (2) `regras_do_clube` (`crates/core/src/mercado/ofertas.rs:114`) varre todas as competições e compara strings a cada chamada, 31% no pack full: calcular uma vez por dia; (3) clone diário do `World` (`crates/engine/src/session.rs:354`), 30,6%: as `notas` são só ~5% disso, então o `Arc<[PlayerMatchRating]>` rende ~8%, e o resto do clone precisa de outra saída; (4) tabela ao vivo clona só o registro da liga, não o `SimState` (`engine/src/views/competitions.rs:599`; 29 ms por minuto com o pack bra); (5) `save()` calcula o hash sobre os mesmos bytes que grava (`session.rs:532`, `save/src/format.rs:50,64`; 105–141 ms no nativo, 222–256 ms no wasm). **Pronto quando** `uaifoot bench --pack brasfoot-bra.uaipack --check-budgets` passar |
| **0d. Imagens sob demanda** (princípio de memória) (**feito pela frente W, 16/12/2026**: índice do pack, `Storage::read_at`, cache LRU de 200 clubes em `game/src/imagens.rs`; abrir o save com o full-assets: 766 MB → 68 MB, janela real 1,31 GB → 642 MB) | hoje `Career::pack_pngs` (`game/src/career.rs:735`), chamado por `load_pngs` (`game/src/main.rs:2171`), lê o pack inteiro, desempacota tudo e decodifica o escudo e as 3 camisas de todos os clubes ao abrir o save: com o `brasfoot-full-assets` (367 MB, 8.396 clubes) são dezenas de milhares de imagens na RAM e na GPU. Trocar por: um índice do pack (caminho → posição e tamanho no `.uaipack`) montado uma vez; ler e decodificar só o PNG do clube que aparece na tela, quando aparece; cache pequeno com limite (LRU) e liberação ao trocar de tela ou de save; o escudo pelas cores enquanto o PNG não chega. Medir antes e depois: pico de RAM e tempo de abrir o save com o pack bra e o full com imagens |
| **1. Defeitos visíveis** | barra lateral fixa e rolável com "Salvar e sair" à vista; "⋯" vazio; contagem e estado vazio da Caixa; `pack_id` vazando no assistente; narração vazando em 1000×620; toast acima do modal e sem cancelar diálogos; rolagem só na área sob o ponteiro |
| **2. Ritmo do avanço** | um dia por vez com tempo por tipo de dia (0,25 s comum, 0,6 s evento do clube, 1,0 s rodada, 2,5 s parada); ritmo nas Configurações (Lento, Normal, Rápido, Instantâneo); modal com confirmação para sair e resumo dos dias pulados (decisão 3); cartão fixo do "+1 dia" no Início; `uaifoot-engine/parallel` no desktop com a pool com 75% das threads disponíveis (decisão de 16/12/2026; ver a frente T na seção 4.2); `home_view` e o resumo do dia calculados uma vez por redesenho (`game/src/main.rs:2092`) |
| **3. Escala e densidade** | teto da escala (decisão 2), corpo de texto 14, largura máxima de 1440, arranjo largo acima de 1600 (Início em 3 colunas, Elenco com a ficha ao lado); linhas sem quebra no celular; ao vivo jogável em 360×640 |
| **4. Rolagem e profundidade** | barra de rolagem (`bevy_ui_widgets`) e degradê na borda; cabeçalho de tabela fixo; três níveis de elevação com `BoxShadow`; linhas alternadas e hover; item ativo do menu com barra; próximo jogo como cartão principal no Início; Caixa em cartões |
| **5. Retorno e cliques** | cursor de mão, estado pressionado, links com cara de link; Renovar com valor e confirmação; cartão "Decisões pendentes" no Início; foco preso nos modais |
| ~~**6. Ícones e sons (MCP)**~~ (feita, frente 14C, 17/12/2026) | ícone do jogo (janela, favicon wasm, PWA) e ícones de interface em `game/assets/icons` com `vectorcraft`/`figcraft`; 17 sons em `game/assets/sfx/` com `soundcraft`, tocados pelo `bevy_audio` (decisão 1) |
| **Referência de todas as fases** | o protótipo corrigido da seção 5.0 (`Docs/prototipo-telas/`): cada fase compara a tela do `game/` com o PNG correspondente nos três tamanhos |
| ~~**7. Revalidação**~~ (feita, frente 14D, 17/12/2026; `Docs/revisao-14d-2026-12-17.md`) | **rodar de novo** os quatro agentes de revisão (`game-ui-ux`, `rust-testing`, `rust-best-practices`, `rust-async-patterns`) e comparar com os relatórios de 16/12/2026; refazer a contagem de cliques e a varredura `r:LxA` nos três tamanhos e em 2560×1080 |

**Frente T (tema e base visual, 16/12/2026), o que entrou das fases 1, 3, 4 e 5:**

- **Fase 1:** "⋯" vazio já estava resolvido (`···`); narração do ao vivo não vaza mais em 1000×620 (E5: o cartão não encolhe e corta o excesso); toast com ação própria (`Action::CloseToast`, não fecha diálogo nem para o avanço; z acima de todo modal, F6); a roda do mouse rola só a área sob o ponteiro (`HoverMap`, S2), e só a área da tela guarda `game.scroll`.
- **Fase 3:** teto de escala 1,10 (decisão 2); arranjo por largura lógica em `main::arranjo` (celular < 720, compacto < 1240, normal, largo ≥ 1600, `screens::WIDE`/`wide()`); conteúdo com largura máxima de 1440 centrada à direita da barra lateral; tokens de densidade do E2 (corpo e forte 14, rótulo 13, título 22, sobrelinha 11, cartão 14 de padding e raio 10, botão 14×8 com texto 13/14, chip 8×5). **Ainda não:** Início em 3 colunas e Elenco com a ficha ao lado no arranjo largo, que são conteúdo das telas (frente M): o sinal `screens::wide()` já está pronto.
- **Item 22 (tela cortada):** barra lateral com a lista rolável e "Salvar"/"Sair ao título" fixos no pé (E4), coluna da direita com `min_width: 0` (uma tabela larga empurrava o topo para fora), `pack_id` do Sobre quebrando em qualquer letra. Teste `jornadas::telas_cabem_nos_tamanhos_padrao`: 16 telas com o layout real do Bevy, sem GPU, em 1440×900, 1366×768, 1000×620 e 360×640. **Linhas sem quebra no celular (E7):** `ui::line()` nunca quebra; `ui::row()` continua quebrando no celular, porque sem isso 7 telas vazavam a 360 px. As linhas de tabela e de jogador passam para `line()` junto com o redesenho delas (frente M).
- **Fase 4:** barra de rolagem e degradê já existiam (G1); três níveis de elevação (`ui::elevation(1..=3)`, sombra a 35% no escuro e 10% no claro); linhas alternadas e hover em toda tabela de `standing_row_l` (`ui::zebra`, `ui::RowHover`); item ativo do menu com a barra `ACCENT` já existia. **Ainda não:** cabeçalho de tabela fixo (o Bevy não tem `sticky`; precisa do título fora da área que rola, em cada tela).
- **Fase 5:** cursor de mão e pressionado já existiam (G1); links com sublinhado (`ui::link_label`, nos links de clube, técnico e jogador); foco preso nos modais, agora com teste headless (`casca_testes::foco_fica_preso_no_modal`).
- **Tema (decisão 5):** paleta clara do protótipo (`LIGHT` de `gerador/comps.py`, telas 86 a 89e) trocada em tempo de execução; "Sistema" lê o tema da janela ao nascer (`prefers-color-scheme` na web) e o `WindowThemeChanged`; nenhuma cor literal fora de `ui.rs` (teste); contraste WCAG ≥ 4,5:1 dos pares de texto nos dois temas (teste).
- **Som (item 6 de 16/12/2026):** gol do adversário com som próprio (`Sfx::GolAdversario`: duas notas graves que descem, a 60% do volume), sintetizado como os outros (o jogo não tem arquivos de som), respeitando o volume das Configurações.

Sobras dos relatórios Rust para depois das fases: erros das views que viram tela vazia (`.ok()` em `career.rs`), clone do `SimState` a cada redesenho da tabela ao vivo (`engine/src/views/competitions.rs:599`), funções e arquivos enormes (`act`, `apply`, `screens.rs`), dois formatadores de dinheiro, importação do Brasfoot sem cancelar. Dos testes: 114 `assert!(x.is_err())` que aceitam qualquer erro (trocar por `matches!` com o motivo); proptest para `uaifoot-rules` (sem nenhum teste), livro-caixa (`core/src/gestao/financas.rs:129-197`) e `leilao::proximo_lance` (sem `checked_*`); teclado e foco do `game/` sem teste; `gates.sh` não testa o `core` sem a feature `parallel`. Do desempenho (`Docs/revisao-rust-desempenho-2026-12-16.md`): tamanho do wasm: **não adotar `opt-level = "s"` no build todo** (publicado 40,7 → 29,8 MB, 11,1 → 8,6 MB com gzip, mas o motor fica 13 a 16% mais lento e o service worker já guarda o download); se o download no celular pesar, testar um `[profile.web]` misto (dependências em `"s"`, `uaifoot-*` e o jogo em 3: 9,5 MB com gzip, de 0 a 9% mais lento); `strip = false` já pode entrar (mesmo tamanho publicado e some o aviso do `wasm-bindgen`). No wasm o motor roda na mesma velocidade do nativo com 1 thread; 13 laços que percorrem todos os jogos todo dia para indexar por data (~10% da CPU); agenda recalculada todo dia (~1 ms); no wasm, packs e saves copiados inteiros a cada leitura (o pack bra vai de 40 MiB na tela inicial a 204 MiB depois de importado, com várias cópias; ~380 MiB estimados no fim da 2ª temporada; o pack full chegava a 1,2 GiB em 20 dias e não cabia nos 512 MB; com o teto de 2 GB e a leitura por streaming, cabe: 976 MB de wasm no pico, veja o princípio de memória acima); nomes guardados duas vezes. Os packs do Brasfoot em `data/generated` estavam no schema 11, que esta versão não lê. Foram regenerados em 16/12/2026 em `~/Downloads/Brasfoot/uaipacks/`, e os dois passam no `pack validate`: `brasfoot-bra.uaipack` com 34 MB, 830 clubes e 27.181 jogadores; `brasfoot-full.uaipack` com 171 MB, 8.396 clubes e 290.123 jogadores, gerado com `--no-assets`. O limite do pack subiu de 256 MB para 1 GB (`MAX_UNPACKED_BYTES`, 16/12/2026), e o `brasfoot-full-assets.uaipack`, com imagens, tem 367 MB e passa no `pack validate` (pico de 1,1 GB de RAM ao validar). No wasm ele cabia mal no antigo teto de 512 MB; com o teto de 2 GB (17/12/2026) e os PNGs lidos sob demanda, roda no navegador (976 MB de wasm no pico).

### 5.3 Lacunas do `game/` frente ao protótipo (auditoria 16/12/2026)

Relatório completo: `Docs/auditoria-ui-ux-2026-12-16.md`. Lá estão 65 ajustes, cada um com o status em quatro camadas (tela, motor, core, save) e a evidência `arquivo:linha`. Os códigos entre parênteses (A1, E14…) são as linhas do relatório.

As lacunas vêm em ordem de dependência: primeiro o que falta calcular ou gravar, depois o que falta expor, por fim o que falta desenhar. Cada item diz a prioridade (A/M/B) e de qual outro depende. Os itens marcados com **save** mudam o formato. Na junção, eles sobem o `FORMAT_VERSION` 57 → 58 uma vez e regeneram os saves dourados.

**1. Core e save (calcular ou persistir)**

- **K1 (A).** Fila de trocas ao vivo, aplicada na próxima bola parada, com desfazer enquanto estiver na fila (A2). Arquivo: `crates/core/src/match_sim/live.rs`. Gravar a fila só se a partida puder ser salva no meio.
- **K2 (M).** Sugestões de reorganização na expulsão (B2) e batedor escolhido no pênalti durante o jogo (B3). Arquivos: `core/match_sim/live.rs` e `core/tactics.rs`.
- ~~**K3 (M, save).** Pontos de atributo livres do técnico e o comando de distribuí-los (E14).~~ Feito na frente K: `patrimonio.carreira.pontos_livres`/`pontos_ganhos`, `ComandoCarreira::DistribuirPontos`, `PedidoCarreira` e `career::painel::{validar, comandos_do_pedido}`. Ligado na fila na junção: `UserCommand::Carreira(PedidoCarreira)`, validado contra os pedidos já na fila.
- ~~**K4 (M, save).** Histórico curto da confiança, com o valor de 7 dias atrás (E5).~~ Feito na frente K: `patrimonio.carreira.confianca` (8 dias, só o contrato de clube atual) e `confianca_ha_uma_semana`.
- ~~**K5 (M, save).** Metas da temporada por competição e meta da folha, com estado (E4).~~ Feito na frente K: `career/metas.rs` (`MetasTemporada` em `patrimonio.carreira.metas`, `situacao_metas`, `EstadoMeta`); a avaliação da virada usa a meta gravada da principal.
- ~~**K6 (B, save).** Clube e competições de cada título do técnico da IA (E18).~~ Feito na frente K: `DesempenhoTemporada::conquistas` (`TituloTecnico`).
- ~~**K7 (B, save e schema do pack).** Ano de fundação e títulos anteriores ao save (E17, E19).~~ Feito na frente K: `fundacao` e `titulos` opcionais no clube do pack, em `SeasonArchive::anteriores` no mundo (fora do `Club`, para não mexer nos literais do `match_sim`). O `.ban` do Brasfoot não traz esses dados.

**2. Engine e view (expor)**

- **V1 (A).** Comandos de fila e de desfazer a troca no `LiveCommandDto` (`crates/engine/src/dto.rs:339`). Depende de K1.
- **V2 (A).** Avisos do ao vivo classificados: cansaço, pendurado, lesão leve, gol em outro campo (A3). Arquivo: `engine/views/match_live.rs`.
- ~~**V3 (A).** `HomeView` com as competições em disputa (posição ou fase e próximo jogo), a "melhor" proposta da Caixa e os avisos do time (E2, E3).~~ Feito na frente K: `competitions`, `best_offer`, `best_sponsorship` e `team_alerts`.
- **V4 (M), feito (frente V2).** Força por setor, chance V/E/D pelo motor (50 simulações da partida aberta) e banco dos dois lados em `views::partida_extras::pre_jogo_extras_view`, lida ao lado do `PreMatchDto` (que não mudou, para não mexer em `match_live.rs`).
- **V5 (M), feito (frente V2).** `views::partida_extras::efeitos_da_partida_view`: delta de torcida e diretoria (a sessão guarda a confiança de antes do fechamento; num dia 1 inclui a revisão mensal), bilheteria quando em casa e lesões da partida.
- ~~**V6 (M).** Estimativa de chance de aceite da proposta de contratação (E15).~~ Feito na frente K: `views::mercado::chance_de_aceite`.
- **V7 (M).** Prévia "O que muda" de uma mudança tática ao vivo (B8). Arquivo: `engine/views/tactics.rs`.
- ~~**V8 (M).** Metas e confiança com tendência no `HomeView` (E4, E5).~~ Feito na frente K: `goals`, `wage_goal` e `ConfidenceSummary::{board_week_ago, fans_week_ago}`.
- ~~**V9 (M).** Pontos livres e comando de distribuir na view da carreira (E14).~~ Feito na frente K: `CarreiraView::{pontos_livres, pontos_ganhos, teto_atributo}` e `views::career::pedido_distribuir_pontos` .
- ~~**V10 (B).** Salas de troféus do clube e do técnico (E17, E18) e ficha do clube com o rival, o histórico por ano e o saldo (E19).~~ Feito na frente K: `club_trophy_room_view`, `coach_trophy_room_view`, `club_seasons_view` e `ClubSheetView::{rival, founded, balance, history}`.
- ~~**V11 (B).** Média salarial da divisão nas propostas de emprego (E25), "melhor que o titular" para a borda da força (D6) e telas e ações na busca Ctrl+K (C14).~~ Feito: E25 e C14 na frente K (`ClubOfferDto::division_avg_salary`, `views::search_screens_actions`); D6 na frente V2 (`views::comparar::melhores_que_o_titular`).
- **V12, feito (frente V2): dados das telas novas 70 a 85.**
  - 70 a 73: `views::confirmacoes::{renovacao_view, demissao_pedida_view, emprestimo_view, recusa_patrocinio_view}`.
  - 77 a 79: `PackDoAssistente::limites_da_ficha` e `novo_jogo::clubes_para_escolha` (divisão, força, caixa, estádio, folha, teto, dificuldade e 1º jogo).
  - 80: `views::comparar::comparar_view` (até 3, atributos da posição, o único melhor).
  - 81 e 82: `GroupTablesView::{rodadas_jogadas, rodadas_total}` e `BracketView::rodadas_total`.
  - 84 e 85: `EngineError::motivo_save`, `conferir_pack_do_save` e `motivo_falha_gravacao`. "Último save bom" sai de `World::dias_desde_autosave`; a 85b usa as chamadas que já existem (ler, `load`, pack).
- **V13, quase todo feito (frente S, 16/12/2026).** O que as telas novas pediam e o core não tinha:
  - Renovação recusada só volta a negociar em 30 dias (tela 70): **pendente**, regra nova em `core/mercado` (frente P3), com campo de save.
  - ~~Reputação que cai ao pedir demissão (tela 71).~~ `OfertasRules::reputacao_demissao_bps` = 200 (duas vezes o `passo_reputacao_max` de 100 por mês: o "1,7 → 1,5" do desenho), aplicada em `apply::rescindir`; o ranking volta a puxá-la no ritmo de sempre. `DemissaoPedidaView::reputacao_depois`.
  - ~~Várias propostas por cota (tela 73).~~ **Decisão do usuário (16/12/2026): o jogo segue o desenho.** Cada cota vaga recebe no dia 1 de 2 a 4 ofertas de marcas diferentes (`RegrasPatrocinio::ofertas`, teto do "a maior das 4 ofertas"); a líder tem o valor da cota e as outras saem até `variacao_bps` = 5 000 abaixo (o "melhor: R$ 20 mil/mês" que fica contra os R$ 40 mil da líder). Mesma duração, meta, bônus (6 meses) e multa (3 meses); prazo de 15 dias. A resposta do usuário vale para a melhor aberta da cota; recusar tira só ela, e a marca não volta à cota na temporada (`Patrocinios::recusadas`, campo novo do save). No prazo, sem resposta, a diretoria assina a melhor. A IA assina a líder, o mesmo contrato de antes, então a receita de patrocínio da IA não muda. Views: `recusa_patrocinio_view` (`ficam`, `proxima_proposta` só sem nenhuma que fique), `HomeView::best_sponsorship` (a melhor entre as melhores de cada cota) e `InboxView::patrocinios` (as ofertas abertas para a Caixa, com `melhor_da_cota`). ~~**Falta:** responder a uma oferta que não é a melhor da cota pede a marca no `PedidoClube::ResponderPatrocinio`.~~ Feito na frente J2 (abaixo).
  - ~~Faixa de valores de cada atributo da ficha (tela 77).~~ `ATRIBUTO_MIN`/`MAX` públicos; `LimitesDaFicha::{atributo_min, atributo_max}`.
  - ~~Meta da diretoria por clube no Novo jogo (tela 78).~~ `ClubeParaEscolha::metas` (nome da competição e `AlvoMeta`), por `career::metas::metas_do_clube`, que cobre também as competições ainda fechadas pela lista de participantes do pack. A dificuldade ainda não pesa a meta.
  - ~~Datas das fases ainda fechadas da chave (tela 82).~~ `competitions::datas_das_rodadas` e `BracketView::datas` (ida e volta de cada rodada até a final).

**3. `game/` (desenhar)**

Impacto A:

- **G1 (A).** Componentes de base, que valem para todas as telas.
  - Rolagem visível: barra de 6 px, degradê e "mostrando N de M" (D2).
  - Cinco estados: pressionado, desabilitado com motivo, anel de foco `ACC` de 2 px e cursor (D3).
  - Contraste: texto sem alfa e token `#fca5a5` (D1).
  - Toast com ícone e Desfazer (D4).
  - Aba sublinhada separada do segmentado (D5).
  - Arquivos: `game/src/ui.rs` e `main.rs` (`focus_nav`).
- **G2 (A).** Ao vivo.
  - Modal de gol de 3 s (A1).
  - Faixa de avisos sob o placar, que some em 6 s, com a fila no Tab, que hoje abre "Todas as partidas" (A3). Depende de V2.
  - Lesão e expulsão com o selo "Jogo pausado" e "Decidir depois", usando `SairSemReposicao` (B1, B2). Pênalti a favor como pausa curta (B3). Dependem de K2.
  - Goleiro `#d1d5db` com contorno duplo (B5).
  - Arquivos: `screens.rs` (`live`, `pitch`, `follow_ball`) e `main.rs` (`LiveState`).
- **G3 (A).** Substituição.
  - Gaveta "Editar time" sob o placar, com fila e Desfazer, sem Confirmar, Esc mantendo a fila (A2, B8).
  - Depende de V1, e de V7 para a prévia.
  - Arquivos: `screens/lineup.rs` (`live_board`) e `main.rs:1753`.
- **G4 (A).** Casca.
  - Tirar a faixa "AO VIVO" (A4).
  - "Sair ao título · Ctrl+Q" (C2).
  - Barra lateral de 210 px com os ícones do protótipo e a barra `ACC` no item ativo (C1, C5).
  - Trilho de 60 px com "Mais" (C3). Barra inferior do celular com Tática e Mais, e o botão principal fixo (C4).
  - "+1 dia" desabilitado com dica (C7). Saldo na barra de cima (C6, C10).
  - Arquivo: `screens.rs` (`shell`, `sidebar`, `topbar`, `bottom_bar`).
- ~~**G5 (A).** Início: faixa "Ontem" (já sai de `day_digest_view`), "Competições em disputa" e "Decisões pendentes" com "Aceitar a melhor" (E1 a E3). Arquivo: `screens.rs` (`hub`). Depende de V3, menos a faixa "Ontem".~~ Feito na frente M (`screens/inicio.rs`).
- **G6 (A).** Avanço: um dia por vez com ritmo, "falta N dias" e "Ir para o jogo", fechando só ao confirmar (E8). Entra também a preferência "Ritmo do avanço". Arquivos: `main.rs` (`advance_frame`, `ADV_LINGER`) e `screens.rs` (`advancing_overlay`).

Impacto M:

- **G7 (M).** Pré-jogo: escolher a camisa, que o motor já tem (E9). Força por setor, chance e "Banco (7)" (E10, depende de V4). Ao vivo e Tática pintados com o `kit` escolhido. Arquivo: `screens.rs` (`pre_match`, `pitch`).
- **G8 (M).** Atalhos.
  - Comparar passa para `X` (C12). Preleção com `1 2 3` (B10).
  - Com um modal aberto, só os atalhos dele valem (C12).
  - Atualizar a lista do `?` (C13). Formações: 3 à vista e "Outras ⋯ F" (B7).
- **G9 (M).** Configurações: ritmo do avanço, "Pausar a partida em", velocidade padrão, som da interface separado, tema Sistema e as threads em "Sobre" (E22, B4). Os campos novos ficam em `Prefs` (`prefs.txt`), fora do save.
- **G10 (M).** Pós-jogo com "Efeitos" e escudos nas estatísticas (E11, depende de V5). Fim de temporada com destaques e "Antes da próxima temporada" (E12). Demissão como modal com os números (E13).
- **G11 (M).** Proposta de contratação no modal da tela 41 (E15). Depende de V6.
- **G12 (M).** Carreira: "+" por atributo, Aplicar e Desfazer (E14). Depende de V9.
- ~~**G13 (M).** Caixa em mestre-detalhe com termos e comparação (E7). Contagem de pendentes de uma fonte só (C11).~~ Feito na frente M (`screens/caixa.rs`, `Career::pending_count`), com as confirmações 73 e 73b.
- **G14 (M).** Fichas com rastro e sem o segundo Voltar (C9).

Impacto B:

- **G15 (B).** Salas de troféus do clube e do técnico (telas 45 e 46). Depende de V10.
- **G16 (B).** Acabamento.
  - Estado vazio padrão (E27) e sombra nos modais (D8).
  - Chips liga/desliga com ✓ (D9). Vírgula decimal por um formatador único (D7).
  - Calendário com sigla e Data FIFA (E21). Separador nos Técnicos (E20).
  - Saves com a pasta e "Abrir pasta" (E23). Contador de alterações no Editor (E24).
  - Propostas de emprego com selo e salário em relação à média (E25, depende de V11).
  - Menu "⋯" da Tática (E26).

**Feito na frente U2 (16/12, só `game/`, sem dado novo):**

- **G1, feito.** Em `ui.rs`:
  - rolagem visível: barra, polegar e degradê em todo `Scrollable`; `showing` ("mostrando N de M");
  - cinco estados: `button_states` (pressionado), `hand_cursor`, `focus_nav` com anel `ACCENT` de 2 px;
  - `button_off(.., why, detail)`, desabilitado com motivo e com a dica no hover e no foco (`tip_node`);
  - texto sempre opaco e `DANGER_TEXT`; toast com ícone, 5 s, preso no hover e com "Desfazer" ou "Tentar de novo";
  - `tabs` sublinhadas, `segmented` e `toggle_chip` com o ✓ (D9). Ícones PNG em `assets/icons/`.
- **G2, parcial.** Feitos o modal de gol de 3 s (telas 33/33b) e o goleiro `#d1d5db` com contorno duplo no campo ao vivo. Ficam de fora:
  - os chips "Nº gol na temporada" e "nota", que não têm o dado;
  - o goleiro da Tática, que está em `lineup.rs` (frente P2);
  - A3, B1, B2 e B3, que dependem de V2 e de K2.
- **G4, feito.** Barra lateral de 210 px e trilho de 60 px com "Mais". Barra do celular com Tática e Mais, e o botão principal fixo. Topo com o próximo jogo e o Saldo. "+1 dia" desabilitado com o motivo. "Sair ao título Ctrl+Q". Sem a faixa "AO VIVO".
- **G6, feito.**
  - Um dia por vez no ritmo das Configurações (Lento, Normal, Rápido, Instantâneo).
  - Modal da tela 24: a data por extenso, "faltam N dias" com a barra, até 3 linhas por dia, o resumo, "Parar Esc" e "Ir para o jogo Enter".
  - Só fecha ao confirmar. O avanço que o jogo liga sozinho (novo jogo, posse) fecha ao parar.
- **G8, feito.**
  - Componente `screens::Modal`: com uma camada aberta, só os atalhos dela valem e o Tab fica preso nela.
  - Comparar em `X` e preleção com `1 2 3`.
  - "?" pela tela 43.
  - Ao vivo com 3 formações à vista e "Outras ··· F".
- **G9, feito.**
  - Aparência: tema Sistema e tamanho da fonte.
  - Ritmo do avanço.
  - "Pausar a partida em", só Gol e Expulsão.
  - Velocidade padrão e volume da interface.
  - "Sobre" com as threads.
- **G14, feito.** Rastro "Clubes › Nome" (e Técnicos, Competições) com Esc. Sem o botão de voltar à lista.
- **G16, quase todo.**
  - Feitos: `empty_state` (E27), sombra nos modais (D8), `ui::decimal` (D7, ponto em inglês), chip do calendário com C/F e sigla (E21), "··· N técnicos" e o seu entorno (E20), pasta e "Abrir pasta" (E23), "N alterações não salvas" e "‹ Título" (E24), menu "···" da Tática (E26).
  - Fica de fora o E25, que depende de V11.
  - ~~C10, "Saldo em caixa" → "Saldo"~~: feito na frente T com a chave `Saldo§dinheiro`.
- **Sobras sem desenho ou sem dado:**
  - ~~"Mais" aberto~~ e ~~a sub-linha "até o jogo · 11/01"~~: feitos na frente T (abaixo);
  - C8 (técnico "sem clube");
  - hora no chip do calendário (o DTO não tem);
  - Pênalti e Lesão em "Pausar a partida em";
  - sons da interface (a preferência já é gravada);
  - caos com 5 níveis (o protótipo tem 3);
  - chip desligado com borda cheia (o Bevy não desenha borda tracejada).

**Feito na frente T (16/12, casca e base visual, só `game/`):**

- **G4, sobras feitas.** "Mais" aberto: no compacto, popover ao lado do trilho com as telas que o trilho não mostra, a tecla de cada uma e Esc (tela 57); no celular, folha que sobe de baixo, acima da barra, com as telas em grade de 3 (tela 67). O conteúdo fica atrás, onde estava. Sub-linha "até o jogo · 11/01" no Avançar do celular (tela 60).
- **Decisão 7, feita na base.** No celular, todo diálogo centrado (camada `Modal`) vira folha que sobe de baixo, com a alça, cantos de baixo retos e as ações do pé em largura total, a principal em cima (`ui::phone_sheets`); no compacto e no desktop segue modal no centro.
- **C10, feito.** "Saldo em caixa" → "Saldo", com a chave nova `Saldo§dinheiro` (a chave "Saldo" segue sendo saldo de gols).
- **Desvios do protótipo (para aprovar):** a folha "Mais" do celular mostra as 14 telas fora da barra (o desenho tem 9 e deixava Calendário, Partidas, Finanças, Contratações e Competições sem caminho); o texto "arraste para baixo fecha" virou "toque fora para fechar" (o arrastar não existe); a fonte segue Noto Sans (decisão em aberto).

**Feito na frente L (16/12, ao vivo: core, engine e tela):**

- **K1, feito.** `ComandoAoVivo::EnfileirarTroca` e `DesfazerTroca` em `core/match_sim/live.rs`. Cada troca da fila é ensaiada por `validar_troca` e `substituir` (janelas, limite, nunca sem goleiro) e entra no começo do passo seguinte a uma bola parada (lance que para o jogo, intervalo ou parada livre; `bola_parada`). A fila não vai para o save: o jogo não salva com partida aberta (`MatchInProgress`), então o formato não mudou.
- **K2, feito.** `reorganizar_na_expulsao` (Manter, Recompor com a troca do motor, Atacar; uma sugerida). Pênalti a favor pausa o passo (`MatchPause::Penalti`, mesmo ensaio da lesão) e aceita só `Batedor` até a cobrança. `validar_troca` passa a aceitar o goleiro reserva no gol vazio depois da expulsão do titular.
- **V1, feito.** `LiveCommandDto::EnfileirarTroca`, `DesfazerTroca` e `Estilos`; `LiveTeamDto` com `queue`, `dead_ball`, `penalty`, `sent_off` e `styles`; `MatchStepOutcomeDto::Penalty`.
- **V2, feito.** `MatchLiveDto.alerts`: físico, pendurado (com "fora do próximo"), lesão leve e gol em outro campo, com chave estável.
- **V7, feito.** `views::tactics::live_tactic_preview`: ataque, meio e defesa antes e depois, ensaiados num clone do dia.
- **G2, resto feito.** Faixa de avisos sob o placar (39, 39b, 75b): um por vez, 6 s, "+N na fila", fila no Tab; a sugestão do auxiliar com "Trocar" (fila) e "Ver opções"; decisão do VAR e gol sem pausa também entram. Substitui o `banner` provisório. "Todas as partidas" saiu do Tab e fica só no clique (a lista do `?` não dá tecla para ela). Lesão (34) com "Entrar", "Decidir depois (fica com 10)" via `SairSemReposicao` e "Ver todo o banco"; pênalti (35) como pausa curta de 5 s com 1 2 3, Esperar e Cobrar; expulsão (36) com as três opções, "Abrir tática" e Aplicar.
- **G3, feito.** Gaveta "Editar time" sob o placar (37, 38, 49): fila com Desfazer e ×, sem Confirmar, Esc mantém a fila; encaixe de cada reserva e a linha travada apagada com o motivo; card do auxiliar; aba Tática com rascunho, "O que muda" e "Voltar ao que estava". "Ajustar tática" do gol abre a gaveta na Tática. O `live_board` antigo saiu.
- **Bugs do teste de 16/12, corrigidos:** nomes no minicampo da gaveta; recusa de troca com o motivo real (trocas ou paradas esgotadas) e a fila liberada depois da lesão respondida e com o pênalti a cobrar; quem saiu (expulso, lesionado, substituído) fica na lista e toda expulsão vai para a faixa; com 10, a formação muda pela gaveta (aba Tática) ou pelo "Abrir tática" da expulsão. O pack não tem formações de 10: o motor usa as de 11 com a vaga do expulso vazia. Titulares trocam de vaga ao vivo (`TrocarPosicoes`, sem gastar troca) e o clique no campo estreito acerta a camisa certa.
- **Fica para depois:**
  - aba "Funções" (76): o motor ao vivo não tem comando de capitão nem de cobradores; a aba aparece desabilitada com o motivo;
  - ~~disputa de pênaltis (74): o motor tem os batedores, mas a disputa corre dentro do passo, sem pausa por cobrança;~~ (contrato feito na frente AV: pausa na entrada, uma cobrança por passo e a ordem do usuário; falta a tela, na UA)
  - revisão do VAR (75): o motor só dá a decisão (`decisaoRevisada`), sem pausa antes dela; a decisão vai para a faixa;
  - "Desgaste" na prévia tática (38): o motor não liga a tática ao cansaço;
  - aproveitamento do batedor e do goleiro no pênalti ("4 de 5", "defendeu 3 de 11"): sem o dado;
  - o texto do lance que gerou o pênalti e a lesão ("Nexi derruba Canto"): sem o dado no DTO.

**Feito na frente J2 (16/12, decisões 8 e 9 da seção 5.0):**

- **Propostas de emprego: vagas reais primeiro.** `career::clubes_com_vaga_real`: clube sem técnico (as `vagas_abertas` de clube, enquanto a IA ainda espera para preencher, o maior entre `candidatura.espera_dias` e `ia.espera_proposta_dias`) ou com o técnico ameaçado (diretoria abaixo do `limiar_alerta`, 50, ou já em alerta ou ultimato). Na `nova_leva` elas vêm antes; os convites de clubes com técnico empregado só completam até o mínimo. Os dois grupos mantêm o histórico e o ruído da frente J. `ClubOfferDto::real_vacancy` expõe o dado, lido na hora (sem campo no save). A tela 02 não tem selo para isso: só o dado ficou exposto.
  - Medido (levas a cada 30 dias, 180 dias, seeds 1 e 42): no dia 0 não há vaga real e a leva é só de convites (3 ou 4). Depois disso, toda leva teve só vagas reais: no pack de exemplo, 25 a 38 vagas reais no mundo, e 47 reais contra 6 convites no total; no `brasfoot-bra`, 66 a 100 vagas reais, e 45 reais contra 7 convites.
- **Patrocínio: qualquer oferta da cota.** `PedidoClube::ResponderPatrocinio { clube, cota, marca, resposta }` (`marca` = `Termos::marca`). Aceitar fecha a cota; recusar fecha só a oferta escolhida. A fila aceita recusas de marcas diferentes da mesma cota; aceitar, negociar ou rescindir não convivem com outro pedido da cota. A diretoria no prazo segue assinando a melhor que sobrou. Views: `recusa_patrocinio_view(world, cota, marca)`, `InboxView::patrocinios` com `na_fila` por oferta e `BestSponsorshipDto::brand_id`.
  - `game/`: um cartão por cota (prancha 04b) na Caixa e no Meu clube. Cada oferta tem o selo "melhor da cota", meses e bônus, o valor mensal e o total, e Recusar, Contrapropor (+10% no fixo) e Aceitar. Responder mantém a tela, com "Na fila". Os botões "Pedir N meses" saíram, porque o protótipo só tem Contrapropor.
  - Fica de fora: a lista de duas colunas da 04b (linha por cota à esquerda e detalhe à direita), que é o leiaute da Caixa inteira (G1/G5), e a confirmação 73 antes de recusar.
  - Save: o pedido na fila e em `gestao.pedidos` ganhou o campo `marca`.

**Feito na frente M (16/12, telas do protótipo):**

- **G5, Início (05/105/205).** `screens/inicio.rs`: "Ontem" com o resumo do dia, Diretoria e Torcida com a tendência da semana, metas da temporada, próximo jogo com "Escalação válida", competições em disputa, "Decisões pendentes" com "Aceitar a melhor" e a mini-tabela. Desvios: o "Ontem" conta por etiqueta ("4 patrocínio"), não pela frase do desenho; "Aceitar a melhor" é contornado em âmbar, não cheio.
- **G13, Caixa (04/04b, 104/204).** `screens/caixa.rs`: lista à esquerda (cota primeiro, depois os itens) e detalhe à direita; no celular, a lista e o detalhe com "‹ Caixa". Abas Pendentes, Urgentes e Todas; a contagem vem de `Career::pending_count`. Recusar e rescindir patrocínio abrem as confirmações 73 e 73b (`screens/confirmar.rs`). `ui::Kind::Danger` novo para o botão de perigo.
- **Item 1 e 11, Tática (08, 53, 63, gaveta 38).** `screens/tatica.rs`: formação em segmentado com 4 à vista (3 no compacto) e as outras no "···", "Escalar melhores", postura e estilos, funções-chave numa linha com os pênaltis numerados, tabelas de titulares e de reservas (POS, nome, força, cond.); no compacto as abas Titulares, Reservas e Funções; no celular a folha "Trocar X (MC)" com "Entrar". A gaveta ao vivo usa os mesmos `formation_bar`, `posture_bar` e `styles_bar`. Desvio: os estilos não aparecem na 08 e ficam num cartão próprio.
- **Item 20, Elenco (06, 52, 62).** `screens/elenco.rs`: uma linha por jogador, sem quebra. Os quatro números do topo (força média, folha com o teto da diretoria, condição, contratos que acabam), "Comparar (N) X" e a tabela; compacto com menos colunas, celular com um cartão por jogador. Desvio: a ficha abre na gaveta de sempre, não no painel lateral da 52.
- **Novo jogo, países e clube (01, 78).** `screens/novo_jogo.rs`: os países agrupados por continente (a confederação da seleção, `PaisDoPack::confederacao`, dado novo do motor), com caixa de marcar no continente e no país, "Selecionar todos", "Limpar", "Só o meu país" (o maior país do pack), busca, "N países · M clubes selecionados" e o peso estimado (memória e tempo de um dia cheio, reta medida com `uaifoot bench`). Sem país marcado, o "Próximo" fica desligado. A tabela do modo livre lê `novo_jogo::clubes_para_escolha` (com `ClubeParaEscolha::pais`, dado novo), calculada uma vez por carreira: filtro por país e divisão, busca por nome ou UF, ordenação pelas colunas, 50 linhas por página e o detalhe com estádio, folha, teto, 1º jogo, metas da diretoria e "Assumir". Desvios: as divisões não têm caixa própria (o `Recorte` só recorta por país); o filtro de UF é a busca, como no desenho; a escolha do clube segue depois do assistente (o mundo precisa existir para a força e as metas).

- **Itens 9, 17 e 10 do teste do usuário.** Seleção com "Como chega o convite" (vaga aberta, reputação exigida, técnico de clube acumula sem exclusividade, choque de agenda); pós-jogo com os gols do mandante à esquerda e os do visitante à direita; escudo de cada time no canto do seu lado do campo ao vivo e na Tática (PNG do pack por `imagens.rs`, senão o gerado). Os itens 13 (exclusividade) e 18 (rescisão) vieram nas frentes C3 e C2; o texto da frente M saiu na junção para não repetir.

**Desenhos que faltam no protótipo** (criar pelo MCP antes de implementar):

Feitos em 16/12/2026 (frente D3). Numeração nova: 1NN = compacto (1000×620) e 2NN = celular (360×640) da tela NN de 1440.

- ~~telas 47 e 49 (encaixe) no 4-3-3 clássico~~: `FIT_XI` com VOL e dois MC; Brubassu (LD de origem) no 2º MC, ruim −30;
- ~~compacto e celular das telas fora das 7 telas-chave~~: 100–185b e 200–285b. Sem desenho próprio, de propósito: 107 (no compacto a ficha é a gaveta da 52), 132 e 232 (editor de packs), 243 e 283 (atalhos e troca de atalhos no celular, que não tem teclado) e 239 (no celular a faixa de aviso já está na 64);
- ~~Novo jogo, passos 2 a 4~~ (77 a 79 com `limites_da_ficha`: idade de 18 a 80, atributos de 1 a 20 com soma 30, −/+ por atributo; 1º jogo do clube na 78 e na 79);
- ~~Comparar jogadores~~ (80, 180, 280); ~~fases e chaves~~ (81, 82, 117, 181, 182 e celular);
- ~~tema claro~~ (86 a 89e, agora com Caixa, Elenco, pré-jogo, ao vivo e avanço);
- ~~as demais confirmações~~: 70b vender agora (80% do valor), 70c aposentar, 71b aceitar emprego com contrato, 71c curso de licença, 71d sair sem salvar, 72b iniciar obra, 73b rescindir patrocínio. Lance de leilão e multar jogador ficaram sem confirmação própria;
- ~~disputa de pênaltis e VAR ao vivo~~, ~~aba "Funções"~~, ~~menu "Mais" aberto~~, ~~troca de atalhos~~, ~~erro de autosave~~ (já existiam; ganharam compacto e celular);
- ~~nome, condição e força nas camisas da Tática~~ (08, gaveta 37 e 49, 47, 53 e 63): segunda linha "92% · 74", cor pela condição (≥ 86 verde, 66 a 85 âmbar, ≤ 65 ou lesão vermelho), força já com a perda do encaixe;
- ~~várias ofertas de patrocínio por cota na Caixa~~ (04b, 104b, 204b): uma linha por cota e as ofertas no detalhe. A marca no `PedidoClube::ResponderPatrocinio` entrou na frente J2;
- ~~selo e salário contra a média nas propostas de emprego (E25)~~: já estava na 02; repetido na 102 e na 202.


No jogo (frente F2, item 8): a camisa mostra sempre nome, condição e força. No campo compacto (celular, Tática a 1000 px, gaveta ao vivo) a etiqueta tem 46 px e a linha vira "100 62", sem o % e o ponto, porque a fonte mínima é 12 px; a legenda da Tática explica. A gaveta ao vivo usa o campo de 325 px (312 no celular), não o de 270×400 do protótipo: com a fonte mínima de 12 px e os corredores do jogo (LE a 14%, ZAG a 29% em toda formação), 15% de 270 px são 41 px, menos que os 46 px da etiqueta. O 270×400 pede corredores próprios da gaveta (ZAG a 38%, como o `live_tokens` do protótipo) válidos nas 8 formações, ou fonte abaixo do piso. Decidir. Desenhar a linha compacta nas 53, 63 e na gaveta da 237.

A lista completa está no relatório.

## 6. Limpeza final

Feita em 16/12/2026 (frente A), adiantada por decisão do usuário: o CI ainda rodava o `pnpm --dir app/ui`, com o typecheck quebrado.

- ~~Levar o teste de determinismo no navegador para fora de `crates/web`~~: ele mora em `game/tests/determinismo_wasm.rs` (sessão de referência do motor num Web Worker, Chrome e Firefox no job `wasm` do `ci.yml`, hash comparado no job `determinism`). As jornadas e2e são as do `game/` (frente M).
- ~~Remover `app/` (React/Tauri) inteiro~~, ~~`crates/web` (`uaifoot-web`)~~, ~~o `bindings` da CLI e o `specta`~~ e ~~os jobs `ui` e `desktop` do CI~~ (pnpm, Playwright, tauri-driver). O `wasm-budgets` do `perf.yml` compila `-p uaifoot-engine` para `wasm32`; o `scripts/gates.sh` roda o workspace inteiro; `run-app.sh` e `build-app.sh` saíram, e os scripts de ambiente não instalam mais Node, pnpm nem Tauri.
- Os dois testes do engine que conferiam o catálogo de textos do `app/ui` (`chaves_emitidas_existem_no_i18n` e `match_live_every_match_event_kind_has_a_narration`) saíram com ele.
- A fonte Inter do gerador do protótipo foi para `Docs/prototipo-telas/gerador/fonts/Inter` (padrão do `png.sh`).
- ~~Retirar do AD-28 e do AD-27 as regras suspensas e atualizar a tabela "Capability → Architecture Map" do SPINE~~ (emendas datadas de 16/12/2026; AD-1, AD-5, AD-10, AD-11 e AD-15 também).
- ~~Atualizar o `sprint-status.yaml` com o que já foi entregue~~ (feito na auditoria de 15/12/2026; manter a cada junção).

## 7. Importar a base do Brasfoot e montar o patch (depois de tudo pronto)

Uso pessoal e local: nada daqui entra no repositório nem no GitHub Pages.

1. ~~**Importar a base**~~ (feito em 17/12/2026): os packs `brasfoot-bra`, `brasfoot-full`, `brasfoot-full-assets` e `reais-bra-rv` estão em `~/Downloads/Brasfoot/uaipacks/`.
2. ~~**Validar jogando**~~ (feito em 17/12/2026): 2 temporadas no `uaifoot sim` sem erro.
3. ~~**Montar o patch**~~ (frente S7, 17/12/2026): `data-builder patch` sobre o `brasfoot-bra`, um a um e em cadeia (a cadeia dá os mesmos bytes), com o hash da base conferido e o `report.json` completo. Ajustes: `completar_cotas` no `patch.ron` (uma saída de goleiro recusava o patch inteiro), a transferência de juniores e a lista de quem sai com `elencos_completos`. Detalhes em `Docs/importador-brasfoot-testes.md`.
4. **Atualizador da comunidade:** `Brasfoot-Mega-Patch-2026.6.40-linux-x64` analisado sem executar (frente S7). É um atualizador em Go que baixa o pacote da release do GitHub `yzPeedro/brassfoot-patch` e pode trocar código do jogo (`java.jar`). A análise e a recomendação (rodar numa cópia, com `--bundle` e sem rede) estão em `Docs/importador-brasfoot-testes.md`. **A decisão de rodar é do usuário.**
5. ~~Registrar em `Docs/importador-brasfoot-testes.md`~~ (frente S7): o resultado e os ajustes do importador.
6. **Fórmulas do Brasfoot no formato real (frente BF, 16/12/2026).** A tabela fica em `Docs/brasfoot-formulas.md`. Feito:
   - as fórmulas 0 a 10 do `.ces`, lidas do jogo, com o Paulista real;
   - turnos, grupos e classificados das ligas nacionais pelas regras do Brasfoot;
   - a Série C com quadrangulares e a Série D real (prévia, 16 grupos de 4 e mata-mata de 32);
   - acesso e rebaixamento entre as divisões dos estaduais;
   - os nomes reais dos estaduais ("Campeonato Mineiro");
   - as taças de `trofeus/` no pack (`assets/trofeus/<competicao>.png`), e o troféu padrão por tipo quando não há taça.

   - (frente FC, 17/12/2026) o pareamento contra todos os outros grupos (`Pairing::OtherGroups`) no core, com o Paulista (12 jogos) e o Mineiro real (3 grupos); as ligas nacionais com `jogosDentroGrupo = false` também o usam;
   - (frente FC) o acesso pelo playoff (`vagasSobemPeloMataMata`, 13 ligas), com as fases eliminatórias que já existiam.
   - ~~a Copa do Brasil e as copas nacionais no pack importado~~ (feito: copa e supercopa por país, regionais, continentais e seleções);
   - ~~os grupos do Paulista e do Mineiro como no Brasfoot~~ (frente S7): por potes, sem sorteio (`GroupConstraint::potes`), e o Paulista com os grupos padrão do Brasfoot quando os 16 clubes estão em SP;
   - ~~no playoff de acesso com grupos, a ordem dos clubes~~ (frente S7): a tabela geral (`GroupsDef::classificacao_geral`), em `esp-div-3`, `esp-div-4` e `ing-div-4`;
   - ~~o desenho da taça na ficha da competição e no fim de temporada~~ (frente S7): desenhos 17c e 29c (`Docs/prototipo-telas/s7-taca-17.figcraft` e `s7-taca-29.figcraft`) e a tela, com a taça em 64 px na ficha e em 96 px na manchete do título.

   Falta (fora do escopo da S7):
   - ~~com acesso e rebaixamento, os grupos padrão do Paulista só valem no primeiro ano; depois, saem por potes pela campanha (o Brasfoot remonta as divisões pela força todo ano);~~ (frente PQ: com os mesmos clubes da lista do pack, a ordem dela; com outros, pela força do elenco)
   - ~~as ligas nacionais com grupos seguem sorteadas (o Brasfoot também usa potes nelas, pela ordem do `.cfg`).~~ (frente PQ: potes no importador; vale para os packs gerados de novo)
