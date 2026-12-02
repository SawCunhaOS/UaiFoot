---
title: "Story 6.9: Caixa de entrada"
type: 'feature'
created: '2026-11-29'
status: 'done'
followup_review_recommended: false
baseline_revision: '426ff25439653c28da7119f8d591731d50d2a59f'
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

### 2026-12-02 — Review pass
- verdicts: 11 achados (agrupados por causa raiz; 4 camadas) — high 0, medium 8, low 3, false 0, maybe-false 0
- findings:
  - `[medium]` `[patch]` Aba Urgentes lista urgentes já respondidas/expiradas mas o badge conta só pendentes; "Sem urgentes" inalcançável; filtro padrão recalculado a cada render e muda sozinho — 3 camadas. Filtrar urgentes por `status === 'pending'`, fixar o filtro inicial na montagem.
  - `[medium]` `[patch]` Ações não diretas: link `/propostas` também para `conviteSelecao`; texto "convocação fora da caixa" repetido/errado por ação — Rotear por `kind` e mostrar a nota uma vez por item.
  - `[medium]` `[patch]` Falha ao confirmar: erro duplicado (banner + diálogo), diálogo fica aberto para item vencido, duplo clique no "Confirmar" envia duas vezes — Fechar/estado pendente no diálogo, um único erro.
  - `[medium]` `[patch]` Sem testes Rust de `confirm`, `offer`, `direct=false` (negociar/convocação), status Answered/Expired, clamp de `days_left`, e `serialize_view(Inbox)` com sessão — Gap de verificação nos ramos irreversíveis.
  - `[medium]` `[patch]` `label_key` livre: opções fora do mapa caem em "Responder" genérico; sem teste de paridade com `inbox.json` — Chaves por opção + teste de paridade engine↔i18n.
  - `[medium]` `[patch]` `queued` usa o primeiro `Responder` da fila, não o último — Usar o último comando enfileirado (vence o último).
  - `[low]` `[patch]` Resultado "Você respondeu: ." sem `chosen`; título "Proposta de " sem `offer`; `daysLeft` 0 mostra "0 dias restantes"; "ano(s)" sem plural; banner de erro nunca limpa — Strings/estados de borda em i18n.
  - `[medium]` `[defer]` Badge da sidebar só atualiza com a tela montada — Ligar o contador ao AppShell/mutação na 6.10 (Avançar) ou story de shell.
  - `[medium]` `[defer]` Confirmar também em aceitar sem multa que troca de clube — Regra de negócio do que é irreversível; decidir com o motor.
  - `[low]` `[defer]` Ordenar itens por urgência/prazo; `blockingCount` vs `urgentCount` podem diferir; `createdOn` não exibido — Política de ordenação e unificação dos contadores.
  - `[low]` `[reject]` `data-urgent` por `urgentLabel`, estilo do botão primário/`isDefault`, `role=status` montado com conteúdo, remoção de `InboxSummaryView` (sem consumidores restantes) — Cosmético; sem consumidores restantes (tsc/clippy passam).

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

## Auto Run Result

Status: done
Review: 4 camadas em 2026-12-02 (diff completo via `rtk proxy`); triagem no Review Triage Log.
Patches aplicados: filtro Urgentes/badge/estado vazio, ações não diretas por `kind`, diálogo de confirmação sem erro duplicado, testes Rust de `confirm`/`offer`/`direct`/status/`serialize_view`, paridade `label_key`↔`inbox.json`, último `Responder` da fila, textos de borda (plural, hoje/vencido).
Deferidos: badge da sidebar fora da tela, confirmação de aceite sem multa que troca de clube, ordenação por urgência, unificação `blockingCount`/`urgentCount`.
Verification: cargo fmt/clippy -D warnings, cargo test --workspace (588 ok), bindings --check, app/src-tauri (19 ok), tsc, eslint, vitest (167 ok).
Follow-up review recommended: false.
Residual risks: "Negociar"/"Convocar" não enviam comando pela caixa (link/nota); itens Diretoria/Contrato/Delegação com opções 1–2 usam rótulo genérico (motor não emite hoje).
