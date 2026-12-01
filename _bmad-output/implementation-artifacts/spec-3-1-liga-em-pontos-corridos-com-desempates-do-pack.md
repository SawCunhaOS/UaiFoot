---
title: "Story 3.1: Liga em pontos corridos com desempates do pack"
type: 'feature'
created: '2026-11-29'
status: 'done'
followup_review_recommended: true
deferred:
  - summary: >-
      A nova temporada sobrescreve a tabela e a artilharia da anterior.
    evidence: |-
      AbrirFase usa ligas.insert; nada arquiva campeão nem goleadores (Stories 3.5 e 3.8).
    location: >-
      crates/core/src/apply.rs
    severity: medium
  - summary: >-
      As partidas de liga acumulam em world.partidas sem poda.
    evidence: |-
      Cada temporada acrescenta fixtures com notas; save e varredura diária crescem (Story 3.8).
    location: >-
      crates/core/src/competitions/mod.rs
    severity: medium
  - summary: >-
      Nada impede um clube de jogar duas vezes na mesma data entre ligas, fases e amistosos.
    evidence: |-
      Só amistosos são checados entre si; o segundo DefinirAmarelos do dia sobrescreve o primeiro (Story 3.4).
    location: >-
      crates/core/src/competitions/mod.rs
    severity: medium
  - summary: >-
      Partida de liga não realizada fica sem resultado para sempre.
    evidence: |-
      jogar emite PartidaNaoRealizada sem remarcar nem dar W.O.; a tabela fica com jogos desiguais.
    location: >-
      crates/core/src/cycle.rs
    severity: medium
baseline_revision: '02bba60ab916b87984126b27d346e0d8d64330ef'
route: 'dispatch'
review_loop_iteration: 1
context:
  - '{project-root}/_bmad-output/implementation-artifacts/epic-3-context.md'
---

<frozen-after-approval reason="human-owned intent — do not modify unless human renegotiates">

## Intent

**Problem:** O simulador precisa de um motor de pontos corridos inteiramente dirigido por dados para rodar ligas como Série A, Série B e fases estaduais sem regras fixas em Rust. Sem desempates configuráveis, zonas textuais e artilharia integrada, tabelas divergem dos regulamentos anuais do pack.

**Approach:** Definir `CompetitionDef` e `StageDef::League` em `crates/rules/src/competition.rs` e implementar o motor puro em `crates/core/src/competitions/league.rs`, gerando fixtures em ordem determinística e emitindo `Command` para `apply`, além de expor tabela e artilharia em `crates/engine/src/views/competitions.rs`.

## Boundaries & Constraints

**Always:** Manter determinismo absoluto sem floats (`float_arithmetic`/`float_cmp = deny`), `HashMap` ou I/O no core; ordenar emissões por `(etapa, tipo, id_entidade, SystemTag, idx_emissão_local)`; usar `SeedTree::stream(..., SystemTag::Sorteio, ...)` no desempate por sorteio; gerar `Fixture` e `MatchId` (`TmpRef`) juntos em `(competição, fase, chave)`.

**Never:** Codificar regras nominais de Série A/B/estaduais em Rust; usar `unwrap`/`expect`/`panic`; reler arquivos do pack durante a temporada; alterar dados fora de `apply(&mut World, Command)`.

## I/O & Edge-Case Matrix

| Scenario | Input / State | Expected Output / Behavior | Error Handling |
|----------|--------------|---------------------------|----------------|
| Liga turno e returno | `CompetitionDef` com `StageDef::League`, `Fixed(20)` e `Tiebreaker` | Gera 38 rodadas, soma 3/1/0 por jogo, aplica desempates e zonas | N/A |
| Empate total até sorteio | Dois clubes empatados em pontos, vitórias, saldo, gols, confronto e cartões | Resolve por `SeedTree` determinístico idêntico em 1×N threads e plataformas | N/A |
| Lista de `Tiebreaker` inválida ou vazia | `CompetitionDef` sem critérios ou com `Fixed` ímpar sem folga prevista | Recusa na validação/carregamento antes de mutar o `World` | `PackError::InvalidCompetition` / `competitions.invalid_def` |

