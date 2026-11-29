---
title: "Story 8.7: Seleção: progresso e convocação"
type: 'feature'
created: '2026-11-29'
status: 'ready-for-dev'
route: 'dispatch'
review_loop_iteration: 0
context:
  - '{project-root}/_bmad-output/implementation-artifacts/epic-8-context.md'
---

<frozen-after-approval reason="human-owned intent — do not modify unless human renegotiates">

## Intent

**Problem:** O jogador precisa acompanhar o quão perto está de assumir uma seleção quando ainda atua só em clube e, uma vez contratado, convocar atletas elegíveis na data FIFA resolvendo conflitos de agenda com o clube.

**Approach:** Expor `NationalViewDto` em `crates/engine/src/views/national.rs` para os modos sem cargo e técnico de seleção, integrando `DataTable.tsx` para convocação e enviando convocação e `EscolherPartida` via `UserCommand`.

## Boundaries & Constraints

**Always:** Calcular elegibilidade (incluindo atletas no exterior gerados em `new_game`), reputação exigida, desfalque em D+1 e prioridade da seleção no Rust; persistir `Delegacao { clube, motivo }` em `SimState`; respeitar `DataTable.tsx` com paginação/filtros no engine; abrir `PlayerDrawer` ao clicar em qualquer atleta; textos `pt-BR` coloquiais e 1366×768 mínimo.

**Never:** Permitir convocar fora de janela FIFA ativa ou acima do limite da competição; calcular elegibilidade ou conflito na UI; importar `@tauri-apps/*` ou `localStorage`; alterar `SimState` sem subir `format_version` e atualizar `tests/golden_save.rs`.

## I/O & Edge-Case Matrix

| Scenario | Input / State | Expected Output / Behavior | Error Handling |
|----------|--------------|---------------------------|----------------|
| Sem cargo na seleção | Técnico de clube abre tela Seleção | Mostra seleção-alvo, `MeterBar` reputação atual × exigida, situação do cargo e seleções observadoras | N/A |
| Convocação em data FIFA | Técnico da seleção filtra elegíveis e envia lista válida | Registra convocados via `UserCommand`, aplica desfalque nos clubes em D+1 e atualiza confiança se convocar do próprio clube | Erro tipado `national.invalid_callup_count` ou `national.ineligible_player` |
| Conflito clube × seleção | Jogos simultâneos na mesma data | Exibe alerta de conflito com seleção prioritária por padrão e opção `EscolherPartida` para dirigir o clube se desejado | Erro tipado `national.match_not_in_conflict` se partida inválida |
| Fora de janela de convocação | Técnico da seleção abre tela entre datas FIFA | Exibe último elenco convocado, próximos jogos e resumo em modo leitura com mensagem explicativa | Recusa comando de convocação com `national.window_closed` |

</frozen-after-approval>

## Code Map

- `crates/engine/src/views/national.rs` -- `build_national_view(&World, &NationalViewRequest)` alternando estado sem cargo vs. cargo ativo, elegíveis paginados e conflitos
- `crates/core/src/national/{appointment.rs, callup.rs}` -- reputação exigida, observadores, convocação D+1, impacto na confiança e geração de `Delegacao`
- `crates/core/src/command.rs` -- `UserCommand::ConvocarSelecao { players }` e `UserCommand::EscolherPartida { match_id }`
- `crates/engine/src/{session.rs, dto.rs}` -- serialização de `NationalViewDto` e bindings em `app/ui/src/bindings.ts`
- `app/ui/src/screens/selecao/` -- tela isolada com painel de progresso, lista de jogos, painel de conflitos e `DataTable` de elegíveis

## Tasks & Acceptance

**Execution:**
- [ ] `crates/engine/src/views/national.rs` e `crates/engine/src/dto.rs` -- construir `NationalViewDto` com progresso da seleção-alvo, observadoras, jogos da data FIFA, conflitos e página de elegíveis -- manter filtragem/ordenação no engine
- [ ] `crates/core/src/national/callup.rs` e `crates/core/src/command.rs` -- validar limites da convocação, agendar desfalques D+1 e suportar `EscolherPartida` em conflitos -- garantir determinismo em `ComandosDoUsuario`
- [ ] `app/ui/src/screens/selecao/` e `app/ui/src/api/useNational.ts` -- implementar visão sem cargo (`MeterBar`, situação, observadoras) e modo técnico (`DataTable` reutilizado de 8.1, agenda e seletor de partida em conflito) -- cumprir `FR-6`, `FR-7` e `UX-DR35`
- [ ] `crates/core` e `app/ui/src/__tests__/selecao.test.tsx` -- testar elegibilidade com estrangeiros de `new_game`, conflito clube×seleção e validações -- cobrir matriz I/O

**Acceptance Criteria:**
- Given a tela Seleção sem cargo, when abre, then exibe a seleção-alvo com `MeterBar` de reputação atual × exigida, situação atual do cargo e lista de seleções que observam o técnico.
- Given o usuário como técnico de seleção em uma data FIFA, when abre a convocação, then monta a lista em `DataTable` filtrável de elegíveis (clube, força em meias estrelas e condição), visualiza os jogos da data e resolve conflitos com o clube podendo escolher qual partida dirigir.

## Implementation Notes

## Spec Change Log

## Review Triage Log

## Design Notes

A tela alterna automaticamente entre `UnappointedNationalView` e `AppointedNationalView` conforme o contrato `Selecao` ativo no `World`, evitando rotas duplicadas. O componente de elegíveis reusa `DataTable.tsx` da Story 8.1 com paginação server-side no engine.

```rust
#[serde(tag = "type", content = "data")]
pub enum NationalViewDto {
    TargetProgress {
        target: TargetNationDto, // reputação atual × exigida, situação do cargo
        scouting_nations: Vec<NationSummaryDto>,
    },
    ActiveManager {
        nation: NationSummaryDto,
        window_open: bool,
        fixtures: Vec<FixtureSummaryDto>,
        conflicts: Vec<ScheduleConflictDto>,
        eligible_players: PagedTableDto<EligiblePlayerRowDto>,
    },
}
```

## Verification

**Commands:**
- `cargo test -p uaifoot-core -p uaifoot-engine national` -- expected: testes de reputação, convocação D+1, estrangeiros e conflito passam
- `pnpm --filter @uaifoot/ui test selecao` -- expected: testes Vitest dos modos sem cargo e convocação passam
