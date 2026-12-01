---
title: "Story 3.6: Ranking CBF"
type: 'feature'
created: '2026-11-29'
status: 'done'
followup_review_recommended: true
deferred:
  - summary: >-
      Tabelas de pontos curtas deixam posições e degraus sem pontuação, inclusive o campeão.
    evidence: |-
      A tabela de exemplo tem 20 posições (Série C terá 24 a 28) e degraus até 9; faltante vale 0 sem aviso. Tratar ao declarar cbf na Story 3.7.
    location: >-
      data/sample/regras/padrao.ron
    severity: medium
  - summary: >-
      A ordem nova do ranking pode tornar a alocação de datas impossível em temporadas futuras.
    evidence: |-
      O validate aloca só com o ranking do ano-base; falha em jogo deixa fases sem abrir em silêncio (Stories 3.7/3.9).
    location: >-
      crates/core/src/competitions/calendar.rs
    severity: medium
baseline_revision: '199b0cd94b13e7b2f37531e9a9828f3bb84baf4c'
route: 'dispatch'
review_loop_iteration: 0
context:
  - '{project-root}/_bmad-output/implementation-artifacts/epic-3-context.md'
---

<frozen-after-approval reason="human-owned intent — do not modify unless human renegotiates">

## Intent

**Problem:** Copa do Brasil e Série D dependem do Ranking CBF atualizado a cada temporada para definir classificados, isenções e potes. Sem recalcular o ranking na virada a partir da fórmula configurada e do ano-base do pack, o critério de entrada congelaria no estado inicial.

**Approach:** Modelar os pesos e pontuações por competição/colocação em `crates/rules/src/career_rules.rs`, implementar o cálculo determinístico em `crates/core/src/competitions/cbf_ranking.rs` dentro da etapa `Virada` e conectar as vagas `EntrySource::CbfRanking` à nova tabela no `World`.

## Boundaries & Constraints

**Always:** Executar o recálculo exatamente na posição `acesso/rebaixamento → Ranking CBF` da `Virada`; usar exclusivamente aritmética inteira e ordenação determinística de desempate; ler a fórmula e os dados do ano-base a partir do pack/`World` embutido; atualizar entradas `CbfRanking` para a temporada seguinte.

**Never:** Hardcodar pontuações fixas da CBF fora dos dados do pack/`RuleSet`; usar floats ou `HashMap` no cálculo; alterar dados oficiais da CBF dentro do código ou versionar dados reais no Git.


**Decision (Fórmula do Ranking CBF):** Adotar no `RuleSet` janela ponderada de 5 temporadas (`pesos [5, 4, 3, 2, 1]`) somando pontos por colocação nas Séries A–D e fase alcançada na Copa do Brasil sobre a base 2027.

## I/O & Edge-Case Matrix

| Scenario | Input / State | Expected Output / Behavior | Error Handling |
|----------|--------------|---------------------------|----------------|
| Virada após temporada simulada | Ano-base do pack + resultados finais das Séries A–D e Copa do Brasil | Recalcula pontos inteiros por clube, grava ranking no `World` e ordena por `(pontos desc, ClubId asc)` | N/A |
| Seleção de entradas `CbfRanking` | Copa do Brasil (28 piores na 1ª fase) e Série D via `EntrySource::CbfRanking` | Preenche exatamente as vagas da nova temporada usando o ranking recém-atualizado | N/A |
| Regra de pontuação ausente no pack | `RuleSet` sem tabela de pontos ou pesos de janela inválidos | Falha na validação do pack sem iniciar o jogo ou mutar estado | `PackError::InvalidRankingRules` / `pack.invalid_ranking_rules` |

</frozen-after-approval>


## Code Map

- `crates/rules/src/career_rules.rs` -- tipos `CbfRankingRules`, pesos por janela e tabela de pontos por divisão/fase
- `crates/core/src/competitions/cbf_ranking.rs` -- atualização da janela histórica de pontos por clube e ordenação determinística
- `crates/core/src/competitions/season_rollover.rs` -- chamada do passo Ranking CBF logo após acesso/rebaixamento na `Virada`
- `crates/core/src/competitions/groups.rs` -- consumo do ranking gravado no `World` por `EntrySource::CbfRanking`
- `crates/engine/src/views/competitions.rs` -- DTO de visualização do Ranking CBF nacional atualizado

