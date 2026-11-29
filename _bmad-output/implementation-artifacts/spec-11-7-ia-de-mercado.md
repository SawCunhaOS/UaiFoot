---
title: "Story 11.7: IA de mercado"
type: 'feature'
created: '2026-11-29'
status: 'ready-for-dev'
route: 'dispatch'
review_loop_iteration: 0
context:
  - '{project-root}/_bmad-output/implementation-artifacts/epic-11-context.md'
---

<frozen-after-approval reason="human-owned intent — do not modify unless human renegotiates">

## Intent

**Problem:** Sem uma IA de mercado ativa para os clubes não controlados pelo usuário, os elencos ficam estáticos entre temporadas e não há compradores nem vendedores naturais para movimentar transferências e renovações.

**Approach:** Implementar `crates/core/src/market/ai_market.rs` executando na etapa `Market` via `par_map_sorted`, gerando intenções imutáveis por clube e resolvendo conflitos em sequência por `order_key` dentro de `apply.rs`, substituindo vendas forçadas simplificadas do `0.2`.

## Boundaries & Constraints

**Always:** Ler `&World` em `System: Sync`, usar `par_map_sorted` (`crates/core/src/parallel.rs`), derivar RNG por clube via `SeedTree::stream` com `SystemTag::MercadoIa`, ordenar comandos por `order_key = (etapa, tipo, id_entidade, SystemTag, idx_emissao_local)`, pular clubes com `Coach.controle == Usuario`, usar apenas inteiros/pontos-base (`0..10_000`) e `BTreeMap`/`Vec`.

**Never:** Mutar `World` durante fase paralela, usar `HashMap`/`HashSet`/floats/I/O, enviar propostas acima do orçamento/teto salarial ou deixar clube da IA abaixo do elenco mínimo por posição sem reposição.

## I/O & Edge-Case Matrix

| Scenario | Input / State | Expected Output / Behavior | Error Handling |
|----------|--------------|---------------------------|----------------|
| Avaliação paralela de carências | Clube IA com déficit em `DEF` e orçamento positivo | Emite intenção de proposta/livre/renovação ordenada por `order_key` | N/A |
| Disputa pelo mesmo jogador | Dois clubes IA emitem proposta no mesmo dia | Conflito resolvido em `apply` pela ordem determinística de `order_key` | Segunda proposta rejeitada sem erro |
| Determinismo `1 × N` threads | Mesma seed rodando em `1` thread e `N` threads | Sequência de comandos, feed e hash final de `World` idênticos | Falha em `determinism.rs` se divergir |

</frozen-after-approval>

## Code Map

- `crates/core/src/market/ai_market.rs` -- avaliação de carências por posição, perfil etário, orçamento e geração de intenções
- `crates/core/src/market/mod.rs` -- orquestração da etapa `Market` integrando `ai_market` com janelas e negociações
- `crates/core/src/rng.rs` -- `SystemTag::MercadoIa` para derivação independente por `ClubId`
- `crates/core/src/parallel.rs` -- `par_map_sorted` mantendo resultado independente do número de threads
- `crates/core/src/apply.rs` -- resolução sequencial de conflitos de propostas/renovações por `order_key`
- `crates/core/src/living_world/finance.rs` -- substituição das vendas forçadas simplificadas do `0.2` pela lógica real de mercado
- `crates/core/src/events.rs` -- emissão de `GameEvent` para transferências e renovações da IA no feed
- `crates/rules/src/club_rules.rs` -- pesos de necessidade posicional, idade alvo e teto salarial da IA
- `tests/determinism.rs` -- teste comparando hash em `1` e `N` threads com `ai_market` ativo

## Tasks & Acceptance

**Execution:**
- [ ] `crates/rules/src/club_rules.rs` e `crates/core/src/rng.rs` -- adicionar parâmetros de avaliação da IA e `SystemTag::MercadoIa` -- evitar valores mágicos e acoplamento de RNG entre clubes
- [ ] `crates/core/src/market/ai_market.rs` -- implementar análise de carência (`GOL/DEF/MEI/ATA`), curva de idade, orçamento/teto e emissão de intenções de compra, empréstimo, livre e renovação -- mover o mercado de forma realista
- [ ] `crates/core/src/market/mod.rs` e `crates/core/src/apply.rs` -- conectar `par_map_sorted` na etapa `Market`, resolver conflitos por `order_key` e publicar eventos no feed -- garantir escrita única determinística
- [ ] `crates/core/src/living_world/finance.rs` -- aposentar vendas forçadas simplificadas do `0.2` encaminhando ativos à venda no mercado -- unificar fluxo financeiro
- [ ] `tests/determinism.rs` -- validar invariância do hash entre `1` thread, `N` threads e alvo sem `parallel` -- assegurar determinismo cross-platform

**Acceptance Criteria:**
- Given a etapa `Market` em execução, when roda em paralelo por clube da IA, then cada clube avalia carências por posição, idade do elenco e orçamento, emite intenções imutáveis e os conflitos são resolvidos em sequência por `order_key` em `apply`.
- Given transferências e renovações concluídas pela IA, when são aplicadas ao `World`, then geram eventos visíveis no feed e produzem hash idêntico em `1` e `N` threads.

## Implementation Notes

## Spec Change Log

## Review Triage Log

## Design Notes

Separar avaliação paralela (somente leitura de `&World` por `ClubId` usando RNG derivado da seed + dia + `ClubId`) da aplicação sequencial evita contenção e torna o resultado imune à ordem de agendamento das threads.

```rust
pub fn evaluate_club_market(
    world: &World,
    club_id: ClubId,
    rng: &mut SeedStream,
) -> Vec<Command> {
    if world.is_user_controlled(club_id) {
        return Vec::new();
    }
    // Avalia carências posicionais, renovações e orçamento em centavos
    Vec::new()
}
```

## Verification

**Commands:**
- `cargo test -p uaifoot-core market::ai_market` -- expected: testes unitários de carência, orçamento e conflito aprovados
- `cargo test --test determinism` -- expected: hash idêntico entre `1` e `N` threads e feature `parallel` desligada
- `cargo clippy --workspace --all-targets -- -D warnings` -- expected: zero violações de lints de determinismo
