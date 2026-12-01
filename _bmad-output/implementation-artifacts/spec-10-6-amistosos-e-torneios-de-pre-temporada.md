---
title: "Story 10.6: Amistosos e torneios de pré-temporada"
type: 'feature'
created: '2026-11-29'
status: 'ready-for-dev'
route: 'dispatch'
review_loop_iteration: 0
context:
  - '{project-root}/_bmad-output/implementation-artifacts/epic-10-context.md'
---

<frozen-after-approval reason="human-owned intent — do not modify unless human renegotiates">

## Intent

**Problem:** Sem amistosos agendáveis nem torneios de pré-temporada ou verão, elencos acumulam ociosidade entre campeonatos, perdem ritmo de jogo e não geram receita extraordinária fora do calendário oficial.

**Approach:** Estender o calendário de competições e o módulo de base/pré-temporada para marcar ou cancelar amistosos contra Séries C/D e estrangeiros gerados, responder a convites opcionais de torneios e expor prévia de público, cota e bloqueios na tela do Calendário.

## Boundaries & Constraints

**Always:** Determinismo integral via `SeedTree` e aritmética inteira sem floats ou `HashMap`/`HashSet`. Toda mutação de agenda e convite passa por `UserCommand` e `Command` ordenados em `apply.rs`. Bloqueio estrito para data passada, dia atual e intervalo menor que 2 dias de outro jogo oficial ou amistoso. UI consulta apenas `GameClient` via `bindings.ts` e `i18n/pt-BR/`, com alvos >= 36 px e contraste AA.

**Never:** Permitir amistoso sem descanso mínimo de 2 dias ou contra clube já comprometido na data. Implementar mercado de transferências, negociação de contratos ou gestão completa de estádio (marcos 0.3/0.4). Calcular estimativa financeira ou validar calendário dentro do frontend React.

## I/O & Edge-Case Matrix

| Scenario | Input / State | Expected Output / Behavior | Error Handling |
|----------|--------------|---------------------------|----------------|
| Agendar amistoso | Dia livre futuro (pré-temporada ou durante a temporada, atalho rápido no Calendário/barra), distância >= 2 dias, adversário Série C/D ou estrangeiro, mando definido | Cria `Fixture` amistoso no calendário, reserva adversário e registra prévia de público/renda ou cota | N/A |
| Cancelar amistoso | `UserCommand::CancelFriendly` para amistoso futuro agendado | Remove o `Fixture` do calendário, libera os clubes e atualiza a visão de calendário | N/A |
| Convite de torneio | Pré-temporada ou janela de verão com torneio elegível | Emite `InboxItem` opcional; aceite agenda jogos com renda e ritmo, recusa arquiva convite | N/A |
| Data inválida | Data passada, hoje ou a menos de 2 dias de outro jogo | Operação rejeitada sem alterar `World`, preservando agenda vigente | `EngineError::InvalidScheduleDate` / `calendario.erro.intervalo` |
| Adversário ocupado | Clube escolhido já possui partida ou convite aceito no dia | Operação recusada e lista de disponíveis mantida consistente | `EngineError::OpponentUnavailable` / `calendario.erro.ocupado` |

</frozen-after-approval>

## Code Map

- `crates/rules/src/club_rules.rs` -- parâmetros de cota, estimativa de público em amistoso e regras de torneios de pré-temporada/verão
- `crates/core/src/competitions/calendar.rs` -- `Fixture` amistoso, validação de janela >= 2 dias, marcação, cancelamento e checagem de conflitos
- `crates/core/src/living_world/youth.rs` -- geração de convites de torneios de pré-temporada/verão, elegibilidade e integração de ritmo com base sub-21
- `crates/core/src/command.rs` -- `UserCommand::ScheduleFriendly`, `UserCommand::CancelFriendly`, `UserCommand::RespondPreseasonInvite` e `Command` correspondentes
- `crates/core/src/apply.rs` -- aplicação única determinística de agenda e resposta de convite em `ComandosDoUsuario` e `MonthStart`
- `crates/engine/src/views/calendar.rs` -- DTOs `CalendarView`, `FriendlyPreview` (público, renda, cota, bloqueios) e projeção `specta`
- `app/ui/src/screens/calendario/` -- interação de clique em dia livre, seletor de adversário/mando, botão cancelar e diálogo de convite usando `InboxCard.tsx` e `ConfirmDialog.tsx`