</frozen-after-approval>

## Code Map

- `crates/rules/src/competition.rs` -- tipos `CompetitionDef`, `StageDef`, `EntrySource::Fixed`, `Tiebreaker`, `ZoneDef`, `PrizeRule`
- `crates/core/src/competitions/league.rs` -- geração de tabela Bergen, cálculo de classificação 3/1/0, desempates e artilharia por competição
- `crates/core/src/competitions/mod.rs` -- registro de sistemas da etapa `MatchDay`/`PostMatch` emitindo `Command`
- `crates/core/src/world.rs` -- armazenamento das `CompetitionDef` vigentes (`valid_from`/`valid_until`), classificações e artilharia
- `crates/engine/src/views/competitions.rs` -- DTOs de tabela com `ZoneDef` (rótulo textual) e artilharia da competição

## Tasks & Acceptance

**Execution:**
- [x] `crates/rules/src/competition.rs` -- modelar `CompetitionDef`, `StageDef::League`, `Tiebreaker` e `ZoneDef` em `serde` -- viabilizar ligas declarativas no pack
- [x] `crates/core/src/competitions/league.rs` -- implementar pareamento determinístico, pontuação 3/1/0, cadeia de desempates e artilharia por competição -- atender FR-9 e AD-7
- [x] `crates/engine/src/views/competitions.rs` -- mapear posições, zonas textuais e goleadores para DTOs da View -- expor tabela e artilharia sem lógica na UI
- [x] `crates/core/src/competitions/league.rs` -- adicionar testes unitários e `proptest` de invariantes de tabela (soma de pontos lida de `PointsDef`, vitórias, saldo e determinismo de sorteio) -- validar matriz I/O e zero pânico
- [x] `crates/rules/src/competition.rs`, `crates/core/src/world.rs` -- `CompetitionDef` ganha `fases: Vec<StageDef>` com `valid_from`/`valid_until`; `World` guarda defs vigentes, classificações (`LeagueRecord`) e artilharia; incrementar `FORMAT_VERSION` e regenerar o golden save de forma explícita
- [x] `crates/pack/src/validate.rs`, loader do pack -- chamar `validate_stage` no carregamento; recusa com `PackError::InvalidCompetition` / `competitions.invalid_def`, antes de mutar o `World`; teste de pack cobrindo isso
- [x] `crates/core/src/competitions/mod.rs` -- registrar sistemas `MatchDay`/`PostMatch` que chamam `registrar` e emitem `Command`s ordenados por `(etapa, tipo, id_entidade, SystemTag, idx_emissão_local)`; `TmpRef` por `(competição, fase, chave)`
- [x] `crates/core/src/competitions/league.rs` -- sorteio de `classificar` semeado por âncora fixa da fase (não pela data da consulta); `classificar` e `registrar` erram em clubes fora da lista/duplicados/contagem ≠ `def.clubes()`; `HeadToHead` considera pontos, saldo e gols do subgrupo; overflow de `TmpRef` retorna erro
- [x] `crates/core/src/apply.rs`, `crates/rules/src/competition.rs` -- validar `Create(Fixture)` (mandante≠visitante, clubes existentes) e endurecer `validate` (zonas sobrepostas, prêmios 0/>n, `Points` presente, vitória≥empate)
- [x] Testes -- um caso decisivo por critério (`Wins`, `GoalsFor`, `HeadToHead`, `FewestYellowCards`, `DrawLot` variando com a seed), `registrar`, `league_table_view` (fronteiras de zona; entidade ausente não derruba a view), `apply` de `Create(Fixture)` e `PointsDef` customizado

