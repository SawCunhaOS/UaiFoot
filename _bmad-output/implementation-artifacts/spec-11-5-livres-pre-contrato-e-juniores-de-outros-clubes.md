---
title: "Story 11.5: Livres, pré-contrato e juniores de outros clubes"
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

**Problem:** Clubes com orçamento restrito precisam de alternativas às compras tradicionais, mas o jogo ainda não suporta livres a qualquer época, pré-contrato nos últimos 6 meses nem contratação de juniores mediante compensação de formação.

**Approach:** Estender `agent_negotiation.rs`, `windows.rs` e `living_world/youth.rs` para liberar oferta direta a agentes livres mesmo fora da janela, habilitar pré-contrato apenas com `<= 6` meses restantes e cobrar compensação de formação ao contratar júnior alheio.

## Boundaries & Constraints

**Always:** Escrita única em `apply.rs` (AD-2); datas e cálculos financeiros em `Date`, `Money(i64)` e pontos-base sem float (AD-3); compensação creditada e debitada atomicamente via `finance.rs`; respeitar `politica_padrao` e bloqueio de pré-contrato antes de 6 meses também na UI via DTOs (AD-5).

**Never:** Não permitir pré-contrato quando faltarem mais de 6 meses para o fim do vínculo; não burlar limite de inscritos da competição (Story 11.2) ao receber o atleta livre ou por pré-contrato.

## I/O & Edge-Case Matrix

| Scenario | Input / State | Expected Output / Behavior | Error Handling |
|----------|--------------|---------------------------|----------------|
| Agente livre fora da janela | Jogador sem contrato; janela de transferências fechada | Negociação pessoal direta abre e atleta assina imediatamente (`D+1`) | N/A |
| Pré-contrato nos últimos 6 meses | Atleta com `expires_on <= today + 6 meses` | Opção `Oferecer pré-contrato` habilitada; chegada agendada ao fim do contrato atual | N/A |
| Pré-contrato com > 6 meses | Atleta com 7 meses restantes de contrato | Ação desabilitada na view e rejeitada no core | `CoreError::PreContractWindowNotOpen` |
| Contratação de júnior alheio | Júnior da base de outro clube aceita termos | Paga compensação de formação calculada ao clube formador e transfere atleta | `CoreError::InsufficientTransferBudget` |

</frozen-after-approval>

## Code Map

- `crates/core/src/market/agent_negotiation.rs` -- fluxos `FreeAgentSign`, `PreContractSign` (regra `<= 6 meses`) e `YouthPoachCompensation`
- `crates/core/src/living_world/youth.rs` -- cálculo da compensação de formação por idade, potencial e anos no clube formador
- `crates/rules/src/club_rules.rs` -- parâmetros configuráveis de compensação de formação e prazo de pré-contrato (6 meses)
- `crates/core/src/apply.rs` -- agendamento de `PreContractTransfer` na data de término e transferência imediata de livre/júnior com pagamento ao formador
- `crates/engine/src/views/{market.rs, player.rs}` -- flags `can_offer_pre_contract` e `training_compensation_fee` nos DTOs

## Tasks & Acceptance

**Execution:**
- [ ] `crates/core/src/market/agent_negotiation.rs` -- habilitar contratação direta de jogadores sem contrato com janela fechada e bloqueio explícito de pré-contrato acima de 6 meses -- cobrir livres e pré-contratos
- [ ] `crates/core/src/living_world/youth.rs` -- implementar cálculo determinístico inteiro da compensação de formação para juniores de outros clubes -- remunerar clube formador conforme regulamento
- [ ] `crates/core/src/apply.rs` -- aplicar transferência de chegada futura no término do contrato atual para pré-contratos e débito/crédito da compensação para juniores -- manter consistência financeira e de posse
- [ ] `crates/engine/src/views/{market.rs, player.rs}` -- expor elegibilidade de pré-contrato e valor de compensação de formação antes da confirmação -- informar usuário corretamente na UI
- [ ] `crates/core/src/market/agent_negotiation.rs` -- testar livre fora da janela, pré-contrato a 6m vs 6m+1d e compensação ao formador -- validar todas as bordas

**Acceptance Criteria:**
- Given um jogador livre sem contrato, when a janela está aberta ou fechada, then o usuário pode negociar termos pessoais e contratá-lo diretamente.
- Given um jogador nos últimos 6 meses de contrato, when o usuário oferece pré-contrato, then ele pode assinar e o jogador chega ao fim do contrato atual; antes dos 6 meses a opção não existe.
- Given um júnior de outro clube, when é contratado, then a compensação de formação é paga ao clube formador.

## Implementation Notes

## Spec Change Log

## Review Triage Log

## Design Notes

Para evitar distorções de calendário (meses de 28–31 dias), a janela de pré-contrato verifica `Date::months_until(today, contract.expires_on) <= 6` com aritmética calendárica exata em `types.rs`, e o agendamento dispara no mesmo dia da expiração na etapa `Market`.

```rust
pub fn training_compensation(
    rules: &ClubRules,
    player: &Player,
    years_at_club: u8,
) -> Money
```

## Verification

**Commands:**
- `cargo test -p uaifoot-core market::agent_negotiation` -- expected: testes de livres fora da janela, pré-contrato 6m/6m+1d e compensação passam
- `cargo test -p uaifoot-core living_world::youth` -- expected: cálculo de compensação de formação para juniores alheios passa
