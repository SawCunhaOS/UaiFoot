# Epic 11 Context: Mercado (0.3)

<!-- Compiled from planning artifacts. Edit freely. Regenerate with compile-epic-context if planning docs change. -->

## Goal

Entregar o mercado de transferências e o vestiário do marco `0.3` no core determinístico, engine e UI (desktop e web): contratos com alertas, duas janelas anuais com limites de inscrição e estrangeiros, negociação em duas etapas (clube → jogador e empresário), agentes livres, pré-contrato e juniores alheios com compensação, IA de mercado paralela com rumores no feed e satisfação com pedidos, promessas, líderes e numeração, a até 2 cliques.

## Stories

- Story 11.1: Contratos de jogador e Central de contratos
- Story 11.2: Janelas, inscrição e limites
- Story 11.3: Proposta ao clube
- Story 11.4: Negociação com jogador e empresário
- Story 11.5: Livres, pré-contrato e juniores de outros clubes
- Story 11.6: Tela de Contratações e ações no Elenco
- Story 11.7: IA de mercado
- Story 11.8: Rumores
- Story 11.9: Satisfação e pedidos dos jogadores
- Story 11.10: Promessas, líderes e número de camisa
- Story 11.11: Fechamento do marco 0.3

## Requirements & Constraints

- **Contratos, janelas e limites**: Contratos de atleta trazem salário, duração, multa, bônus (gol, jogo, título) e cláusula de aumento, com alertas aos 12 e 6 meses (evento + item na Caixa do usuário). O pack define duas janelas anuais; fora delas, só livres assinam. Limites de inscritos por competição (ex.: 50 na Série A, até 12 jogos para trocar de clube na mesma competição) e de 8 estrangeiros por partida valem na inscrição e escalação.
- **Negociação e modalidades**: Propostas entre clubes (compra, empréstimo com/sem opção, troca; valor, parcelas, % de revenda, bônus) validam orçamento (ativando orçamento mínimo e autonomia do técnico) e `transfer ban`; respostas (aceite, recusa ou contraproposta com prazo) e ofertas recebidas chegam na Caixa em até N dias. Após acordo, negocia-se salário, duração, luvas e multa com atleta e empresário — cuja personalidade (`ganancioso`, `leal`, `apressado`) altera pedidas e prazos, mitigada por `Negociação` (1–20) — movendo o atleta na data certa e exibindo efeito no orçamento e folha. Pré-contrato abre nos últimos 6 meses; contratar júnior alheio paga compensação de formação.
- **IA e rumores**: Em `Market`, clubes da IA avaliam carências, idade e orçamento/teto salarial (substituindo vendas forçadas simplificadas do `0.2`), publicando transferências e renovações no feed. Parte das negociações e sondagens gera rumor prévio, com fração configurável que não se confirma.
- **Satisfação, pedidos e promessas**: Satisfação (`0–100`) muda por minutos × status esperado, improvisação, resultados e salário × colegas (quedas reduzidas por `Gestão de elenco`). Gatilhos (bom jogo ganhando abaixo da média, sondagem, banco prolongado) geram pedidos na Caixa (aumento, renovação, saída, rescisão) com `Aceitar`, `Prometer`, `Recusar` e `Colocar à venda`. Promessa descumprida (ex.: titular em 5 jogos) derruba satisfação do atleta e amigos; líderes espalham ou seguram insatisfação; camisa negada insatisfaz; titulares `< 30` derrubam moral e confiança da diretoria.
- **Fechamento `0.3`**: Em `uaifoot sim --seasons 20 --report`, todo clube fecha cada janela com elenco mínimo (≥ 23 profissionais `3 GOL / 8 DEF / 7 MEI / 5 ATA` + 7 juniores) e idade/força plausíveis, com e2e (clube → jogador → empresário) e marcos anteriores verdes. Hash idêntico em `1×N` threads e Linux/Windows/WASM, dia ≤ 100 ms desktop, core na CLI antes da UI, zero rede e `pt-BR` coloquial sem regionalismos.

## Technical Decisions