**Acceptance Criteria:**
- Given uma `CompetitionDef` com `StageDef::League` (turno único ou turno e returno), `EntrySource::Fixed`, `Tiebreaker` ordenados, `ZoneDef` e `valid_from`/`valid_until`, when a temporada começa, then `Fixture` e `MatchId` nascem juntos em `(competição, fase, chave)` com cada rodada alocada numa única data.
- Given rodadas finalizadas, when a classificação é apurada, then a tabela soma 3/1/0 (validado via `proptest`), aplica desempates na ordem do pack (vitórias, saldo, gols pró, confronto direto, menos vermelhos, menos amarelos, sorteio determinístico) e expõe zonas com rótulo textual e artilharia por competição na View.

## Implementation Notes

## Spec Change Log

### 2026-11-30 — Iteração 1 (bad_spec)
- **Gatilho:** a 1ª implementação omitiu `CompetitionDef` com fases/`valid_from`/`valid_until`, o armazenamento no `World`, o sistema `MatchDay`/`PostMatch` e a ligação de `validate_stage` ao carregamento do pack, alegando que mudar o `World`/`CompetitionDef` quebraria o save golden. O spec não dizia que isso é permitido.
- **Emenda:** mudar o formato do save **é autorizado** nesta story: incrementar `FORMAT_VERSION`, adicionar migração/regeneração do golden save de forma explícita e documentada (um commit/teste que mostre a regeneração intencional). Os itens omitidos passam a ser tarefas obrigatórias (ver Tasks & Acceptance).
- **Estado ruim evitado:** entregar só funções puras sem ligação com pack/`World`/`apply`, com testes que só exercitam o nível de função.
- **KEEP (preservar na re-derivação):** o patch da iteração 1 está em `patches/story-3-1-iteracao-1.patch` (ignorar quando discordar do spec). Preservar: método do círculo sobre `ClubId` ordenado com mandos via `SeedTree` (`SystemTag::Sorteio = 7`, no fim do enum), returno invertido, uma data por rodada; `PointsDef` 3/1/0; `LeagueDef::validate()` (desempates vazios/duplicados/sem `DrawLot` final, `Fixed` ímpar sem folga, zonas fora da tabela); `NewEntity::Fixture` em `apply` alocando `MatchId` no mesmo comando; `classificar` com confronto direto restrito ao subgrupo e sorteio como permutação global independente da ordem de entrada; `artilharia`; `league_table_view`; `PackError::InvalidCompetition` (`competitions.invalid_def`); 9 testes + proptest.

## Review Triage Log

