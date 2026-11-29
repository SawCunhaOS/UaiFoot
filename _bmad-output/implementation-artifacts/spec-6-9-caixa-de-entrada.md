---
title: "Story 6.9: Caixa de entrada"
type: 'feature'
created: '2026-11-29'
status: 'ready-for-dev'
route: 'dispatch'
review_loop_iteration: 0
context:
  - '{project-root}/_bmad-output/implementation-artifacts/epic-6-context.md'
---

<frozen-after-approval reason="human-owned intent — do not modify unless human renegotiates">

## Intent

**Problem:** Decisões pendentes (propostas, convites, alertas, ultimatos e convocações) bloqueiam o avanço do calendário e exigem uma caixa única clara onde o técnico entenda prazos, urgências e consequências antes de responder.

**Approach:** Implementar `app/ui/src/screens/inbox/` sobre `InboxView` de `crates/engine/src/views/inbox.rs`, reutilizando `InboxCard`, `PillTabs` (filtro urgentes/todos) e `ConfirmDialog` para ações irreversíveis que disparam `UserCommand`.

## Boundaries & Constraints

**Always:** Exibir em cada item tag, título, prazo, marcação de urgente, corpo e ações diretas; atualizar card mostrando o resultado após a decisão; exibir contagem de pendentes, filtro urgentes/todos e banner "Avanço pausado: há N decisões…" quando houver urgentes; exigir `ConfirmDialog` com valores/multa explícitos em ações irreversíveis (ex.: aceitar proposta que cobra multa rescisória); manter trap/retorno de foco no modal.

**Never:** Permitir envio silencioso de ação irreversível sem confirmação; calcular urgência ou validade de prazo na UI; deixar itens urgentes respondidos mantendo o bloqueio de avanço ativo.

## I/O & Edge-Case Matrix

| Scenario | Input / State | Expected Output / Behavior | Error Handling |
|----------|--------------|---------------------------|----------------|
| Urgentes pendentes | `InboxView` com `urgentPendingCount = 2` | Banner "Avanço pausado: há 2 decisões…", badge na sidebar e filtro funcional | N/A |
| Resposta direta | Clique em ação simples (`ResponderInbox`) | Envia `UserCommand`, invalida `InboxView`, exibe resultado no card e decrementa contagem | Toast i18n se `InboxItemId` expirado |
| Ação irreversível | Aceitar proposta para trocar de clube com multa | Abre `ConfirmDialog` detalhando clube, salário e multa antes de enviar comando | Cancelar fecha modal e restaura foco |
| Caixa vazia | Zero itens no filtro selecionado | Estado vazio descritivo diferenciando "sem urgentes" e "caixa vazia" | N/A |

</frozen-after-approval>

## Code Map

- `crates/engine/src/views/inbox.rs` -- `InboxView`, `InboxItemDto`, `InboxActionDto` (com `irreversibleEffect`) e contagem de urgentes
- `crates/core/src/inbox.rs` -- regras de prazo, marcação de urgente e registro do resultado na mensagem
- `crates/core/src/command.rs` -- `UserCommand::ResponderInbox { item_id, action_id }`
- `app/ui/src/screens/inbox/InboxScreen.tsx` -- cabeçalho com contagem, banner de avanço pausado, `PillTabs` urgentes/todos e lista de cards
- `app/ui/src/components/InboxCard.tsx` -- apresentação uniforme de tag, título, prazo, urgência, corpo, botões e resultado
- `app/ui/src/components/ConfirmDialog.tsx` -- confirmação acessível detalhando multa/efeitos antes do `send`

## Tasks & Acceptance

**Execution:**
- [ ] `crates/engine/src/views/inbox.rs` -- incluir `urgentCount`, `pendingCount`, metadados de prazo e `irreversibleConfirm` nos botões que exigem confirmação -- UI não infere irreversibilidade
- [ ] `app/ui/src/screens/inbox/InboxScreen.tsx` -- implementar banner "Avanço pausado: há N decisões…", filtro `PillTabs` (Urgentes / Todos) e integração com `ConfirmDialog` -- cumprir UX-DR21 e UX-DR27
- [ ] `app/ui/src/api/useInbox.ts` -- hook TanStack Query para `InboxView` e mutação `respondInboxItem` invalidando `InboxView` e `HomeView` -- liberar botão Avançar imediatamente após última pendência
- [ ] `app/ui/src/__tests__/inbox.test.tsx` -- testar filtro urgentes/todos, banner de contagem, resultado pós-decisão e diálogo de multa rescisória -- cobrir FR-8

**Acceptance Criteria:**
- Given itens na Caixa (propostas, convites, alertas, ultimatos, convocações), when a tela abre, then exibe contagem de pendentes, filtro urgentes/todos, banner "Avanço pausado: há N decisões…" e cada item mostra tag, título, prazo, marcação de urgente, corpo, ações diretas e resultado após decidir.
- Given uma ação irreversível como aceitar proposta que exige multa, when o usuário clica, then `ConfirmDialog` exibe os efeitos e valores da multa antes de enviar o `UserCommand`.

## Implementation Notes

## Spec Change Log

## Review Triage Log

## Design Notes

Cada ação retornada por `InboxItemDto` declara opcionalmente um resumo de confirmação gerado pelo motor para que a UI apenas traduza os parâmetros sem calcular multas:

```rust
#[derive(Serialize, specta::Type)]
#[serde(rename_all = "camelCase")]
pub struct InboxActionDto {
    pub action_id: String,
    pub label_key: String,
    pub confirm: Option<IrreversibleConfirmDto>, // ex.: multa em Money(i64) e clube destino
}
```

## Verification

**Commands:**
- `cargo test -p uaifoot-engine views::inbox` -- expected: projeção de urgentes, prazos e ações com confirmação passa
- `pnpm --filter @uaifoot/ui test inbox` -- expected: testes Vitest de filtros, banner, decisão e `ConfirmDialog` passam
