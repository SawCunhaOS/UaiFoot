# Epic 10 Context: Mundo vivo (0.2)

<!-- Compiled from planning artifacts. Edit freely. Regenerate with compile-epic-context if planning docs change. -->

## Goal

O Épico 10 entrega o marco `0.2`, convertendo elencos e cofres estáticos num mundo sustentável por décadas: atletas evoluem rumo ao potencial, lesionam-se por desgaste, aposentam-se e cedem lugar a regens; o técnico gere treinos, base sub-21 e amistosos; e clubes operam sob caixa real, orçamentos da diretoria e crises financeiras que pesam na confiança e nota anual, validados em 20 temporadas estáveis.

## Stories

- Story 10.1: Evolução por idade e potencial
- Story 10.2: Aposentadoria e regens
- Story 10.3: Lesões por condição e sequência
- Story 10.4: Treinos
- Story 10.5: Base sub-21
- Story 10.6: Amistosos e torneios de pré-temporada
- Story 10.7: Finanças do clube
- Story 10.8: Orçamento da diretoria e crise financeira
- Story 10.9: Finanças na confiança e na nota
- Story 10.10: Fechamento do marco 0.2

## Requirements & Constraints

- **Evolução, aposentadoria e regens:** Atributos (`1..=99`) avançam rumo ao potencial oculto por curva inteira de idade (sobe até ~27, estável até ~30, cai depois), acelerados por minutos, liga, estrutura de treino, média ≥ 7,0 em jovens ≤ 23, Desenvolvimento do técnico e pelo título permanente de **Craque** (que também concede valorização de mercado/salário e leve bônus inteiro em jogos decisivos via `RuleSet`), com variação individual (inclusive estrangeiros gerados). Na virada anual, a aposentadoria cresce desde ~33 anos (ou antes com queda de rendimento); aposentados podem virar técnicos IA e clubes recebem regens proporcionais à base, com nomes por nacionalidade e chance rara (escalada pelo nível da base e potencial `Generational`) de um regen já nascer com o título de **Craque**.
- **Lesões, treinos e base:** Condição baixa, sequência de jogos e treino físico intenso elevam o risco de lesão (dias a meses). O usuário define intensidade semanal (`Leve`/`Normal`/`Forte`), plano diário (`Físico`, `Tático`, `Técnico`, `Bolas paradas`, `Recuperação`, `Folga`; jogo fixo) e foco individual; sem escolha, a política padrão aplica plano equilibrado. Juniores sub-21 exibem potencial qualitativo e selo de **Craque** (quando nascem com o título), jogam amistosos e são promovíveis ao profissional a qualquer momento.
- **Amistosos e pré-temporada:** Dias livres permitem marcar/cancelar amistosos contra Séries C/D e estrangeiros gerados, escolhendo mando com prévia de público/renda ou cota, vedando passado/hoje e exigindo ≥ 2 dias entre jogos. Torneios de pré-temporada/verão são convites opcionais com renda e ritmo.
- **Finanças, orçamento e avaliação:** Do caixa inicial do pack entram bilheteria (público × preço), TV por divisão/posição, premiações e vendas; saem folha, bicho dobrado do craque, multas rescisórias, manutenção e juros, com relatório mensal/histórico. Na virada, a diretoria fixa orçamento de transferências e teto salarial. Saldo negativo prolongado gera atraso salarial (moral cai), venda forçada simplificada (clube IA/gerado) e *transfer ban*. Finanças e orçamento pesam alto na confiança da diretoria e, com evolução de jovens, compõem a nota anual (`0–10`).
- **Escopo e critérios do `0.2`:** Mercado completo, contratos de atletas, satisfação, estádio e patrocínios ficam para `0.3`/`0.4`. Core validado via CLI antes da UI: 20 temporadas nos packs fictício e real com nível médio das ligas estável, IA em crise abaixo do limite calibrado, determinismo bit a bit (1×N threads, Linux/Windows/WASM), dia cheio ≤ 100 ms (desktop 8 threads), temporada ≤ 30 s e suítes `0.1`, `UJ-3` e `UJ-5` verdes.

## Technical Decisions

