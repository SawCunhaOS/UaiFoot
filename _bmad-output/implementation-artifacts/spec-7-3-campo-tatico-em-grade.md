---
title: "Story 7.3: Campo tático em grade"
type: 'feature'
created: '2026-11-29'
status: 'ready-for-dev'
route: 'dispatch'
review_loop_iteration: 0
context:
  - '{project-root}/_bmad-output/implementation-artifacts/epic-7-context.md'
---

<frozen-after-approval reason="human-owned intent — do not modify unless human renegotiates">

## Intent

**Problem:** O usuário precisa posicionar os 11 titulares em um campo em grade cuja dimensão vem do `RuleSet`, enxergando imediatamente a posição real da célula, a perda de familiaridade e impedimentos médicos ou disciplinares.

**Approach:** Implementar a resolução de posição e familiaridade na grade em `crates/core/src/tactics.rs` com `UserCommand::DefinirEscalacao`, projetar `TacticsView` em `crates/engine/src/views/tactics.rs` e construir `app/ui/src/components/TacticalGrid.tsx` com suporte completo a arrastar-e-soltar, clique origem→destino e navegação por setas + `Enter`.

## Boundaries & Constraints

**Always:** Ler as dimensões da grade e penalidades de familiaridade de `crates/rules/src/player_rules.rs` (natural `0%`, adaptado `~10%`, improvisado `~25%`); aplicar alterações apenas via `DefinirEscalacao` (AD-2) com pontos-base inteiros (AD-3); bloquear atletas suspensos ou lesionados com motivo claro e acessível; reutilizar `TacticalGrid.tsx` também nas substituições ao vivo (Story 7.8).

**Never:** Calcular familiaridade ou penalidade na UI; implementar posicionamento separado com/sem bola no marco 0.1; permitir soltar jogador indisponível em célula titular.

## I/O & Edge-Case Matrix

| Scenario | Input / State | Expected Output / Behavior | Error Handling |
|----------|--------------|---------------------------|----------------|
| Movimentação por drag ou teclado | Jogador apto movido para célula de `PD` sendo `MEI` natural | `DefinirEscalacao` atualiza célula; `TacticsView` retorna familiaridade e etiqueta `improvisado −25%` | N/A |
| Troca entre dois titulares | Origem célula A e destino célula B ocupada | Permuta ambos os titulares atomicamente no mesmo comando | N/A |
| Seleção por setas + Enter | Usuário navega na grade por teclado e confirma origem/destino | Alinha ao mesmo `DefinirEscalacao`, atualizando badge de posição real da célula | N/A |
| Atleta suspenso ou lesionado | Tentativa de arrastar/selecionar atleta indisponível para o campo | Bloqueia soltura no grid e exibe motivo exato (ex.: suspenso / lesionado N dias) | Bloqueio preventivo + feedback i18n |
| Célula fora dos limites da grade | Coordenada além da dimensão configurada no `RuleSet` | Core rejeita comando sem alterar escalação | `CoreError::InvalidGridCell` |

</frozen-after-approval>

## Code Map

- `crates/rules/src/player_rules.rs` -- dimensão configurável da grade tática e tabela de familiaridade
- `crates/core/src/tactics.rs` -- mapeamento célula → posição real (`GOL..CA`), cálculo inteiro de familiaridade e validação de disponibilidade
- `crates/core/src/{command.rs, apply.rs}` -- `UserCommand::DefinirEscalacao` e atualização determinística do time titular
- `crates/engine/src/views/tactics.rs` -- retorno da grade, células ocupadas, posição real e familiaridade por titular
- `app/ui/src/components/TacticalGrid.tsx` -- grade interativa (drag-and-drop, clique origem→destino, setas + `Enter`, bloqueio visual/ARIA)
- `app/ui/src/i18n/pt-BR/tactics.json` -- textos de familiaridade (`natural`, `adaptado`, `improvisado`) e motivos de bloqueio

## Tasks & Acceptance

**Execution:**
- [ ] `crates/core/src/{tactics.rs, command.rs, apply.rs}` -- mapear células do `RuleSet` para as 12 posições reais, calcular perda inteira (`0% / ~10% / ~25%`) e impedir titular suspenso ou lesionado -- garantir integridade tática no core
- [ ] `crates/engine/src/views/tactics.rs` -- expor células da grade, posição da célula e penalidade de familiaridade formatável -- alimentar `TacticalGrid.tsx`
- [ ] `app/ui/src/components/TacticalGrid.tsx` -- implementar arrastar-e-soltar, clique origem→destino, navegação por setas + `Enter` e indicador de bloqueio com motivo -- cumprir FR-16 e UX-DR25
- [ ] `crates/core/src/tactics.rs` e `app/ui/src/__tests__/TacticalGrid.test.tsx` -- testar permuta, familiaridade `−25%`, teclado e bloqueio de suspenso/lesionado -- validar matriz I/O

**Acceptance Criteria:**
- Given o campo em grade dimensionado pelo `RuleSet`, when o usuário arrasta um jogador ou escolhe origem e destino por clique ou setas + `Enter`, then a posição real da célula é aplicada via `DefinirEscalacao` e a View devolve a familiaridade correspondente (ex.: `"improvisado −25%"`).
- Given um atleta suspenso ou lesionado, when o usuário tenta posicioná-lo no campo, then a ação é bloqueada e o motivo exato é exibido.

## Implementation Notes

## Spec Change Log

## Review Triage Log

## Design Notes

Cada célula da grade traduz `(col, row)` para uma `PositionCode` segundo a matriz configurada no `RuleSet`, e `TacticalGrid.tsx` abstrai os três modos de entrada (pointer drag, clique duplo-passo e setas + `Enter`) sobre um único callback `onAssignSlot(source, target)`.

```rust
pub enum FamiliarityTier {
    Natural,      // 0% perda
    Adapted,      // ~10% perda
    Improvised,   // ~25% perda
}
```

## Verification

**Commands:**
- `cargo test -p uaifoot-core -p uaifoot-engine tactical_grid` -- expected: familiaridade, limites de célula e bloqueio de indisponíveis passam
- `pnpm --filter @uaifoot/ui test TacticalGrid` -- expected: drag, clique origem→destino e setas + `Enter` passam no Vitest
