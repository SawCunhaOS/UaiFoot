---
title: "Story 11.9: Satisfação e pedidos dos jogadores"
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

**Problem:** Sem um modelo de satisfação individual e pedidos formais na Caixa, decisões de escalação, improvisação posicional e discrepâncias salariais não geram consequências no vestiário.

**Approach:** Evoluir satisfação (`0–100`) em `crates/core/src/market/satisfaction.rs` por minutos vs. status esperado, improvisação, resultados e salário vs. colegas (mitigado por `Gestão de elenco`), disparar pedidos como `InboxItem` com 4 respostas e expor `Satisfação` no Elenco e `PlayerDrawer`.

## Boundaries & Constraints

**Always:** Usar aritmética inteira com saturação `[0, 100]` para `Player.satisfacao`, aplicar mudanças apenas em `apply.rs`, definir `politica_padrao` em `inbox.rs` para pedidos não respondidos no prazo, mostrar número + texto acessível em `MeterBar.tsx` e atualizar `format_version` em `crates/save/src/format.rs` se `Player` ou `SimState` mudar.

**Never:** Permitir satisfação fora de `0..=100`, gerar pedidos duplicados enquanto houver pedido pendente do mesmo tipo para o jogador ou usar floats na ponderação de `Gestão de elenco` (`1–20`).

## I/O & Edge-Case Matrix

| Scenario | Input / State | Expected Output / Behavior | Error Handling |
|----------|--------------|---------------------------|----------------|
| Minutos abaixo do esperado | Titular com poucos minutos em sequência e `Gestão de elenco = 5` | Satisfação cai proporcionalmente com atenuação do atributo do técnico | Saturado em `0` |
| Gatilho de pedido na Caixa | Atleta joga bem ganhando abaixo da média do elenco | Gera `InboxItem` (`aumento`, `renovação`, `saída` ou `rescisão`) com prazo | N/A |
| Resposta do usuário ao pedido | `UserCommand` escolhe `Aceitar`, `Prometer`, `Recusar` ou `Colocar à venda` | Abre negociação/promessa, aplica queda de satisfação ou lista para venda | Erro tipado se item expirado |

</frozen-after-approval>

## Code Map

- `crates/core/src/entities/player.rs` -- campo `satisfacao: u8`, status esperado no elenco e contadores de minutos/improvisação
- `crates/core/src/market/satisfaction.rs` -- atualização diária/pós-jogo da satisfação, mitigação por `Gestão de elenco` e gatilhos de pedidos
- `crates/core/src/inbox.rs` -- tipos de pedido (`aumento`, `renovação`, `saída`, `rescisão`), ações (`Aceitar`, `Prometer`, `Recusar`, `Colocar à venda`) e `politica_padrao`
- `crates/core/src/command.rs` e `crates/core/src/apply.rs` -- `UserCommand::ResponderPedidoJogador` e deltas saturados
- `crates/engine/src/views/{squad.rs, player.rs, inbox.rs}` -- exposição numérica e textual de `Satisfação` e cards de pedido
- `crates/save/src/format.rs` e `tests/golden_save.rs` -- migração/versão de save com campos de satisfação
- `app/ui/src/screens/elenco/` -- nova coluna `Satisfação` na tabela do elenco
- `app/ui/src/components/PlayerDrawer.tsx` e `app/ui/src/components/InboxCard.tsx` -- `MeterBar.tsx` (número + texto) e botões de resposta ao pedido

## Tasks & Acceptance

**Execution:**
- [ ] `crates/core/src/entities/player.rs` e `crates/core/src/market/satisfaction.rs` -- implementar fórmula inteira de satisfação (minutos × status, posição improvisada, resultados, salário × média, atenuação por `Gestão de elenco`) -- modelar vestiário sem floats
- [ ] `crates/core/src/inbox.rs` e `crates/core/src/apply.rs` -- criar gatilhos (bom desempenho com salário baixo, sondagem externa, banco prolongado) e fluxo de resposta `Aceitar`/`Prometer`/`Recusar`/`Colocar à venda` -- conectar pedidos ao ciclo de decisão
- [ ] `crates/engine/src/views/{squad.rs, player.rs, inbox.rs}` e `app/ui/src/bindings.ts` -- expor `Satisfação` e ações dos pedidos nos DTOs -- manter UI sincronizada via `specta`
- [ ] `app/ui/src/screens/elenco/` e `app/ui/src/components/{PlayerDrawer.tsx, InboxCard.tsx}` -- exibir coluna `Satisfação`, `MeterBar` acessível e botões de ação -- atender UX-DR e acessibilidade
- [ ] `crates/core/src/market/satisfaction.rs` e `tests/golden_save.rs` -- testar quedas, mitigação por `Gestão de elenco`, gatilhos e save -- garantir cobertura integral

**Acceptance Criteria:**
- Given satisfação `0–100` por jogador, when os dias e partidas avançam, then ela varia por minutos × status esperado, posição improvisada, resultados recentes e salário × colegas, com quedas atenuadas pelo atributo `Gestão de elenco`.
- Given gatilhos de bom desempenho com salário abaixo da média, sondagem ou banco prolongado, when são atingidos, then geram pedidos de aumento, renovação, saída ou rescisão na Caixa com opções `Aceitar`, `Prometer`, `Recusar` e `Colocar à venda`, e a satisfação aparece no Elenco e na gaveta do jogador.

## Implementation Notes

## Spec Change Log

## Review Triage Log

## Design Notes

O fator de atenuação de `Gestão de elenco` (`1..=20`) reduz apenas deltas negativos via escala inteira em pontos-base, garantindo que um técnico experiente segure crises sem impedir consequências de decisões extremas.

```rust
pub enum PlayerRequestKind {
    WageIncrease,
    ContractRenewal,
    TransferRequest,
    MutualTermination,
}

pub enum PlayerRequestReply {
    Accept,
    Promise,
    Refuse,
    PutForSale,
}
```

## Verification

**Commands:**
- `cargo test -p uaifoot-core market::satisfaction` -- expected: testes de variação, atenuação e gatilhos aprovados
- `cargo test --test golden_save` -- expected: `format_version` e serialização aprovados
- `pnpm --dir app/ui test` -- expected: coluna `Satisfação`, `PlayerDrawer` e `InboxCard` aprovados