### 2026-11-30 — Review pass 1
- verdicts: 20 linhas — high 3, medium 9, low 6, false 0, maybe-false 2 (achados de várias camadas agrupados por causa-raiz; camadas citadas em cada linha)
- findings:
  - `[high]` `[bad_spec]` Sem `CompetitionDef` com fases, `valid_from`/`valid_until`, nem armazenamento de defs/classificação/artilharia no `World` — desvio direto do AC 1 e do Code Map; emenda: save format change autorizado.
  - `[high]` `[bad_spec]` Nenhum sistema `MatchDay`/`PostMatch` registrado; `registrar` sem chamador — desvio do Code Map (`competitions/mod.rs`); emenda: tarefa obrigatória.
  - `[high]` `[bad_spec]` `validate_stage` nunca é chamada no carregamento do pack; recusa `competitions.invalid_def` inalcançável (Edge Case, Intent Auditor) — emenda: tarefa de ligação no loader + teste.
  - `[medium]` `[bad_spec]` `TmpRef` sem `(competição, fase)`; emissões sem ordenação `(etapa, tipo, id, SystemTag, idx)` (Edge Case, Intent Auditor, Blind) — emenda: tarefa.
  - `[medium]` `[bad_spec]` Sorteio de `classificar` semeado pela data da consulta → tabela instável dia a dia (Edge Case ×2) — emenda: semear por âncora fixa da fase.
  - `[medium]` `[patch→absorvido]` Sem teste de `apply` com `Create(Fixture)`; sem validação de fixture (mandante≠visitante, clubes existentes) (Verification Gap, Edge Case, Blind) — absorvido na re-derivação.
  - `[medium]` `[patch→absorvido]` `HeadToHead`, `Wins`, `GoalsFor`, `FewestYellowCards`, `DrawLot` sem teste decisivo; teste de confronto direto não exercita o critério (Verification Gap, Edge Case, Intent, Blind).
  - `[medium]` `[patch→absorvido]` `registrar` e `league_table_view` sem teste; cartões atribuídos ao visitante por padrão se clube não pertence ao jogo (Verification Gap, Edge Case, Intent).
  - `[medium]` `[patch→absorvido]` `classificar` descarta silenciosamente clubes/partidas fora da lista e duplicatas; contagem ≠ `def.clubes()` aceita (Edge Case, Blind).
  - `[medium]` `[patch→absorvido]` `validate` não checa zonas sobrepostas, prêmios (posição 0/>n), `Points` ausente nos desempates, vitória<empate (Edge Case, Blind).
  - `[medium]` `[patch→absorvido]` View falha inteira se um artilheiro/clube não resolve (Edge Case).
  - `[medium]` `[patch→absorvido]` `HeadToHead` só por pontos, sem saldo/gols do confronto; artilharia vs placar sem verificação de coerência (Blind).
  - `[low]` `[patch→absorvido]` `saturating_add` do `TmpRef` repete `u32::MAX` no overflow (Edge Case).
  - `[low]` `[patch→absorvido]` Mandos por moeda independente sem balanceamento mandante/visitante (Blind).
  - `[low]` `[patch→absorvido]` Proptest com somas fixas 3/2 em vez de `PointsDef`; `saturating_neg` e `as u32` desnecessários; `PointsDef` customizado sem teste (Blind, Verification Gap).
  - `[low]` `[patch→absorvido]` Teste `sorteio_final_e_estavel` não verifica dependência da seed; comentário do teste de confronto direto desalinhado (Intent, Verification Gap).
  - `[low]` `[reject]` `validate()` exige `DrawLot` final e `folga_prevista` booleano — decisão de design coerente com a matriz; sem dano nomeado.
  - `[low]` `[reject]` Spec com `in-progress` sem checklist atualizado (Blind) — corrigido pelo próprio fluxo; fix seria editar o spec.
  - `[maybe-false]` `[defer]` Cobertura de `validate_stage` pelo caminho de pack só valerá após a ligação ao loader (coberto pela tarefa; sem item adicional).
  - `[maybe-false]` `[reject]` Truncamento do relatório do Blind Hunter (partes de `tests.rs`/view não lidas) — sem alegação verificável.

