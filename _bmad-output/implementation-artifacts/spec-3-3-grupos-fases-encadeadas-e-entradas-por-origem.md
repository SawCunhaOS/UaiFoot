---
title: "Story 3.3: Grupos, fases encadeadas e entradas por origem"
type: 'feature'
created: '2026-11-29'
status: 'done'
followup_review_recommended: true
deferred:
  - summary: >-
      Pack válido pode deixar uma fase sem abrir, em silêncio.
    evidence: |-
      Ranking ou vagas estaduais curtos após exclusões e saltos, teto por UF estourado ou clube sem estado vindos de origem dinâmica; AberturaDeLigas descarta o erro (tolerância vinda da Story 3.1).
    location: >-
      crates/core/src/competitions/mod.rs
    severity: medium
  - summary: >-
      SCHEMA_VERSION do pack não subiu apesar do formato novo.
    evidence: |-
      Stories 3.1 a 3.3 acrescentaram fases e campos mantendo a versão 11; um binário antigo falha no parse em vez de avisar a versão.
    location: >-
      crates/pack/src/manifest.rs
    severity: medium
baseline_revision: '45ea4c1c0c008e8f69dcf3b0177708b1b5ae512a'
route: 'dispatch'
review_loop_iteration: 0
context:
  - '{project-root}/_bmad-output/implementation-artifacts/epic-3-context.md'
---

<frozen-after-approval reason="human-owned intent — do not modify unless human renegotiates">

## Intent

**Problem:** Formatos como Série C (2 grupos de 14 e quadrangulares), Série D (16 grupos regionalizados de 6 com teto por estado e repescagem) e Copa do Brasil dependem de fases encadeadas e vagas vindas de outras competições, estaduais ou Ranking CBF.

**Approach:** Implementar `StageDef::Groups` e o resolvedor de `EntrySource` (`FromOutcome`, `StateQualifiers`, `CbfRanking`) em `crates/core/src/competitions/groups.rs`, acoplando a validação de DAG e cobertura de vagas em `crates/pack/src/validate.rs`.

## Boundaries & Constraints

**Always:** Resolver dependências entre fases e competições em ordem topológica determinística; zerar pontos entre fases quando configurado no pack; respeitar restrições regionais e teto de clubes por UF na alocação de grupos; validar aciclicidade e origem completa no `pack validate`.

**Never:** Permitir ciclos de dependência ou vagas órfãs em produção; usar `HashMap` ou aleatoriedade não semeada na distribuição regional; hardcodar regras de Série C, Série D ou Copa Verde no código Rust.

## I/O & Edge-Case Matrix

| Scenario | Input / State | Expected Output / Behavior | Error Handling |
|----------|--------------|---------------------------|----------------|
| Fase encadeada e grupos regionalizados | Série D com 96 clubes, 16 grupos de 6 e `max_per_state: 3`; quadrangular zerado | Aloca grupos cumprindo limite por UF, zera pontos na nova fase e promove classificados na data prevista | N/A |
| Jogos cruzados entre grupos/conferências | `CrossGroup` ou `Conference` com `EntrySource::FromOutcome` | Monta confrontos entre grupo A × grupo B na data de abertura da fase | N/A |
| Ciclo ou vaga sem origem no pack | `CompetitionDef` referenciando a si mesma em ciclo ou `FromOutcome` inexistente | `pack validate` aborta apontando competição, fase e vaga inválidas | `PackError::CycleDetected` / `PackError::UnresolvedSlot` |

</frozen-after-approval>

## Code Map

- `crates/rules/src/competition.rs` -- `EntrySource::{Fixed, FromOutcome, StateQualifiers, CbfRanking}`, `StageDef::Groups`, `GroupConstraint`
- `crates/core/src/competitions/groups.rs` -- formação de grupos com restrição por UF/região, jogos cruzados, zeragem de pontos e resolução de `EntrySource`
- `crates/pack/src/validate.rs` -- detecção de ciclos em grafo de dependências e verificação de cardinalidade das vagas
- `crates/cli/src/cmd_validate.rs` -- exibição legível de erros apontando competição e vaga faltante
- `crates/engine/src/views/competitions.rs` -- DTO de tabelas por grupo e chaveamento entre fases

## Tasks & Acceptance

**Execution:**
- [x] `crates/rules/src/competition.rs` -- adicionar `EntrySource` dinâmico, `GroupConstraint` (UF/região) e modos de pareamento intragrupo/cruzado -- expressar Série C, D e regionais
- [x] `crates/core/src/competitions/groups.rs` -- implementar algoritmo determinístico de distribuição com backtracking/restrição por UF, transição entre fases e zeragem de pontuação -- resolver entradas encadeadas na data certa
- [x] `crates/pack/src/validate.rs` -- construir grafo dirigido de `CompetitionDef`/`StageDef` e validar DAG e soma exata de vagas -- impedir ciclos ou lacunas antes do jogo iniciar
- [x] `crates/core/src/competitions/groups.rs` -- criar testes de 96 clubes com `max_per_state: 3`, jogos cruzados e testes negativos no `pack validate` -- cobrir bordas e erros

