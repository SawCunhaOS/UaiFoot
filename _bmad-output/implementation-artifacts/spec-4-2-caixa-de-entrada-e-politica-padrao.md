---
title: "Story 4.2: Caixa de entrada e política padrão"
type: 'feature'
created: '2026-11-29'
status: 'ready-for-dev'
route: 'dispatch'
review_loop_iteration: 0
context:
  - '{project-root}/_bmad-output/implementation-artifacts/epic-4-context.md'
---

<frozen-after-approval reason="human-owned intent — do not modify unless human renegotiates">

## Intent

**Problem:** Decisões críticas da carreira e do clube precisam impedir o avanço silencioso do tempo quando exigem resposta urgente, mas não podem travar indefinidamente itens cujo prazo expirou sem ação do usuário.

**Approach:** Modelar `InboxItem` como entidade gerenciada em `Arena<InboxItemId, InboxItem>` com validação estrita de opções via `UserCommand::Responder`, bloqueio pré-simulação em `Session::advance` e resolução automática determinística via `politica_padrao` no fechamento diário.

## Boundaries & Constraints

**Always:** Manter `InboxItemId` alocado apenas em `crates/core/src/apply.rs` via contador monotônico sem reúso. Bloquear `advance()`/`run_until()` retornando `AdvanceOutcome::Bloqueado(Vec<InboxItemId>)` antes de executar qualquer etapa do ciclo quando existir item urgente pendente. Reutilizar `politica_padrao` também para partidas puladas, pausas e delegações. Preservar `postcard` compatível com `specta`, zero float, `HashMap` ou I/O no core.

**Never:** Permitir simulação parcial do dia quando houver pendência urgente. Duplicar regras de fallback fora de `politica_padrao`. Alterar `InboxItem` diretamente nos sistemas sem emitir `Command`. Introduzir texto localizado ou campos opcionais sem enum explícito no core.

## I/O & Edge-Case Matrix

| Scenario | Input / State | Expected Output / Behavior | Error Handling |
|----------|--------------|---------------------------|----------------|
| Item urgente pendente | `InboxItem` com `urgente = true`, estado `Pendente` | `advance()` retorna `Bloqueado(ids)` sem avançar data | N/A |
| Resposta válida do usuário | `UserCommand::Responder { id, opcao }` dentro de `opcoes_validas` | Atualiza item para `Respondido`, emite evento e libera avanço | N/A |
| Item vencido no fim do dia | `prazo <= data_atual` ao fechar o dia em `DayReport` | `politica_padrao` escolhe opção padrão e emite `GameEvent` | N/A |
| Resposta inválida ou expirada | `id` inexistente, já resolvido ou `opcao` fora das opções do item | Comando rejeitado sem mutação no `World` | `CoreError::InboxRespostaInvalida` |

</frozen-after-approval>

## Code Map

- `crates/core/src/ids.rs` -- tipo `InboxItemId(u32)` e suporte a `TmpRef`
- `crates/core/src/inbox.rs` -- `InboxItem`, `InboxKind`, `InboxStatus`, `Delegacao`, `politica_padrao`
- `crates/core/src/command.rs` -- `UserCommand::Responder { id, opcao }` e comandos internos de resolução
- `crates/core/src/apply.rs` -- criação, transição de estado e expiração de `InboxItem`
- `crates/core/src/cycle.rs` -- varredura de prazos vencidos antes do fechamento diário
- `crates/engine/src/session.rs` -- checagem de bloqueio pré-avanço retornando `Bloqueado(Vec<InboxItemId>)`
- `crates/engine/src/views/inbox.rs` -- `ViewRequest::Inbox` e projeção DTO `InboxView`

## Tasks & Acceptance

**Execution:**
- [ ] `crates/core/src/inbox.rs` -- implementar `InboxItem`, estados (`Pendente`, `Respondido`, `Expirado`), opções tipadas e `politica_padrao` determinística -- centralizar regras de fallback único
- [ ] `crates/core/src/command.rs` -- adicionar `UserCommand::Responder { id, opcao }` e comandos de criação/resolução -- garantir escrita única via `apply.rs`
- [ ] `crates/core/src/apply.rs` -- aplicar mutações de `Arena<InboxItemId, InboxItem>` e validar `opcao` -- impedir estado inválido
- [ ] `crates/core/src/cycle.rs` -- acionar resolução por `politica_padrao` em itens vencidos no fim do dia e emitir `GameEvent` -- assegurar continuidade determinística
- [ ] `crates/engine/src/session.rs` -- bloquear `advance()`/`run_until()` se houver urgente pendente e expor `views/inbox.rs` -- atender protocolo do engine
- [ ] `crates/core/tests/` -- testar bloqueio, resposta válida/inválida, expiração no fim do dia e determinismo 1×N threads -- validar todos os critérios

**Acceptance Criteria:**
- Given `InboxItem` como entidade com `InboxItemId`, tipo, prazo, urgência e estado, when existe item urgente pendente, then `advance()` devolve `Bloqueado(Vec<InboxItemId>)` sem simular nada.
- Given um item pendente, when o usuário envia `UserCommand::Responder { id, opcao }`, then a opção é validada contra as opções do item antes de alterar o estado.
- Given um item cujo prazo venceu, when o dia fecha, then a `politica_padrao` responde o item com a regra padrão e registra o evento correspondente.

## Implementation Notes

## Spec Change Log

## Review Triage Log

## Design Notes

`InboxItem` separa decisão pendente (entidade mutável em `World::inbox`) de notificação histórica (`GameEvent`). A validação de resposta ocorre antes de qualquer transição, e a `politica_padrao` recebe `&World` + `&InboxItem` retornando um `InboxOptionId` determinístico sem depender de RNG quando a regra for fixa, ou usando `SeedTree::stream(SystemTag::Inbox)` apenas em desempates configurados.

```rust
pub struct InboxItem {
    pub id: InboxItemId,
    pub kind: InboxKind,
    pub created_on: Date,
    pub deadline: Date,
    pub urgent: bool,
    pub status: InboxStatus,
    pub options: Vec<InboxOption>,
}
pub fn politica_padrao(world: &World, item: &InboxItem) -> InboxOptionId;
```

## Verification

**Commands:**
- `cargo test -p uaifoot-core -p uaifoot-engine inbox` -- expected: todos os testes de bloqueio, validação e expiração passando sem pânico
- `cargo clippy --workspace --all-targets -- -D warnings` -- expected: zero warnings e nenhum tipo/método proibido