- **Módulos canônicos:** Regras serde puras em `crates/rules/src/{player_rules.rs, club_rules.rs, career_rules.rs}`. Simulação em `crates/core/src/living_world/{mod.rs, recovery.rs, progression.rs, retirement.rs, injuries.rs, training.rs, youth.rs, finance.rs}`, integrada a `competitions/{calendar.rs, season_rollover.rs}` e `career/{confidence.rs, season_eval.rs, ai_coaches.rs}`. Views em `crates/engine/src/views/{home.rs, calendar.rs, squad.rs, training.rs, inbox.rs, career.rs}` com DTOs `specta` em `app/ui/src/bindings.ts`. Simulação longa em `crates/cli/src/cmd_sim.rs` (`uaifoot sim --seasons 20 --report`) e `tests/twenty_seasons.rs`.
- **Escrita única e ciclo:** Sistemas leem `&World` (`par_map_sorted` nativo) e emitem `Vec<Command>` ordenados por `order_key = (etapa, tipo, id_entidade, SystemTag, idx_emissao_local)` em `crates/core/src/apply.rs`, com dono único por campo. Em `ComandosDoUsuario → MatchDay → PostMatch → Market → Club → Career → Aggregate → DayReport → MonthStart → Virada`: lesões de jogo em `PostMatch` (disponibilidade `D+1` via `desde: Date`); treinos, evolução, caixa e crises em `Club`; confiança e ex-atletas técnicos em `Career`; relatório mensal em `MonthStart`; na `Virada`, orçamentos e aposentadoria/regens rodam após relatórios/metas e antes de `CompetitionDef` e compactação.
- **Determinismo, `Money` e IDs:** Sem float (`float_arithmetic = deny`) ou `HashMap`/`HashSet` no core; pontos-base inteiros (`0..10_000`), `BTreeMap`/`IndexMap` e streams `ChaCha8` (`SeedTree::stream`, `SystemTag` dedicadas). `Money(i64)` em centavos (`number` JSON `< 2^53`) muda só por comandos delta (`checked_*`), testado com `proptest`. Regens e técnicos criados usam `Command::Create { tmp: TmpRef(n), .. }` e `NameTable`, sem reutilizar `PlayerId`/`CoachId`. Mudar `SimState` incrementa `format_version` (`crates/save/src/format.rs`) e atualiza o save dourado.

## UX & Interaction Patterns

- **Navegação:** `app/ui/src/layouts/AppShell.tsx` habilita `Treinos` em Time (ocultando `Contratações` e `Meu clube`). Rotas isoladas `app/ui/src/screens/{treinos/, base/}` usam `GameClient` via TanStack Query sem regra na UI, a ≤ 2 cliques do Início.
- **Telas e acessibilidade:** `treinos/` traz intensidade, agenda diária (jogo fixo), foco individual e efeito previsto com alertas âmbar `#F5B841` (físico na véspera, formação nova sem tático, carga forte com desgaste). `base/` usa `DataTable.tsx` virtualizada com potencial qualitativo e `Promover` (`ConfirmDialog.tsx` se irreversível). `calendario/` marca/cancela amistosos em dias livres com prévia financeira e bloqueios; torneios e crises geram `InboxCard.tsx` e feed (`i18n/pt-BR/`). `inicio/` exibe caixa, folha e relatório mensal/histórico. Contraste AA (escuro/claro), `Inter` + `Space Grotesk`, teclado integral (`shortcuts.ts`), alvos ≥ 36 px (44 px principais) e `MeterBar.tsx` com número + texto/ícone.

## Cross-Story Dependencies

- **Ciclo físico (`10.1`–`10.3`):** `10.1` usa atributos do `0.1`; `10.2` depende de `10.1` e alimenta `ai_coaches`; `10.3` estende pós-jogo e disponibilidade `D+1`.
- **Preparação (`10.4`–`10.6`):** `10.4` depende de `10.1` e `10.3`; `10.5` consome juniores e regens de `10.2`; `10.6` integra `calendar.rs`, escala juniores de `10.5` e gera receita para `10.7`.
- **Economia e marco (`10.7`–`10.10`):** `10.7` cria o razão `Money` (bilheteria, premiações, bicho dobrado e `10.6`); `10.8` usa `10.7` para orçamentos e crises (venda simplificada até o Épico 11 / `0.3`); `10.9` acopla `10.1`, `10.7` e `10.8` à confiança e nota anual preservando `UJ-3`; `10.10` valida `10.1`–`10.9` em 20 temporadas, liberando `0.3`/`0.4`.