**Acceptance Criteria:**
- Given `entrants` do tipo `FromOutcome`, `StateQualifiers` ou `CbfRanking` e fases de grupos (incluindo jogos cruzados, conferências e pontuação zerada por fase), when uma fase ou competição depende de outra, then os classificados são inseridos na fase seguinte na data correta e os grupos obedecem restrições do pack (ex.: máximo 3 clubes do mesmo estado por grupo na Série D).
- Given `pack validate` executado sobre um pack, when houver ciclo de dependência ou vaga sem origem, then a validação falha explicitamente indicando a competição e a vaga problemática.

## Implementation Notes

- `EntrySource::Fixed` stays a count over `participantes` (not `Vec<u32>`); added `Combined` so a stage can sum several sources.
- Group formation is a constructive pass (forced picks per state, then fill in order): it finds a solution whenever one exists, without backtracking.
- `CbfRanking` reads `calendario.ranking_cbf` (static pack list until Story 3.6); `StateQualifiers` reads the competition with `estado: Some(uf)` in the same season.
- Pack additions: `Clube.estado`/`regiao`, `CompetitionDef.estado`, `LeagueDef.zera_pontos`, `StageDef::Groups` (`Pairing::{IntraGroup, CrossGroup}`). Save `FORMAT_VERSION` 16.
- Dependencies resolve within one season only; previous-season outcomes belong to Story 3.5.

## Spec Change Log

## Review Triage Log

### 2026-12-01 — Review pass
- verdicts: 45 findings — high 0, medium 23, low 21, false 1, maybe-false 0
- findings:
  - `[medium]` `[patch]` Blind: herança pela fase de origem errada com duas origens — a fase posterior agora prevalece, em qualquer ordem.
  - `[medium]` `[patch]` Blind: fontes podem repetir clube — FromOutcome salta quem já entrou.
  - `[medium]` `[defer]` Blind: cobertura de ranking/estadual ignora saltos — depende de resultados.
  - `[medium]` `[defer]` Blind: falha de resolução é silenciosa — mesma tolerância da 3.1.
  - `[medium]` `[defer]` Blind: UF e região pouco validadas em origens dinâmicas.
  - `[low]` `[reject]` Blind: ordenação entre grupos fixa em Rust — configurar exige campo novo.
  - `[low]` `[reject]` Blind: documentação de campanha da chave — campanha é a ordem de entrada.
  - `[low]` `[reject]` Blind: última fase define o campeão — convenção; exige campo novo no pack.
  - `[low]` `[reject]` Blind: confronto direto só da fase atual na herança — apply só recebe o emissor interno.
  - `[medium]` `[defer]` Blind: SCHEMA_VERSION sem incremento.
  - `[low]` `[patch]` Blind: recusas novas sem teste — casos adicionados.
  - `[low]` `[reject]` Blind: trabalho alheio misturado — usuário autorizou subir junto.
  - `[low]` `[reject]` Blind: divergências spec × código — correção seria editar o spec.
  - `[low]` `[reject]` Blind: classificar e classificar_fase validam coisas diferentes — definição já validada no pack e no apply.
  - `[low]` `[reject]` Blind: erros da View pouco específicos — telas são do Epic 8.
  - `[medium]` `[patch]` Edge: Fixed/FromOutcome repete clube — salto de quem já entrou.
  - `[medium]` `[defer]` Edge: ranking consumido por exclusão fica curto.
  - `[medium]` `[defer]` Edge: vagas estaduais sobrepostas ficam curtas.
  - `[low]` `[reject]` Edge: limite de slots pela maior fase rejeita casos viáveis — incomum.
  - `[low]` `[reject]` Edge: exclusão com fontes internas e ranking posterior — formato incomum.
  - `[low]` `[reject]` Edge: excluir competição sem fases — competição sem fases não é disputada.
  - `[medium]` `[defer]` Edge: teto por UF em entradas dinâmicas.
  - `[medium]` `[patch]` Edge: herdado.extend sobrescreve pela fase errada — corrigido.
  - `[low]` `[reject]` Edge: pack enorme monta grafo antes dos limites — arquivo já limitado em tamanho.
  - `[medium]` `[defer]` Edge: validate não garante toda vaga — mesmo item da fase silenciosa.
  - `[medium]` `[patch]` Gap: origem eliminatória sem teste — chave encerrada e incompleta.
  - `[medium]` `[patch]` Gap: classificação multi-fase e exclusão sem teste.
  - `[medium]` `[patch]` Gap: ordem entre grupos sem asserção.
  - `[medium]` `[patch]` Gap: recusas de AbrirFase com grupos ruins sem teste.
  - `[medium]` `[patch]` Gap: agrupamento regional ponta a ponta sem teste.
  - `[medium]` `[patch]` Gap: herança em duas fases sem teste.
  - `[low]` `[patch]` Gap: recusas do validador sem teste — validate_refuses_each_bad_origin.
  - `[medium]` `[defer]` Gap: fase validada pode nunca abrir.
  - `[medium]` `[defer]` Gap: check_teto não soma entradas dinâmicas.
  - `[low]` `[reject]` Intent: sem modo Conference próprio — CrossGroup atende ao 'ou' da matriz.
  - `[low]` `[reject]` Intent: nova fase de grupos não preserva posições — exprimível com ligas separadas por posição.
  - `[medium]` `[defer]` Intent: vagas órfãs só em parte barradas.
  - `[low]` `[reject]` Intent: sem entradas entre temporadas — Story 3.5.
  - `[false]` `[reject]` Intent: ordem topológica implícita — DAG validado e abertura determinística.
  - `[low]` `[reject]` Intent: taxonomia de erros estreita — ciclo e origem ausente usam as variantes pedidas.
  - `[low]` `[reject]` Intent: 96 clubes não passam pelo ciclo completo — linha 1 coberta no core e encadeamento no engine.
  - `[medium]` `[patch]` Intent: regionalização sob teto sem teste — coberta.
  - `[medium]` `[patch]` Intent: origem eliminatória sem teste — coberta.
  - `[low]` `[reject]` Intent: mensagem de ciclo não testada na CLI — mesma formatação do erro órfão.
  - `[low]` `[reject]` Intent: nenhum dado distribuído usa as fases — Story 3.7.

