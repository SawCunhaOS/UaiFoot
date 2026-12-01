---
title: "Story 19.1: Leilão de jogadores (core + IA + aba em Contratações)"
type: 'feature'
created: '2026-12-01'
status: 'ready-for-dev'
route: 'dispatch'
review_loop_iteration: 0
context:
  - '{project-root}/_bmad-output/implementation-artifacts/epic-19-context.md'
---

<frozen-after-approval reason="human-owned intent — do not modify unless human renegotiates">

## Intent

**Problem:** Parte do charme clássico do mercado do Brasfoot é disputar reforços em leilões rápidos com outros clubes; o UaiFoot já tem negociação completa (`Epic 11`), mas ainda não oferece a modalidade opcional de leilão.

**Approach:** Implementar `crates/core/src/market/auction.rs` (opcional via `AuctionRules` no `RuleSet` e flag nas opções do save), permitindo que clubes listem jogadores em leilão ou disputem jogadores livres de destaque por lances determinísticos com prazo em dias, exposto numa aba **Leilões** em `screens/contratacoes/`.

## Boundaries & Constraints

**Always:** Tornar o leilão 100% opcional (pode ser desligado no `RuleSet` ou nas opções do save); validar orçamento disponível do clube antes de aceitar lance (`Money(i64)`); resolver empates e lances da IA por `order_key` determinístico em `apply.rs`; exibir aviso na Caixa de entrada quando o usuário for superado ou vencer um leilão.

**Never:** Permitir lances acima do orçamento disponível ou com janela de transferências fechada; usar floats ou `HashMap`.

## I/O & Edge-Case Matrix

| Scenario | Input / State | Expected Output / Behavior | Error Handling |
|----------|--------------|---------------------------|----------------|
| Dar lance válido | `UserCommand::PlaceAuctionBid { auction_id, amount }` >= mínimo + incremento e dentro do orçamento | Registra lance líder, reserva valor no orçamento e notifica superação pela IA | `CommandError::InsufficientBudget` ou `BidTooLow` |
| Fim do prazo do leilão | `deadline` atingido | Maior lance vence, transfere o atleta (ou abre acerto salarial) e publica evento no feed | Sem lances encerra sem transferência |
| Leilão desabilitado | Flag `leiloes_ativos = false` | Nenhum leilão é aberto e a aba fica oculta/informativa | N/A |

</frozen-after-approval>

## Code Map

- `crates/rules/src/club_rules.rs` -- `AuctionRules` (habilitado, duração em dias, incremento mínimo em pontos-base)
- `crates/core/src/market/auction.rs` -- entidade `Auction`, lances da IA, fechamento e transferência
- `crates/engine/src/views/market.rs` e `app/ui/src/screens/contratacoes/` -- aba **Leilões** com lista ativa, lance rápido e `ConfirmDialog`

## Tasks & Acceptance

**Execution:**
- [ ] `crates/rules/src/club_rules.rs` e `crates/core/src/market/auction.rs` -- implementar ciclo completo de leilão (abertura, lances usuário/IA, fechamento e transferência) -- determinismo integral
- [ ] `crates/engine/src/views/market.rs` e `app/ui/src/screens/contratacoes/` -- adicionar aba **Leilões** e notificações na Caixa de entrada -- experiência em ≤ 2 cliques
- [ ] `crates/core/tests/` -- testar disputa usuário × IA, orçamento insuficiente, encerramento sem lance e opção desligada -- validar todos os casos de borda

**Acceptance Criteria:**
- Given leilões habilitados no `RuleSet`/save, when um leilão abre na janela, then usuário e IA podem disputar lances válidos e o maior lance no prazo vence a contratação de forma determinística.
- Given leilões desabilitados, when o mercado roda, then nenhum leilão é criado.

## Verification

**Commands:**
- `cargo test -p uaifoot-core -- market::auction` -- expected: todos os cenários de leilão passam

## Referência Visual do Protótipo (`Docs/prototipo-final-uaifoot.html`)
- Exibir cards de leilão com botão de incremento rápido de lance, líder atual, contagem regressiva em dias e notificação na Caixa de Entrada ao vencer o leilão.
