# Epic 5 Context: Seleções nacionais

<!-- Compiled from planning artifacts. Edit freely. Regenerate with compile-epic-context if planning docs change. -->

## Goal

Entregar o ciclo completo de seleções nacionais no núcleo determinístico e no engine do UaiFoot sem simular ligas estrangeiras: geração inicial de atletas no exterior, datas FIFA e torneios internacionais sobre o motor genérico de competições, convites por reputação em cargos vagos, dupla jornada independente em clube e seleção com delegação ao auxiliar em conflitos de agenda, convocação com desfalque nos clubes e painel de progresso rumo à seleção-alvo, viabilizando a jornada UJ-4.

## Stories

- Story 5.1: Seleções e jogadores do exterior gerados
- Story 5.2: Competições de seleções e datas FIFA
- Story 5.3: Cargo vago e convite por reputação
- Story 5.4: Clube e seleção ao mesmo tempo
- Story 5.5: Convocação
- Story 5.6: Progresso rumo à seleção-alvo e jornada UJ-4

## Requirements & Constraints

- **Elencos sem ligas externas:** seleções usam atletas de clubes brasileiros somados a jogadores no exterior (inclusive brasileiros fora do país) gerados na criação do save com nomes fictícios por nacionalidade e nível proporcional à força da nação. O `data-builder` nunca gera estrangeiros; mesmo pack e seed geram os mesmos atletas.
- **Competições e datas FIFA:** amistosos (até 8 trocas, ou 11 mediante acordo configurado nas regras), eliminatórias de todas as confederações, torneios continentais e Copa do Mundo rodam no mesmo motor declarativo. Em ano de Copa do Mundo, a Série A pausa e a Série B segue; seleções da IA seguem a política padrão.
- **Vacância e convite:** cargos vagam por demissão, saída ou fim de ciclo de Copa. A seleção avalia o ranking exigindo reputação mínima proporcional à sua força, preferindo técnicos do próprio país (admitindo estrangeiros). Qualificado, o usuário recebe convite interruptor na Caixa de entrada; senão, assume um técnico da IA. Recusar reduz a chance de novo convite da mesma seleção no período de resfriamento.
- **Dupla função e conflitos:** o técnico mantém no máximo um contrato de clube e um de seleção (respeitadas cláusulas de exclusividade), somando salários, com metas, confiança, avaliação e demissão independentes; perder um cargo preserva o outro, e ambos pesam na reputação e no ranking mensal. Em conflito de data, a seleção prevalece e o auxiliar comanda o clube pela política padrão, salvo escolha explícita da partida pelo usuário.
- **Convocação e desfalque:** antes de cada data FIFA abre-se prazo validando tamanho da lista e nacionalidade; sem resposta no prazo, a política padrão convoca. Convocados desfalcam os clubes de `D+1` até o fim da janela, e convocar do próprio clube afeta a confiança da diretoria e da torcida.
- **Limites do marco 0.1 e metas:** atletas têm idade e atributos estáticos (evolução, aposentadoria e regens entram no marco 0.2) e finanças não contam na confiança. A execução é offline, reproduzível bit a bit entre Windows, Linux e WebAssembly (1 ou N threads), com criação de jogo ≤ 3 s e dia cheio ≤ 100 ms no desktop.

## Technical Decisions

- **Camadas e módulos canônicos:** regras residem em `crates/rules/src/{competition.rs, laws.rs, career_rules.rs}` (`CompetitionDef`, `LawsDef`, reputação exigida, resfriamento e limites de convocação). A lógica vive em `crates/core/src/national/{mod.rs, generation.rs, competitions.rs, appointment.rs, callup.rs}` com entidades em `crates/core/src/entities/{nation.rs, player.rs, coach.rs, contract.rs}`, sem I/O, relógio, float (`float_arithmetic`/`float_cmp = deny`) ou `HashMap`/`HashSet` (usar `BTreeMap`, `IndexMap` ou `Vec` ordenado).
- **Pack e geração determinística:** nações (força, confederação, listas de nomes por nacionalidade) vêm do `.uaipack` (`data/sample/selecoes/` nos testes), lido só em `new_game`. Em `generation.rs`, atletas do exterior usam `SeedTree::stream` com `SystemTag::GeracaoInicial` (SplitMix64 + `ChaCha8` sem estado salvo, amostragem inteira sem `gen_range`), nomes em `NameTable` e IDs alocados em `Arena<PlayerId, Player>` por `apply` via `TmpRef` com slugs `seed + caminho`.
- **Escrita única e dono por campo:** sistemas leem `&World` em barreiras (`ComandosDoUsuario → MatchDay → PostMatch → Market → Club → Career → Aggregate → DayReport → MonthStart → Virada`) emitindo `Vec<Command>` ordenados por `order_key`. `Career` é dona exclusiva do emprego (`Contract.empregador: Clube(ClubId) | Selecao(NationId)`, até um de cada por `CoachId`) e detecta conflitos na véspera criando `Delegacao { clube, motivo }` salvo `UserCommand::EscolherPartida` (máximo uma partida ao vivo por dia). Reputação e confiança mudam por comandos delta inteiros (`checked_*`/saturação).
- **Decisões, disponibilidade e Views:** convites e convocações são `InboxItem` (`InboxItemId`) com `GameEvent` (`EventPriority::Interrompe`), respondidos via `UserCommand` (`UserCommand::Convocar(lista)`, aceite/recusa); itens vencidos e clubes delegados usam a única `politica_padrao(&World, decisao)` em `crates/core/src/inbox.rs`. Indisponibilidades gravam `desde: Date` valendo em `D+1`. Em `crates/engine/src/views/national.rs`, `ViewRequest::ProgressoSelecao` produz DTOs puros (seleção-alvo, reputação atual × exigida, ocupação e prazo do cargo, seleções observando) em JSON `camelCase` (`type`/`data`), gerando `app/ui/src/bindings.ts` via `specta`.

## Cross-Story Dependencies

- **Ordem interna (`5.1..5.6`):** `5.1` carrega nações e gera atletas do exterior em `new_game`, abastecendo `5.2` e `5.5`. `5.2` ativa datas FIFA e competições de seleções no calendário, provendo agenda e fins de ciclo para `5.3`, `5.4` e `5.5`. `5.3` entrega vacância, filtro de reputação, convite e resfriamento, habilitando o duplo contrato em `5.4` e as observações em `5.6`. `5.4` estabelece contratos simultâneos e `Delegacao` ao auxiliar, base de `5.5` (convocação, desfalque `D+1` e reação no clube). `5.6` integra `5.1..5.5` na View de progresso e no teste determinístico da UJ-4 em `tests/uj_core.rs`.
- **Interfaces externas:** depende dos Épicos 1 (`World`, `SeedTree`, `Command`/`apply`, `pack`, `save`, `engine`), 2 (`Player`, tática, partida e Leis), 3 (motor de `CompetitionDef` e calendário) e 4 (`Coach` com seleção-alvo fixa do save, `Contract`, exclusividade, ranking em `MonthStart` e confiança). Alimenta Caixa de entrada, Carreira e Seleção nos Épicos 6 e 8 (`app/ui/src/screens/selecao/`) e o pack real no Épico 9; ganha evolução/regens no marco 0.2 (Épico 10) e edição no 1.0.0.