### 2026-12-01 — Review pass 2
- verdicts: 48 findings — high 1, medium 14, low 30, false 3, maybe-false 0
- findings:
  - `[high]` `[patch]` Blind: até n-1 jogos seguidos do mesmo lado — confirmado por simulação (19 com 20 clubes); trocado por tabela Berger alternada, teste limita a sequência a 4 (n=4..=21).
  - `[low]` `[reject]` Blind: seed não mudava os confrontos por rodada — pareamento fixo é a decisão das Design Notes; o patch dos mandos passou a girar os clubes pela seed.
  - `[medium]` `[defer]` Blind: nova temporada apaga a anterior — histórico pertence às Stories 3.5/3.8.
  - `[medium]` `[defer]` Blind: partidas acumulam sem retenção — Story 3.8.
  - `[medium]` `[defer]` Blind: colisão de datas não validada — calendário integrado é a Story 3.4.
  - `[low]` `[reject]` Blind: registro que falha travaria o advance — nenhum caminho do ciclo produz fase sem liga; só save adulterado; erro alto é aceitável.
  - `[low]` `[reject]` Blind: apply confia no registro — o único emissor deriva de fixture.resultado; exigiria guardas para estado não demonstrado.
  - `[low]` `[reject]` Blind: W.O. deixa artilharia maior que o placar — raro e exige decisão de regulamento.
  - `[medium]` `[defer]` Blind: partida não realizada nunca se resolve — comportamento pré-existente do MatchDay, agora visível na liga.
  - `[low]` `[reject]` Blind: liga pode não abrir em silêncio (>=4096 competições, 1ª rodada passada) — improvável; correção adiciona relatório de erro.
  - `[low]` `[reject]` Blind: temporada cruzando o ano — o calendário nacional cabe no ano civil; mudança de formato.
  - `[low]` `[reject]` Blind: validate aceita derrota>empate, rótulo vazio, prêmio repetido — erro improvável de autor de pack; exige novos ramos.
  - `[low]` `[reject]` Blind: confronto direto não reaplicado a subgrupos — spec pede confronto restrito ao subgrupo empatado; reaplicação não definida.
  - `[false]` `[reject]` Blind: clube do artilheiro desatualizado — não existe comando de transferência, o jogador não troca de clube.
  - `[low]` `[reject]` Blind: sem dados em data/sample nem host — pack é a Story 3.7; telas são do Epic 8.
  - `[medium]` `[patch]` Blind: sem teste 1×N threads com liga — adicionado a_season_does_not_depend_on_the_number_of_threads.
  - `[low]` `[reject]` Blind: árbitro repetido na rodada — limitação pré-existente de escalar_arbitro, já marcada no código.
  - `[medium]` `[defer]` Edge: dois jogos no mesmo dia perdem amarelos — mesmo item da colisão de datas.
  - `[low]` `[reject]` Edge: save com fase sem Liga carrega e trava — requer save feito à mão.
  - `[medium]` `[defer]` Edge: partida abaixo do mínimo nunca é rejogada — mesmo item da partida não realizada.
  - `[low]` `[reject]` Edge: CompetitionId >= 4096 — pack irrealista.
  - `[low]` `[reject]` Edge: RegistrarJogoLiga não confere placar/artilheiros/ano — emissor único e interno.
  - `[low]` `[reject]` Edge: Create(Fixture) aceita resultado preenchido ou regras desconhecidas — emissor único e interno.
  - `[low]` `[reject]` Edge: derrota maior que empate — erro improvável de pack; novo ramo.
  - `[low]` `[reject]` Edge: prêmios com posição repetida — prêmios ainda não são pagos; novo ramo.
  - `[low]` `[reject]` Edge: rótulo de zona vazio — cosmético; novo ramo.
  - `[low]` `[reject]` Edge: artilharia por fase, não por competição — só diverge com várias fases (Story 3.3).
  - `[medium]` `[patch]` Gap: competição repassada à partida sem teste — adicionado league_matches_carry_their_competition_to_referee_and_var (falha com None).
  - `[medium]` `[patch]` Gap: condições de abertura da temporada sem teste — casos de data passada, fora do calendário e fora da vigência.
  - `[medium]` `[patch]` Gap: valores da tabela na View sem asserção — linhas conferidas contra os resultados; sorteio ancorado em seed e temporada.
  - `[medium]` `[patch]` Gap: recusas novas do apply sem caso — clube inexistente, jogo não disputado, fase None e outra fase.
  - `[low]` `[patch]` Gap: limites sem teste — 17 fases, Fixed(257), datas curtas, longas e trocadas.
  - `[low]` `[reject]` Intent: 38 rodadas só em teste unitário — mesmo caminho de código do teste ponta a ponta com 8 clubes.
  - `[medium]` `[patch]` Intent: tabela ponta a ponta não comparada aos resultados — coberto pelo teste da View.
  - `[medium]` `[patch]` Intent: 1×N threads não demonstrado — coberto pelo teste de threads.
  - `[false]` `[reject]` Intent: competitions.invalid_def só no Display — é onde o código aparece e o teste do pack o confere.
  - `[low]` `[reject]` Intent: view sem consumidor fora de testes — telas são do Epic 8.
  - `[low]` `[reject]` carried Intent: definição de lista válida mais ampla — decisão coerente com a matriz; sem dano nomeado.
  - `[low]` `[reject]` carried Intent: folga_prevista booleano — decisão coerente com a matriz.
  - `[low]` `[reject]` Intent: artilharia por fase — Story 3.3.
  - `[low]` `[reject]` Intent: fases recebem todos os participantes sem encadeamento — Story 3.3.
  - `[low]` `[reject]` Intent: datas presas ao ano civil — suficiente para o calendário nacional.
  - `[low]` `[reject]` Intent: liga com 1ª data passada só abre no ano seguinte — evita criar jogos no passado.
  - `[low]` `[reject]` Intent: participante sem clube não abre a fase em silêncio — pack já valida referências.
  - `[medium]` `[defer]` Intent: reabertura sobrescreve a temporada — mesmo item do histórico.
  - `[false]` `[reject]` Intent: confronto direto e limites fixos em Rust — nenhuma regra nominal; a composição foi pedida pelo spec e os limites vêm do TmpRef.
  - `[low]` `[reject]` Intent: apply não confere placar nem fixtures — emissor único e interno.
  - `[low]` `[reject]` Intent: nenhum dado distribuído declara fases — Story 3.7.

