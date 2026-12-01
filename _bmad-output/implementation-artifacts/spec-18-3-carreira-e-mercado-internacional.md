---
title: "Story 18.3: Carreira internacional de técnico e mercado entre países ativos"
type: 'feature'
created: '2026-12-01'
status: 'ready-for-dev'
route: 'dispatch'
review_loop_iteration: 0
context:
  - '{project-root}/_bmad-output/implementation-artifacts/epic-18-context.md'
---

<frozen-after-approval reason="human-owned intent — do not modify unless human renegotiates">

## Intent

**Problem:** Mesmo com várias ligas ativas, o mundo só ganha vida internacional se o técnico puder receber propostas de outros países ativos e os clubes negociarem jogadores entre fronteiras.

**Approach:** Estender `Career` (`offers.rs`) e `Market` (`Epic 11`) para operar sobre todos os clubes cujos países estão em `World.active_nations`, ponderando reputação, licença, afinidade regional/idioma e limites de estrangeiros de cada competição.

## Boundaries & Constraints

**Always:** Respeitar a janela de transferências aberta do país comprador e o limite de estrangeiros da competição de destino; aplicar bônus de afinidade para técnicos do mesmo país/continente nas propostas; manter todas as negociações determinísticas via `order_key` e `SeedTree`.

**Never:** Permitir propostas de clubes de países inativos; burlar limite de estrangeiros ou saldo/orçamento em transferências internacionais.

## I/O & Edge-Case Matrix

| Scenario | Input / State | Expected Output / Behavior | Error Handling |
|----------|--------------|---------------------------|----------------|
| Técnico brasileiro com reputação alta | `BRA` e `POR` ativos; clube português demite técnico | Usuário qualifica e pode receber proposta de clube português pela Caixa de entrada | N/A |
| Transferência internacional | Clube espanhol faz proposta por jogador de clube brasileiro | Valida janela da Espanha e limite de estrangeiros; conclui transferência e registra no feed | Recusa tipada se janela fechada |

</frozen-after-approval>

## Code Map

- `crates/core/src/career/offers.rs` -- geração de propostas multi-país sobre `active_nations`
- `crates/core/src/market/` -- busca e negociação de jogadores entre países ativos respeitando janela e estrangeiros
- `app/ui/src/screens/{contratacoes, propostas, competicoes}/` -- filtro por país nas listas de mercado, clubes e competições

## Tasks & Acceptance

**Execution:**
- [ ] `crates/core/src/career/offers.rs` -- incluir clubes de todos os países ativos elegíveis por reputação/licença com bônus regional -- habilitar carreira internacional
- [ ] `crates/core/src/market/` -- permitir propostas da IA e do usuário entre países ativos respeitando janela do comprador e teto de estrangeiros -- mercado internacional real
- [ ] `app/ui/src/screens/` -- adicionar filtro de país em Contratações, Clubes e Competições -- navegação rápida em mundos multi-país

**Acceptance Criteria:**
- Given um save com múltiplos países ativos, when clubes estrangeiros buscam técnico ou reforços, then propostas e transferências internacionais ocorrem respeitando reputação, janela e limites de estrangeiros, visíveis no feed e nas telas.

## Verification

**Commands:**
- `cargo test -p uaifoot-core -- international_career_and_market` -- expected: propostas e transferências entre países ativos passam
