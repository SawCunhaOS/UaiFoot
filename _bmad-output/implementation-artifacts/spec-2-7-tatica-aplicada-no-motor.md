---
title: "Story 2.7: Tática aplicada no motor"
type: 'feature'
created: '2026-11-29'
status: 'ready-for-dev'
route: 'dispatch'
review_loop_iteration: 0
context:
  - '{project-root}/_bmad-output/implementation-artifacts/epic-2-context.md'
---

<frozen-after-approval reason="human-owned intent — do not modify unless human renegotiates">

## Intent

**Problem:** O motor minuto a minuto precisa traduzir escolhas táticas do técnico — formação, postura, estilo, funções, instruções individuais e posicionamento na grade — em modificadores reais de força efetiva sem exigir microgerenciamento de planilha.

**Approach:** Modelar a grade tática e a tabela de encaixe entre formações como dados em `uaifoot-rules`, validar escalações e numeração única em `crates/core/src/tactics.rs` via `UserCommand`, e injetar os bônus de encaixe, postura, estilo e atributo Tática do técnico no cálculo de disputa do `match_sim`.

## Boundaries & Constraints

**Always:** Determinismo estrito AD-3 com inteiros em pontos-base (`0..10_000`), sem float, `HashMap` ou I/O em `uaifoot-core`; escrita única AD-2 via `Command`/`apply` antes do `MatchDay`; validação de inelegíveis e numeração única no clube; exposição via DTOs em `uaifoot-engine`.

**Never:** Aplicar insatisfação por troca de número de camisa (`0.3`), simular física de bola 2D ou permitir pânico ao receber `UserCommand` com jogador suspenso, lesionado ou camisa repetida.


**Decision (Grade tática):** Definir no `RuleSet` grade tática de `5` faixas laterais × `6` níveis de profundidade para o posicionamento dos jogadores de linha.

## I/O & Edge-Case Matrix

| Scenario | Input / State | Expected Output / Behavior | Error Handling |
|----------|--------------|---------------------------|----------------|
| Escalação válida | `UserCommand::DefinirEscalacao` com 11 elegíveis, células da grade, postura, estilo, funções e cobradores | Mapeia células para posições reais (lateral avançado vira `ALA`, volante recuado vira `ZAG`), calcula encaixe × Tática do técnico e grava tática | N/A |
| Autoescalação e rodízio | Pedido de escalação automática com titulares abaixo de 70% de condição | Seleciona melhor XI disponível por condição atual e retorna lista de sugestão de rodízio para titulares `< 70%` | N/A |
| Jogador inelegível ou camisa duplicada | Escalação contendo suspenso/lesionado ou `UserCommand` com número já usado no elenco | Comando rejeitado mantendo estado anterior intacto | `CoreError::PlayerIneligible` / `CoreError::DuplicateShirtNumber` |

</frozen-after-approval>


## Code Map

- `crates/rules/src/player_rules.rs` -- dimensões da grade, matriz de encaixe formação × formação e pesos de postura/estilo
- `crates/core/src/tactics.rs` -- `Escalacao`, `Formation`, `Posture`, `PlayStyle`, mapeamento célula→posição, autoescalação e rodízio
- `crates/core/src/command.rs` -- variantes `UserCommand::DefinirEscalacao` e `UserCommand::DefinirNumeracao`
- `crates/core/src/apply.rs` -- validação de elegibilidade e numeração única na aplicação de comandos
- `crates/core/src/match_sim/minute.rs` -- consumo de encaixe, postura, estilo, funções, instruções e atributo Tática do técnico
- `crates/engine/src/views/tactics.rs` -- DTO `TacticsView` com grade, XI, sugestões de rodízio e numeração

## Tasks & Acceptance

**Execution:**
- [ ] `crates/rules/src/player_rules.rs` -- definir dimensões da grade, formações do pack e matriz de encaixe em pontos-base -- manter balanceamento configurável em dados
- [ ] `crates/core/src/tactics.rs` -- implementar `Escalacao`, resolução de posição pela grade, encaixe ponderado pelo atributo Tática do técnico, autoescalação e sugestão de rodízio (`< 70%`) -- centralizar regras táticas sem duplicação
- [ ] `crates/core/src/command.rs` -- adicionar `DefinirEscalacao`, `DefinirNumeracao` e checagens em `apply.rs` -- garantir escrita única sem números repetidos nem inelegíveis
- [ ] `crates/core/src/match_sim/minute.rs` -- integrar modificadores de postura, estilo, funções, instruções individuais e cobradores -- refletir tática diretamente nas chances do motor
- [ ] `crates/engine/src/views/tactics.rs` -- projetar `TacticsView` para UI e CLI -- expor estado tático completo via DTO
- [ ] `crates/core/src/tactics.rs` -- escrever testes unitários cobrindo matriz I/O, encaixe e rejeição de erros -- validar determinismo e casos de borda

**Acceptance Criteria:**
- Given uma `Escalacao` com formação (`4-4-2`, `4-3-3`, `4-2-3-1`, `3-5-2`, `5-3-2`, `4-5-1` e variações do pack), postura, estilo, capitão, cobradores, função e instruções individuais, when `UserCommand::DefinirEscalacao` é enviado, then a célula na grade define a posição real e escalar suspenso ou lesionado devolve erro.
- Given duas formações em confronto, when o motor calcula a força efetiva, then aplica o encaixe do `RuleSet` amplificado pelo atributo Tática do técnico.
- Given um pedido de autoescalação e definição de numeração, when executados, then o melhor XI por condição é montado com sugestão de rodízio para titulares `< 70%` e sem números repetidos no clube.

## Implementation Notes

## Spec Change Log

## Review Triage Log

## Design Notes

A célula da grade (`col: 0..5`, `row: 0..6`) resolve a posição efetiva do atleta via tabela determinística do `RuleSet` antes de consultar a familiaridade da Story 2.1, enquanto a matriz de encaixe retorna um multiplicador em pontos-base escalado linearmente pelo atributo Tática (`1..20`) do `Coach`.

```rust
pub struct Escalacao {
    pub formation: FormationId,
    pub posture: Posture,
    pub styles: Vec<PlayStyle>,
    pub starters: Vec<GridSlotAssignment>,
    pub captain: PlayerId,
    pub takers: SetPieceTakers,
}
```

## Verification

**Commands:**
- `cargo test -p uaifoot-rules -p uaifoot-core tactics` -- expected: todos os testes de grade, encaixe, autoescalação, rodízio e validação de erros passam
- `cargo clippy --workspace --all-targets -- -D warnings` -- expected: zero warnings ou violações de lint