## Tasks & Acceptance

**Execution:**
- [x] `crates/rules/src/career_rules.rs` -- definir `CbfRankingRules` (`window_weights`, `division_points`, `cup_stage_points`) em `serde` -- manter fórmula inteiramente em dados
- [x] `crates/core/src/competitions/cbf_ranking.rs` -- implementar histórico deslizante de pontos por clube e emissão de `Command` para gravar o ranking no `World` -- garantir escrita única e zero float
- [x] `crates/core/src/competitions/season_rollover.rs` -- encadear recálculo na `Virada` antes da instanciação das novas `CompetitionDef` -- alimentar `CbfRanking` da Copa do Brasil e Série D
- [x] `crates/core/src/competitions/cbf_ranking.rs` -- adicionar testes unitários cobrindo ano-base, avanço de 5 temporadas e ordenação de vagas -- validar matriz I/O

**Acceptance Criteria:**
- Given a pontuação do ano-base no pack e a fórmula do ranking definida em dados, when a `Virada` é executada ao fim da temporada, then o Ranking CBF é recalculado deterministicamente e gravado no `World`.
- Given competições da temporada seguinte com `EntrySource::CbfRanking` (como os 28 piores clubes da Copa do Brasil na 1ª fase e vagas da Série D), when suas entradas são resolvidas, then os participantes refletem o ranking recém-atualizado.

## Implementation Notes

- Fórmula em `RegrasCarreira.ranking_cbf` (`CbfRankingRules { window_weights, division_points, cup_stage_points }`); origens e janela por clube em `Calendario.cbf` (`CbfRankingSetup { regras, ligas, copa, pontos }`), pois o `RuleSet` não referencia competições.
- Empate: `(pontos desc, ClubId asc)`, conforme a matriz congelada. O desempate por colocação de divisão citado em Design Notes não foi implementado.
- `cup_stage_points` é indexado pelo degrau alcançado (cada fase de pontos ou rodada eliminatória conta um; campeão um acima). Colocação além da tabela da divisão não pontua.
- `SetSeasonParticipants` passou a ser emitido em `NovasCompetitionDef`, depois do ranking, para as vagas lerem o ranking novo.
- Pack com `virada` e entradas `CbfRanking` agendadas sem `Calendario.cbf` é recusado.
- `SCHEMA_VERSION` 12, `FORMAT_VERSION` 19 (dourado `save-v19`). `data/sample` ganhou só a fórmula provisória; o `cbf` do calendário fica para a Story 3.7.

## Spec Change Log

## Review Triage Log

### 2026-12-01 — Review pass
- verdicts: 35 findings — high 0, medium 19, low 14, false 2, maybe-false 0
- findings:
  - `[medium]` `[patch]` Blind: competição fora do calendário valida e nunca pontua — exigido formato agendado.
  - `[low]` `[patch]` Blind: apelido de série burla 'pontuada duas vezes' — comparação por serie_id.
  - `[medium]` `[patch]` Blind: liga ou copa sem fases valida — exigida ao menos uma fase.
  - `[medium]` `[defer]` Blind: degraus da copa sem cobertura, campeão pode pontuar 0.
  - `[medium]` `[defer]` Blind: tabelas de divisão com 20 posições.
  - `[low]` `[reject]` Blind: ordem do ano-base não conferida com os pontos — dado do autor.
  - `[low]` `[reject]` Blind: desempate das Design Notes — seguida a matriz congelada; corrigir seria editar o spec.
  - `[low]` `[reject]` Blind: apply aceita ranking arbitrário — emissor único e interno.
  - `[medium]` `[defer]` Blind: alocação de datas com ranking novo não coberta.
  - `[medium]` `[patch]` Blind: matriz pouco testada — casos adicionados.
  - `[medium]` `[patch]` Blind: View quase sem teste — teste de engine novo.
  - `[low]` `[patch]` Edge: série referida por dois ids — corrigido.
  - `[low]` `[reject]` Edge: fase conferida só em parte dos formatos — o patch passou a olhar todos os formatos agendados.
  - `[medium]` `[patch]` Edge: competição fora do calendário — corrigido.
  - `[medium]` `[defer]` Edge: degraus sem tabela.
  - `[low]` `[reject]` Edge: clube com 0 pontos entra no ranking — inofensivo.
  - `[medium]` `[patch]` Gap: fase Some e duas divisões sem teste.
  - `[medium]` `[patch]` Gap: degraus em copa multifase sem teste.
  - `[medium]` `[patch]` Gap: clubes sem pontos e novos pontuadores sem teste.
  - `[medium]` `[patch]` Gap: cbf_ranking_view sem teste.
  - `[low]` `[patch]` Gap: recusas do pack sem teste.
  - `[medium]` `[patch]` Gap: competição não agendada nunca pontua — corrigido.
  - `[medium]` `[defer]` Gap: ranking maior alarga conjuntos do alocador.
  - `[low]` `[reject]` Gap: Design Notes desatualizadas — correção seria editar o spec.
  - `[low]` `[reject]` Intent: data/sample sem cbf — Story 3.7.
  - `[medium]` `[patch]` Intent: entrada em fase da temporada não testada — adicionada.
  - `[low]` `[reject]` Intent: exclude_comp exclui o campo da temporada que termina — regra da 3.5.
  - `[medium]` `[patch]` Intent: só uma divisão exercitada — coberto.
  - `[medium]` `[patch]` Intent: validação permissiva para fontes não agendadas — corrigido.
  - `[low]` `[patch]` Intent: duplicata por string crua — corrigido.
  - `[false]` `[reject]` Intent: nada amarra os pontos a 2027 — o ano-base é dado do pack.
  - `[low]` `[reject]` Intent: passo AcessoRebaixamento emite menos — ordem pedida mantida.
  - `[medium]` `[defer]` Intent: alocação de datas após mudança de ordem.
  - `[false]` `[reject]` Intent: View além do intent — consta no Code Map e é só leitura.
  - `[low]` `[reject]` Intent: desempate das Design Notes não implementado — a matriz congelada prevalece.

