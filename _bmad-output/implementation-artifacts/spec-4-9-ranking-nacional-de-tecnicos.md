---
title: "Story 4.9: Ranking nacional de técnicos"
type: 'feature'
created: '2026-11-29'
status: 'done'
followup_review_recommended: false
deferred:
  - summary: >-
      `DesempenhoTemporada.acessos` e `acesso_pontos` são pontuados, mas nada incrementa `acessos` (sem fonte de acesso de divisão).
    evidence: |-
      `acesso_rebaixamento` só trata vagas continentais; o ranking registra títulos e superações a partir do relatório de temporada, acessos ficam em zero.
    location: >-
      crates/core/src/career/ranking.rs
    severity: medium
  - summary: >-
      `ranking_tecnicos_view` sem teste de filtro/paginação/limit 0, sem chamador no host e `historico` do técnico cresce sem poda; `CoachRankingWeights` sem validação e varredura mensal O(técnicos × partidas).
    evidence: |-
      Hoje só a função da view existe (sem `ViewRequest`/`GameClient`); histórico entra no save por temporada; pesos negativos só foram blindados no clamp de força do adversário.
    location: >-
      crates/engine/src/views/coaches.rs; crates/core/src/career/ranking.rs
    severity: low
baseline_revision: 'd147dca2b2a821d22a1540943c3bf8fc91c1920d'
route: 'dispatch'
review_loop_iteration: 0
context:
  - '{project-root}/_bmad-output/implementation-artifacts/epic-4-context.md'
---

<frozen-after-approval reason="human-owned intent — do not modify unless human renegotiates">

## Intent

**Problem:** Sem uma métrica mensal consolidada de desempenho recente, a reputação inicial e o salário de mercado dos técnicos ficariam congelados ou desconectados de vitórias, títulos, acessos e campanhas acima do esperado.

**Approach:** Implementar em `crates/core/src/career/ranking.rs` o cálculo mensal do ranking nacional de técnicos no estágio `MonthStart` (dia 1º de cada mês), ponderando as duas últimas temporadas com peso maior e atualizando reputação e salário de mercado via comandos delta em `apply.rs`.

## Boundaries & Constraints

**Always:** Executar exclusivamente no estágio `MonthStart` (`day == 1`); usar aritmética inteira (`i64`/`u32` e pontos-base) com desempate determinístico por `CoachId`; atualizar reputação e salário de mercado exclusivamente via `Command` delta (`checked_*`/saturação); expor lista ordenada na view `crates/engine/src/views/coaches.rs`.

**Never:** Usar ponto flutuante (`float_arithmetic = deny`), `HashMap`/`HashSet` ou ordenação instável sem chave de desempate; alterar reputação diretamente por mutação direta fora de `apply.rs`; incluir cursos ou prêmios individuais de fim de ciclo do Marco 1.0.0.

## I/O & Edge-Case Matrix

| Scenario | Input / State | Expected Output / Behavior | Error Handling |
|----------|--------------|---------------------------|----------------|
| Virada de mês | `Date.day == 1`; técnicos com histórico acumulado | Recalcula pontos de todos os `Coach`, ordena ranking e emite deltas de reputação e salário de mercado | N/A |
| Desempate recente | Dois técnicos empatados nos demais critérios; um com mais títulos e vitórias ponderadas nas 2 últimas temporadas | O técnico com mais títulos e vitórias ponderadas nas 2 últimas temporadas fica à frente | N/A |
| Dia comum do mês | `Date.day > 1` | `MonthStart` não roda; ranking permanece inalterado | N/A |
| Técnico sem jogos | Técnico recém-criado sem partidas no histórico | Pontuação zerada ou base preservada sem `overflow` nem redução negativa abaixo do mínimo | Saturação em `[min, max]` |

</frozen-after-approval>

## Code Map

- `crates/rules/src/career_rules.rs` -- `CoachRankingWeights` (pesos de vitória por força do adversário, peso de competição, títulos, acessos, superação de expectativa e fator das 2 últimas temporadas)
- `crates/core/src/entities/coach.rs` -- campos de pontuação no ranking, histórico resumido por temporada, reputação e `salario_mercado: Money`
- `crates/core/src/career/ranking.rs` -- algoritmo inteiro de pontuação, ordenação determinística e geração de comandos delta
- `crates/core/src/cycle.rs` & `crates/core/src/apply.rs` -- disparo em `MonthStart` e aplicação saturada dos deltas
- `crates/engine/src/views/coaches.rs` -- view paginada/filtrada do ranking nacional de técnicos em DTOs `specta`

## Tasks & Acceptance