## Design Notes

O distribuidor regional ordena clubes por `(regiao, estado, rank_cbf, ClubId)` e usa `SystemTag::Sorteio` com busca determinística restrita por `max_per_state` para garantir preenchimento sem deadlocks em 16×6. O validador executa Kahn/DFS sobre `BTreeMap` para reportar o caminho exato do ciclo.

```rust
pub enum EntrySource {
    Fixed(Vec<u32>),
    FromOutcome { comp_id: String, stage_idx: u8, from_rank: u16, to_rank: u16 },
    StateQualifiers { state: String, slots: u16 },
    CbfRanking { from_rank: u16, count: u16, exclude_comp: Option<String> },
}
```

## Verification

**Commands:**
- `cargo test -p uaifoot-core competitions::groups` -- expected: testes de grupos regionalizados, cruzamentos e `EntrySource` passam
- `cargo test -p uaifoot-pack validate` -- expected: packs com ciclos ou vagas órfãs falham indicando competição e vaga

## Auto Run Result

Status: done

**Resumo:** fase de grupos (regional ou sorteada, teto por UF, jogos cruzados), fases encadeadas com pontos zerados ou herdados, entradas `FromOutcome`, `StateQualifiers`, `CbfRanking` e `Combined`, validação de DAG e vagas no pack e Views por grupo.

**Arquivos principais:**
- `crates/rules/src/competition.rs` — `StageDef::Groups`, `EntrySource` e restrições.
- `crates/core/src/competitions/groups.rs` (+ testes) — formação, rodadas e resolução de entradas.
- `crates/core/src/{apply,command,lib,world}.rs`, `competitions/{mod,league,knockout}.rs`, `entities/club.rs` — ciclo e estado.
- `crates/pack/src/validate/entries.rs`, `error.rs`, `validate.rs` — `CycleDetected` e `UnresolvedSlot`.
- `crates/engine/src/views/competitions.rs` — `group_tables_view`.
- `crates/save`, `tests/golden*` — `FORMAT_VERSION` 16 e golden v16.

**Revisão:** patches — 2 correções medium (repetição de clube entre fontes; herança pela fase posterior) e testes. Adiados: 2 itens (ver `deferred`). Rejeitados: ver Review Triage Log.

**Revisão de acompanhamento recomendada:** sim. Risco não verificado: a vaga repassada em `FromOutcome` pode ir além de `to_rank`, e essa regra entrou como patch sem revisão independente.

**Verificação:** `cargo fmt --check` ok; clippy `-D warnings` sem avisos; `cargo test --workspace` 328 passaram; `competitions::groups` 11 passaram; `uaifoot-pack validate` 4 passaram; `cargo deny check` ok.

**Riscos residuais:** Windows e WASM não executados localmente; `data/sample` sem grupos (Story 3.7).

**Nota de commit:** por decisão do usuário, o mesmo commit leva trabalho paralelo que não faz parte desta story e não foi revisado aqui (`crates/data-builder`, `README.md`, `Cargo.lock`, assets PNG no pack).