## Design Notes

Cada clube mantém no `World` um vetor fixo de pontos anuais brutos das últimas `N` temporadas iniciando pelo ano-base do pack. Na `Virada`, o cálculo inteiro multiplica cada temporada pelo peso configurado e resolve empates por última colocação de divisão seguida de `ClubId` crescente.

```rust
pub struct CbfRankingRules {
    pub window_weights: Vec<u16>,
    pub league_points_by_tier: BTreeMap<u8, Vec<u32>>,
    pub cup_points_by_stage: BTreeMap<u8, u32>,
}
```

## Verification

**Commands:**
- `cargo test -p uaifoot-core competitions::cbf_ranking` -- expected: recálculo por pesos e preenchimento de vagas `CbfRanking` passam
- `cargo test -p uaifoot-core competitions::season_rollover` -- expected: ordem fixa da `Virada` atualiza ranking antes das novas entradas

## Auto Run Result

Status: done

**Resumo:** Ranking CBF calculado na virada a partir de dados do pack (janela ponderada, pontos por divisão e por fase da copa), usado pelas entradas `CbfRanking` da temporada seguinte.

**Arquivos principais:**
- `crates/rules/src/{career_rules,competition}.rs` — fórmula e configuração.
- `crates/core/src/competitions/cbf_ranking.rs` (+ testes) — cálculo.
- `crates/core/src/competitions/season_rollover.rs`, `apply.rs`, `command.rs`, `world.rs` — passo da virada.
- `crates/pack/src/validate/ranking.rs` — `pack.invalid_ranking_rules`.
- `crates/engine/src/views/competitions.rs`, `tests/cbf_ranking.rs` — `cbf_ranking_view`.
- `data/sample`, `crates/save`, `tests/golden*` — `SCHEMA_VERSION` 12 e `FORMAT_VERSION` 19.

**Revisão:** patches medium (validação de fontes agendadas e com fases, testes) e low (apelido de série, recusas). Adiados: 2 itens (ver `deferred`). Rejeitados: ver Review Triage Log.

**Revisão de acompanhamento recomendada:** sim. Risco não verificado: as validações novas do pack entraram como patch.

**Verificação:** `cargo fmt --check` ok; clippy `-D warnings` sem avisos; `cargo test --workspace` 372 passaram; `cbf_ranking` 8 e `season_rollover` 13 passaram; `cargo deny check` ok.

**Riscos residuais:** Windows e WASM não executados localmente; `data/sample` não declara `cbf` (Story 3.7); packs de schema 11 e saves antigos são recusados; desempate segue a matriz (pontos, `ClubId`), diferente das Design Notes.
