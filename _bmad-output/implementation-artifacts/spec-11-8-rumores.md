---
title: "Story 11.8: Rumores"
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

**Problem:** Sem rumores que antecedam propostas e sondagens, o feed só registra transferências já concluídas, perdendo antecipação, leitura de mercado e imprevisibilidade durante as janelas.

**Approach:** Gerar rumores determinísticos em `crates/core/src/market/` no início de negociações da IA e sondagens usando probabilidades configuráveis no `RuleSet` (`club_rules.rs`), publicando `GameEvent` no feed sem vazar desfecho futuro e com fração controlada que esfria sem se confirmar.

## Boundaries & Constraints

**Always:** Parametrizar probabilidades em `crates/rules/src/club_rules.rs` em pontos-base (`0..10_000`), usar `SeedTree::stream` com `SystemTag` dedicada, emitir `GameEvent` com IDs e inteiros no passado (ex.: sondagem/interesse noticiado), manter histórico paginado no feed e texto `pt-BR` coloquial sem regionalismos na camada de apresentação.

**Never:** Criar rumor usando `float`, simular falhas aleatórias fora de `SeedTree`, duplicar rumor ativo para o mesmo par `(ClubId, PlayerId)` na mesma janela ou alterar `SimState` sem atualizar `format_version` e `tests/golden_save.rs`.

## I/O & Edge-Case Matrix

| Scenario | Input / State | Expected Output / Behavior | Error Handling |
|----------|--------------|---------------------------|----------------|
| Negociação IA com sorteio positivo | IA inicia sondagem/proposta dentro da taxa `rumor_chance_bps` | Publica `GameEvent` de rumor no feed antes da conclusão | N/A |
| Rumor falso configurado | Sorteio cai na fração `rumor_unconfirmed_bps` (ex.: clube recua) | Rumor aparece no feed e depois esfria sem transferência concluída | N/A |
| Par duplicado no mesmo período | Novo estímulo para `(ClubId, PlayerId)` já com rumor recente | Cooldown impede spam repetido no feed | Ignorado silenciosamente |

</frozen-after-approval>

## Code Map

- `crates/rules/src/club_rules.rs` -- parâmetros `rumor_chance_bps`, `rumor_unconfirmed_bps` e janela de cooldown em dias
- `crates/core/src/market/ai_market.rs` -- emissão de rumores e sondagens sem fechamento imediato no ciclo de IA
- `crates/core/src/market/club_negotiation.rs` -- disparo opcional de rumor em sondagens e propostas entre clubes
- `crates/core/src/events.rs` -- variantes `GameEventKind::RumorTransferencia` e `GameEventKind::RumorEsfriou`
- `crates/core/src/world.rs` -- registro compacto de rumores ativos/cooldown se persistido em `SimState`
- `crates/engine/src/views/feed.rs` -- formatação de itens de rumor no feed e filtros
- `crates/save/src/format.rs` e `tests/golden_save.rs` -- atualização de `format_version` se `SimState` receber novo campo
- `app/ui/src/i18n/pt-BR/` -- templates variados de manchetes de rumor via `textRng.ts`

## Tasks & Acceptance

**Execution:**
- [ ] `crates/rules/src/club_rules.rs` -- adicionar probabilidades de rumor e taxa de não confirmação em pontos-base -- permitir calibração sem código
- [ ] `crates/core/src/events.rs` e `crates/core/src/market/ai_market.rs` -- emitir eventos de rumor ao iniciar negociações e criar sondagens que esfriam -- dar vida e incerteza ao feed
- [ ] `crates/core/src/market/club_negotiation.rs` -- aplicar regra de rumor com cooldown em negociações envolvendo clubes ativos -- evitar repetição no feed
- [ ] `crates/engine/src/views/feed.rs` e `app/ui/src/i18n/pt-BR/` -- expor rumores com texto `pt-BR` coloquial e links para clube/jogador -- integrar UI de notícias
- [ ] `crates/core/src/market/` e `tests/golden_save.rs` -- testar distribuição aproximada de rumores não confirmados e compatibilidade de save -- validar regra e serialização

**Acceptance Criteria:**
- Given uma negociação da IA ou uma sondagem iniciada, when a etapa `Market` é processada, then parte delas gera rumor prévio no feed conforme probabilidade configurada no `RuleSet`.
- Given um conjunto de rumores publicados ao longo da janela, when as negociações avançam, then parte configurável dos rumores não se confirma em contratação mantendo consistência determinística.

## Implementation Notes

## Spec Change Log

## Review Triage Log

## Design Notes

As sondagens não confirmadas rodam sob a mesma `SystemTag` determinística e usam cooldown por `(ClubId, PlayerId)` para manter o feed limpo e crível, sem armazenar strings no core.

```rust
pub struct MarketRumorRules {
    pub rumor_on_negotiation_bps: u16,
    pub unconfirmed_probe_bps: u16,
    pub cooldown_days: u16,
}
```

## Verification

**Commands:**
- `cargo test -p uaifoot-core market::rumors` -- expected: testes de taxa de geração, cooldown e rumores não confirmados aprovados
- `cargo test --test golden_save` -- expected: save atualizado e round-trip `postcard + lz4` aprovado
- `cargo test -p uaifoot-engine views::feed` -- expected: feed exibe rumores com entidades válidas