## Design Notes

O algoritmo de turno e returno usa rotação fixa sobre `BTreeMap` ordenado de `ClubId` antes do sorteio de mandos via `SeedTree`. O confronto direto considera apenas os jogos entre o subgrupo empatado, recorrendo ao restante da lista até o sorteio determinístico.

```rust
pub enum Tiebreaker {
    Points, Wins, GoalDiff, GoalsFor, HeadToHead, FewestRedCards, FewestYellowCards, DrawLot,
}
pub struct ZoneDef { pub from_pos: u16, pub to_pos: u16, pub label: String, pub kind: ZoneKind }
```

## Verification

**Commands:**
- `cargo test -p uaifoot-core competitions::league` -- expected: todos os testes unitários e `proptest` de pontos corridos passam sem falhas
- `cargo clippy --workspace --all-targets -- -D warnings` -- expected: zero avisos ou violações de lints de determinismo

## Auto Run Result

Status: done

**Resumo:** motor de pontos corridos dirigido pelo pack, ligado ao carregamento, ao `World`, ao ciclo diário e à View.

**Arquivos principais:**
- `crates/rules/src/competition.rs` — `StageDef::League`, desempates, zonas, prêmios e validação.
- `crates/core/src/competitions/league.rs` (+ `league/tests.rs`) — calendário Berger, registro, classificação e artilharia.
- `crates/core/src/competitions/mod.rs`, `cycle.rs` — abertura da temporada, registro no `PostMatch` e competição repassada à partida.
- `crates/core/src/{apply,command,world,rng,error,lib}.rs`, `competitions/calendar.rs` — novos comandos, `World.ligas`, `Fixture.fase`.
- `crates/pack/src/{validate,loader,error,lib}.rs` — recusa `competitions.invalid_def`.
- `crates/engine/src/views/competitions.rs`, `views/mod.rs`, `lib.rs`, `session.rs` — `league_table_view`.
- `crates/save/src/format.rs`, `tests/golden*` — `FORMAT_VERSION` 14 e golden v14 regenerado de propósito.
- Testes: `crates/engine/tests/league.rs`, `crates/pack/tests/pack.rs`, `tests/determinism.rs`.

**Revisão:** patches aplicados — high 1 (mandos), medium 5 (testes de threads, competição, abertura, View, apply), low 1 (testes de limites). Adiados: 4 itens (ver `deferred`). Rejeitados: ver Review Triage Log.

**Revisão de acompanhamento recomendada:** sim. Risco não verificado: o novo esquema Berger de pareamento e mandos entrou como patch e não passou pelas camadas independentes de revisão.

**Verificação:** `cargo fmt --check` ok; `cargo clippy --workspace --all-targets -- -D warnings` sem avisos; `cargo test --workspace` 293 passaram; `cargo test -p uaifoot-core competitions::league` 19 passaram; `cargo deny check` ok.

**Riscos residuais:** Windows e WASM não executados localmente; `data/sample` ainda sem ligas (Story 3.7).