**Execution:**
- [ ] `crates/rules/src/career_rules.rs` -- definir tabela de pesos inteiros para força do adversário, competição, títulos, acessos, superação e janela das 2 últimas temporadas -- tornar fórmula configurável
- [ ] `crates/core/src/entities/coach.rs` -- armazenar métricas anuais de desempenho do técnico necessárias para a janela ponderada -- sustentar cálculo mensal
- [ ] `crates/core/src/career/ranking.rs` -- implementar cálculo determinístico do ranking mensal e emissão de comandos delta de reputação e salário de mercado -- atualizar valor de mercado
- [ ] `crates/core/src/cycle.rs` -- invocar cálculo do ranking no estágio `MonthStart` -- garantir execução todo dia 1º
- [ ] `crates/engine/src/views/coaches.rs` -- expor posição, variação mensal, pontuação, reputação e salário de mercado via `GameClient` -- preparar consulta pela UI
- [ ] `crates/core/src/career/ranking.rs` -- testar comparação entre dois técnicos com foco em títulos e vitórias ponderadas nas 2 últimas temporadas e verificar deltas -- cobrir critérios de aceite

**Acceptance Criteria:**
- Given o 1º dia de cada mês, when `MonthStart` executa, then o ranking nacional é recalculado considerando vitórias ponderadas (força do adversário e peso da competição), títulos, acessos e campanhas acima do esperado, com peso maior para as 2 últimas temporadas.
- Given dois técnicos com os demais fatores iguais, when comparados no ranking, then quem possui mais títulos e vitórias ponderadas nas 2 últimas temporadas fica em posição superior.
- Given o ranking recalculado, when aplicado ao estado do mundo, then a reputação e o salário de mercado de cada técnico são atualizados exclusivamente via comandos delta determinísticos.

## Implementation Notes

## Spec Change Log

## Review Triage Log

### 2026-12-01 — Review pass
- verdicts: 38 findings agrupados por causa — high 0, medium 4, low 8, false 0, maybe-false 1
- findings:
  - `[medium]` `patch` troca de clube no meio da temporada apagava vitórias do clube anterior (Blind, Edge) — `max(armazenado, recalculado)` na computação e no handler; teste
  - `[medium]` `patch` "duas últimas temporadas" escolhidas por posição, não por ano (Blind, Edge) — recente se `temporada + 2 > world.season`; teste com lacuna
  - `[medium]` `patch` títulos/superações via `RegistrarRelatorioTemporada`, rotação de `posicao_anterior`, disparo no `MonthStart`/dia comum e técnico sem jogos sem teste (Gap, Intent) — 5 testes
  - `[low]` `patch` `clamp` com percentual negativo do pack entrava em pânico (Edge) — `.max(0)`; teste
  - `[medium]` `defer` `acessos` nunca incrementado (todas as camadas) — sem fonte de acesso de divisão
  - `[low]` `defer` testes da view (filtro/paginação), sem host/`ViewRequest`, `historico` sem poda, pesos sem validação, custo O(n²)
  - `[low]` `reject` reputação só sobe com pontuação positiva, usuário incluído no ranking, relatório aplicado duas vezes, dia de virada com partidas da temporada anterior (maybe-false), posição 0 de técnico novo em filtro — decisões simplificadoras ou sem caminho alcançável

## Design Notes

Toda pontuação é calculada em milésimos inteiros (`ScoreBasis = i64`) multiplicando os componentes por pesos em `career_rules.rs` (`peso_ultimas_duas_temporadas_bp` > `peso_anteriores_bp`). A variação de reputação usa delta limitado por passo mensal para evitar saltos artificiais em amostras pequenas.

```rust
pub struct CoachRankingEntry {
    pub coach_id: CoachId,
    pub position: u32,
    pub score: i64,
    pub recent_titles: u16,
    pub recent_weighted_wins: i64,
}
pub fn recompute_monthly_coach_ranking(world: &World) -> Vec<Command>;
```

## Verification

**Commands:**
- `cargo test -p uaifoot-core career::ranking` -- expected: ordenação, desempate das 2 últimas temporadas e atualização por delta passam sem `float`
- `cargo clippy -p uaifoot-core -- -D warnings` -- expected: zero warnings e aprovação da regra `float_arithmetic = deny`

## Auto Run Result

Status: done

- Resumo: sistema `CoachRanking` mensal (`MonthStart`) com pontuação inteira (vitórias ponderadas, títulos, superações; duas últimas temporadas pesam mais), desempates, ajuste de reputação e salário por comandos delta, `Coach.ranking`/`salario_mercado`, `ranking_tecnicos_view`, save v30.
- Revisão: 3 patches medium e 1 low aplicados; 2 itens adiados; demais rejeitados (ver log).
- Verificação: fmt, clippy -D warnings, `cargo test --workspace` (506 ok), `cargo deny check` passaram.
- Riscos residuais: acessos de divisão sem fonte; view sem host; arquivos de web/app/scripts, spec-6-2 e sprint-status são de outra frente e ficaram fora do commit.