## Tasks & Acceptance

**Execution:**
- [ ] `crates/rules/src/club_rules.rs` -- definir parâmetros de cotas e torneios -- manter equilíbrio configurável sem constantes soltas
- [ ] `crates/core/src/competitions/calendar.rs` -- implementar agendamento, cancelamento e bloqueio de data passada/hoje/intervalo < 2 dias -- garantir consistência do calendário
- [ ] `crates/core/src/living_world/youth.rs` -- gerar convites opcionais de torneios de pré-temporada e verão com bônus de ritmo e cota -- integrar preparação de elenco e base
- [ ] `crates/engine/src/views/calendar.rs` -- expor adversários válidos, prévia de público/renda ou cota e motivos de bloqueio em `bindings.ts` -- desacoplar regras da UI
- [ ] `app/ui/src/screens/calendario/` -- adicionar modal/painel de amistoso no dia livre, cancelamento e resposta a convites com chaves `i18n/pt-BR/` -- entregar fluxo completo ao usuário
- [ ] `crates/core/tests/` e `app/ui/src/__tests__/` -- testar bloqueios temporais, cancelamento, convites e prévia determinística -- validar critérios de aceite

**Acceptance Criteria:**
- Given o Calendário em um dia livre futuro, when o usuário seleciona a data para marcar amistoso, then pode escolher adversário das Séries C/D ou estrangeiros gerados, definir mando e visualizar estimativa de público/renda ou cota, com bloqueio explícito para data passada, hoje ou distância inferior a 2 dias de outro jogo.
- Given um amistoso agendado ou convite de torneio, when o usuário cancela o amistoso ou responde a um convite de pré-temporada/verão na Caixa, then o amistoso é removido ou o torneio opcional é inscrito conferindo renda e ritmo ao elenco.

## Implementation Notes

## Spec Change Log

## Review Triage Log

## Design Notes

As validações de disponibilidade e estimativa financeira residem exclusivamente no `core` e são projetadas como DTO imutável para a UI. O cálculo de cota e público estimado usa inteiros determinísticos baseados em reputação, divisão e mando de campo.

```rust
pub enum FriendlyVenue { Home, Away }

pub struct FriendlyPreview {
    pub opponent_id: ClubId,
    pub venue: FriendlyVenue,
    pub estimated_attendance: u32,
    pub estimated_gate_income: Money,
    pub fixed_fee: Money,
    pub blocked_reason: Option<ScheduleBlockReason>,
}
```

## Verification

**Commands:**
- `cargo test -p uaifoot-core living_world::youth competitions::calendar` -- expected: todos os testes de agendamento, bloqueio < 2 dias, cancelamento e torneios passam
- `cargo test -p uaifoot-engine views::calendar` -- expected: geração de DTOs e `bindings.ts` sincronizada sem diffs
- `pnpm --dir app/ui test` -- expected: suíte Vitest da tela `calendario/` passa sem erros

## Referência Visual do Protótipo (`Docs/prototipo-final-uaifoot.html`)
- Modal de **Marcar Amistoso** acessível tanto clicando em dia livre quanto pelo botão do topo do Calendário, permitindo escolher: **data exata** (com validação em tempo real bloqueando datas passadas ou já ocupadas), **mando de campo** (Casa com estimativa de bilheteria ou Fora) e **qualquer clube adversário do mundo** (Séries A–D e estrangeiros) com filtro por divisão e busca por nome/sigla.
- O amistoso entra na agenda jogável (inclusive no Campo 2D ao vivo), pode ser cancelado antes de ocorrer, gera bilheteria/desgaste/notas, mas **não altera pontos nem saldo na tabela oficial ou Live Table**.
