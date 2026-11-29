---
title: "Story 11.10: Promessas, líderes e número de camisa"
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

**Problem:** Sem memória de promessas, contágio social liderado por referências do elenco e reação a pedidos de número de camisa, o vestiário não pune quebras de palavra nem reflete liderança real.

**Approach:** Estender `crates/core/src/market/satisfaction.rs` com rastreamento de promessas e afinidade de grupo, modelar líderes em `entities/player.rs` influenciando o grupo, acoplar titulares com satisfação `< 30` à moral e à `confidence.rs`, e integrar pedidos de camisa em `tactics.rs` e `inbox.rs`.

## Boundaries & Constraints

**Always:** Registrar `Promise` com prazo/meta verificável (`target_games`, `played_games`, `expires_on`) em `SimState`, propagar impactos em `apply.rs` respeitando dono único por campo e deltas saturados (`0..=100`), usar `BTreeMap`/`Vec` sem `HashMap` ou float, atualizar `format_version` em `crates/save/src/format.rs` e `tests/golden_save.rs`.

**Never:** Deixar promessa expirar silenciosamente sem avaliação determinística, gerar loops infinitos de contágio entre líderes/amigos no mesmo dia ou permitir dois atletas com o mesmo número de camisa ativo.

## I/O & Edge-Case Matrix

| Scenario | Input / State | Expected Output / Behavior | Error Handling |
|----------|--------------|---------------------------|----------------|
| Promessa cumprida | Promessa "titular em 5 jogos" atinge 5 titularidades antes do prazo | Promessa encerrada como cumprida; leve bônus de satisfação | N/A |
| Promessa descumprida + líder | Prazo vence sem cumprir meta; atleta tem amigos e há líderes no grupo | Satisfação do atleta e amigos cai; líder propaga ou segura conforme própria satisfação | Saturado em `[0, 100]` |
| Titulares `< 30` e camisa negada | Média de satisfação dos titulares `< 30`; usuário nega camisa pedida | Moral coletiva e confiança da diretoria caem; requerente da camisa perde satisfação | Erro tipado se camisa já travada |

</frozen-after-approval>

## Code Map

- `crates/core/src/market/satisfaction.rs` -- struct `PlayerPromise`, avaliação em `PostMatch`/`DayReport`, efeito em amigos e papel moderador/amplificador dos líderes
- `crates/core/src/entities/player.rs` -- flags/vínculos de liderança, grupo de amigos e pedido/preferência de número de camisa
- `crates/core/src/tactics.rs` -- verificação de troca/disponibilidade de numeração e detecção de negação de camisa pedida
- `crates/core/src/career/confidence.rs` -- penalidade na confiança da diretoria quando média de satisfação dos titulares < `30`
- `crates/core/src/inbox.rs` e `crates/core/src/events.rs` -- notificação de promessa cumprida/quebrada e pedido de camisa
- `crates/core/src/apply.rs` -- aplicação de efeitos na satisfação, moral do elenco e confiança
- `crates/engine/src/views/{player.rs, squad.rs}` -- exibição de promessas ativas e papel de líder na UI
- `crates/save/src/format.rs` e `tests/golden_save.rs` -- serialização das promessas e vínculos no save

## Tasks & Acceptance

**Execution:**
- [ ] `crates/core/src/entities/player.rs` e `crates/core/src/market/satisfaction.rs` -- implementar ciclo de vida de promessas (cumprida/descumprida), laços de amizade e influência de líderes -- dar memória de longo prazo ao vestiário
- [ ] `crates/core/src/career/confidence.rs` e `crates/core/src/apply.rs` -- reduzir moral do elenco e confiança da diretoria quando titulares tiverem satisfação média `< 30` -- ligar vestiário à pressão do cargo
- [ ] `crates/core/src/tactics.rs` e `crates/core/src/inbox.rs` -- adicionar fluxo de pedido de número de camisa e queda de satisfação quando negado -- integrar numeração à gestão de grupo
- [ ] `crates/engine/src/views/{player.rs, squad.rs}` -- expor promessas ativas e status de liderança nos DTOs -- permitir acompanhamento pelo usuário
- [ ] `crates/core/src/market/satisfaction.rs` e `tests/golden_save.rs` -- cobrir promessa cumprida/quebrada, contágio de líderes, crise `< 30` e pedido de camisa -- validar invariantes

**Acceptance Criteria:**
- Given uma promessa registrada (ex.: titular em 5 jogos), when é descumprida no prazo, then a satisfação do jogador e de seus amigos cai, e líderes do elenco amplificam ou contêm a insatisfação do grupo.
- Given titulares com satisfação média `< 30`, when o ciclo diário avalia o vestiário, then a moral do time e a confiança da diretoria caem, e todo jogador cujo pedido de número de camisa for negado sofre queda de satisfação.

## Implementation Notes

## Spec Change Log

## Review Triage Log

## Design Notes

Para evitar cascatas sem convergência, a propagação social roda em passo único por dia sobre o snapshot de `&World` antes de `apply`: líderes satisfeitos (`≥ 65`) amortecem metade da queda dos demais, enquanto líderes insatisfeitos (`< 40`) amplificam o desgaste.

```rust
pub struct PlayerPromise {
    pub id: u32,
    pub player_id: PlayerId,
    pub kind: PromiseKind,
    pub progress: u16,
    pub target: u16,
    pub deadline: Date,
}
```

## Verification

**Commands:**
- `cargo test -p uaifoot-core market::satisfaction` -- expected: testes de promessa, líderes, crise `< 30` e camisa aprovados
- `cargo test -p uaifoot-core career::confidence` -- expected: queda de confiança com vestiário insatisfeito aprovada
- `cargo test --test golden_save` -- expected: save atualizado e validado