- **Camadas e módulos**: Regras serde em `crates/rules/src/{club_rules.rs,competition.rs}` (`uaifoot-rules`). Lógica em `crates/core/src/market/{mod.rs,contracts.rs,windows.rs,club_negotiation.rs,agent_negotiation.rs,ai_market.rs,satisfaction.rs}`, com `entities/{player.rs,club.rs,contract.rs}`, `living_world/{finance.rs,youth.rs}`, `tactics.rs` e `career/confidence.rs`. Views paginadas em `crates/engine/src/views/{market.rs,squad.rs,player.rs,clubs.rs,inbox.rs,feed.rs}`, DTOs em `crates/engine/src/{session.rs,dto.rs}` (`app/ui/src/bindings.ts` via `specta`) e validação em `crates/cli/src/cmd_sim.rs` e `tests/twenty_seasons.rs`.
- **Escrita única e paralelismo**: Sistemas `System: Sync` leem `&World` e emitem `Vec<Command>` ordenados por `order_key = (etapa, tipo, id_entidade, SystemTag, idx_emissao_local)`, aplicados só em `crates/core/src/apply.rs` (`cycle.rs`: `ComandosDoUsuario → MatchDay → PostMatch → Market → Club → Career → Aggregate → DayReport → MonthStart → Virada`). `Market` usa `par_map_sorted` (`crates/core/src/parallel.rs`, feature `parallel` nativa) e resolve conflitos por `order_key`. Respeitar dono único por campo (`world.rs`), comandos-pedido, deltas `checked_*`/saturação (`Money(i64)` em centavos, satisfação, moral, confiança) e `desde: Date` (`D+1`).
- **Determinismo, entidades e save**: Sem float, `HashMap`/`HashSet`, I/O ou relógio no core; usar `BTreeMap`/`IndexMap`/`Vec`, pontos-base (`0..10_000`) e `SeedTree::stream` (`ChaCha8`/`SplitMix64`, `SystemTag` dedicada). Propostas e pedidos são `InboxItem` (`InboxItemId`) via `UserCommand` ou `politica_padrao` (pulando IA para `Coach.controle == Usuario`), com IDs `u32` via `TmpRef(n)` em `apply`. `GameEvent` traz variante no passado, IDs e inteiros. Mudar `SimState` (sem `tag`/`untagged`/`flatten`/`skip_serializing_if`) sobe `format_version` (`crates/save/src/format.rs`) e `tests/golden_save.rs`.

## UX & Interaction Patterns

- **Telas `0.3`**: Liberar na sidebar (`AppShell.tsx`, Mundo) `app/ui/src/screens/contratacoes/` e criar `app/ui/src/screens/contratos/` (isoladas). `contratacoes/` traz cabeçalho da janela (prazo, orçamento, estrangeiros/jogo), `PillTabs.tsx` (`Busca`, `Observados`, `Propostas`), filtros (tipo, posição, idade, força, valor, divisão A–D, `Livres`) e `DataTable.tsx` virtualizada com `Observar` e `Propor` a ≤ 2 cliques. `contratos/` filtra vencimentos, multas, bônus e alertas 12m/6m.
- **Elenco, gaveta, Caixa e acessibilidade**: `screens/elenco/` ganha `Contrato`, `Salário`, `Satisfação` e menu `Ações` (renovar, empréstimo, à venda, vender agora); `PlayerDrawer.tsx` exibe valor, contrato, salário, satisfação (`MeterBar.tsx` número + texto) e `Fazer proposta` / `Oferecer contrato`. Usar `InboxCard.tsx` (prazo/urgência), `ConfirmDialog.tsx` (efeito em folha/orçamento), `theme/tokens.ts` (`#0F1512`/`#17201B`, `#4ADE80`, claro AA), `Inter`/`Space Grotesk` locais, `1366×768` HiDPI, alvos ≥ 36 px (44 px primários), teclado (`Esc`, `Ctrl+K`) e `app/ui/src/i18n/pt-BR/`.

## Cross-Story Dependencies

- **Ordem interna (`11.1..11.11`)**: `11.1` e `11.2` são base; `11.3` depende de `11.1`–`11.2`; `11.4` de `11.1`–`11.3`; `11.5` de `11.1`, `11.2` e `11.4`; `11.6` expõe `11.1`–`11.5` na UI. `11.7` usa `11.1`–`11.5` no motor paralelo e `11.8` estende `11.3` e `11.7`. `11.9` depende de `11.1` e `11.3`, estendida por `11.10`. `11.11` valida `11.1`–`11.10` em 20 temporadas e e2e (`app/ui/e2e/`).
- **Entre épicos**: Consome carreira/`InboxItem`/eventos (Épico 4), numeração/tática (Épicos 2 e 7), shell/`GameClient`/`DataTable`/`Observados` (Épicos 6–8) e caixa/orçamento/`transfer ban`/base (Épico 10, `0.2`); alimenta Épicos 12 (`0.4`), 13 (`0.5`) e 15 (`1.0.0`).
