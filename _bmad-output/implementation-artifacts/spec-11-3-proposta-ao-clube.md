---
title: "Story 11.3: Proposta ao clube"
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

**Problem:** Clubes ainda não conseguem enviar, receber ou responder propostas formais de compra, empréstimo ou troca respeitando orçamento e restrições disciplinares financeiras.

**Approach:** Criar a máquina de estados de negociação entre clubes em `crates/core/src/market/club_negotiation.rs` com validação de orçamento, `transfer ban` e prazo de resposta na Caixa (`InboxItem`), conectando envio e resposta via `UserCommand`.

## Boundaries & Constraints

**Always:** Escrita única em `apply.rs` ordenada por `order_key` (AD-2); determinismo com `SeedTree::stream(SystemTag::MercadoClubes, ...)` e `Money(i64)` / pontos-base `0..10_000` (AD-3); usar `TmpRef(n)` na criação de IDs; respeitar `transfer_ban_until` e autonomia/orçamento mínimo de `living_world/finance.rs`; pular política automática de IA quando `Coach.controle == Usuario`.

**Never:** Não fechar contrato pessoal nem mover o atleta antes da negociação com jogador/empresário (Story 11.4); não usar float no cálculo de parcelas ou revenda.

## I/O & Edge-Case Matrix

| Scenario | Input / State | Expected Output / Behavior | Error Handling |
|----------|--------------|---------------------------|----------------|
| Proposta de compra ou empréstimo | Usuário envia oferta com parcelas, % revenda e bônus dentro do orçamento | Oferta registrada; resposta (aceite/recusa/contraproposta) chega na Caixa em até N dias | N/A |
| Troca de atletas com volta | Oferta inclui atleta(s) do elenco + `Money` dentro das regras da janela | Valida elegibilidade de ambos os clubes e envia contraproposta/decisão | `CoreError::InvalidSwap` |
| Clube com `transfer ban` | Clube punido ou orçamento insuficiente tenta enviar proposta | Proposta recusada na submissão antes de entrar em fila | `CoreError::TransferBanActive` / `InsufficientTransferBudget` |
| Proposta recebida pela Caixa | Clube IA envia oferta por atleta do usuário | `InboxItem` criado com prazo e ações `Aceitar`, `Contrapropor`, `Recusar` | Expira por `politica_padrao` após prazo |

</frozen-after-approval>

## Code Map

- `crates/core/src/market/club_negotiation.rs` -- `ClubOffer`, `OfferKind` (compra, empréstimo com/sem opção, troca), avaliação determinística e prazos
- `crates/core/src/command.rs` -- `UserCommand::SubmitClubOffer` e `UserCommand::RespondClubOffer`
- `crates/core/src/apply.rs` -- validação contra orçamento, autonomia do técnico e `transfer_ban`, criação de `InboxItem` e resolução
- `crates/core/src/cycle.rs` -- processamento diário de propostas pendentes na etapa `Market`
- `crates/engine/src/views/{market.rs, inbox.rs}` -- DTOs de envio/resposta de proposta com `ConfirmDialog` e `InboxCard`
- `crates/engine/src/dto.rs` -- tipos `specta` para `OfferTermsDto` e ações na Caixa

## Tasks & Acceptance

**Execution:**
- [ ] `crates/core/src/market/club_negotiation.rs` -- modelar `ClubOffer` (compra, empréstimo com/sem opção, troca, parcelas, % revenda, bônus) e função pura de resposta da IA em até N dias -- estruturar negociação entre clubes
- [ ] `crates/core/src/command.rs` e `crates/core/src/apply.rs` -- validar orçamento disponível, autonomia do técnico e `transfer_ban`, gerando `InboxItem` de saída e chegada -- garantir integridade financeira
- [ ] `crates/core/src/inbox.rs` -- suportar `Aceitar`, `Contrapropor` e `Recusar` com expiração determinística por `Date` -- integrar fluxo completo na Caixa
- [ ] `crates/engine/src/views/{market.rs, inbox.rs}` -- expor DTOs e comandos de submissão e resposta de ofertas entre clubes -- preparar integração na UI
- [ ] `crates/core/src/market/club_negotiation.rs` -- testar aceite, recusa, contraproposta com prazo, `transfer ban` e orçamento insuficiente -- validar regras e determinismo

**Acceptance Criteria:**
- Given um jogador de outro clube, when o usuário propõe compra definitiva, empréstimo com/sem opção ou troca (com valor, parcelas, percentual de revenda e bônus), then a proposta é validada contra orçamento e `transfer ban`, e a resposta (aceite, recusa ou contraproposta com prazo) chega na Caixa em até N dias.
- Given uma proposta recebida por jogador do usuário, when a etapa `Market` processa a oferta, then ela chega na Caixa com ações `Aceitar`, `Contrapropor` e `Recusar`.

## Implementation Notes

## Spec Change Log

## Review Triage Log

## Design Notes

Toda parcela futura (`installments: Vec<(Date, Money)>`) e percentual de revenda (`sell_on_bps: u16`) são armazenados como valores inteiros exatos no `ClubOffer`, permitindo reserva imediata da primeira parcela contra o orçamento ao fechar acordo.

```rust
pub enum OfferKind {
    Permanent { fee: Money, installments: Vec<(Date, Money)>, sell_on_bps: u16 },
    Loan { fee: Money, wage_share_bps: u16, option_to_buy: Option<Money> },
    Swap { offered_players: Vec<PlayerId>, cash_delta: Money },
}
```

## Verification

**Commands:**
- `cargo test -p uaifoot-core market::club_negotiation` -- expected: fluxos de compra, empréstimo, troca, `transfer ban` e contraproposta passam
- `cargo test -p uaifoot-engine` -- expected: geração de DTOs e despacho de `SubmitClubOffer` / `RespondClubOffer` passam
