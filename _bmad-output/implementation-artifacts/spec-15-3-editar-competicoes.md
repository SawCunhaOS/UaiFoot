---
title: "Story 15.3: Editar competições"
type: 'feature'
created: '2026-11-29'
status: 'ready-for-dev'
route: 'dispatch'
review_loop_iteration: 0
context:
  - '{project-root}/_bmad-output/implementation-artifacts/epic-15-context.md'
---

<frozen-after-approval reason="human-owned intent — do not modify unless human renegotiates">

## Intent

**Problem:** Personalizar clubes e jogadores sem poder ajustar participantes, fases, critérios de desempate e zonas impede a criação de campeonatos customizados e pode gerar torneios impossíveis de simular por ciclos ou vagas órfãs.

**Approach:** Adicionar edição estruturada de `CompetitionDef` (`StageDef`, `EntrySource`, `Tiebreaker`, `ZoneDef`, `PrizeRule`) em `PackEditorSession`, compartilhando exatamente o mesmo grafo e regras de validação de `crates/pack/src/validate.rs` executadas pelo comando `pack validate`.

## Boundaries & Constraints

**Always:** Validar `CompetitionDef` com a função única de `crates/pack/src/validate.rs` (detecção de ciclos entre fases/competições, `EntrySource` sem origem, participantes inexistentes, contagem incompatível de vagas, `Tiebreaker` e `ZoneDef` coerentes); manter `.ron` compatível com `ron = "=0.12.3"`; apontar o erro exato por competição/fase na UI com texto e ícone em `pt-BR`.

**Never:** Duplicar lógica de validação em TypeScript; permitir ciclos no grafo de fases (`StageDef`) ou vagas sem origem; quebrar IDs textuais existentes das competições.

## I/O & Edge-Case Matrix

| Scenario | Input / State | Expected Output / Behavior | Error Handling |
|----------|--------------|---------------------------|----------------|
| Editar participantes/desempates | Lista válida de clubes, `Tiebreaker` e `ZoneDef` | Atualiza `CompetitionDef` em sessão sem alertas bloqueantes | N/A |
| Ciclo entre fases/vagas | `StageDef` A aponta para `EntrySource` B que depende de A | Validador detecta ciclo no grafo e retorna caminho do ciclo | `ValidationIssue::CicloCompeticao` exibido inline no editor |
| Vaga sem origem ou clube ausente | `EntrySource` aponta para fase/clube inexistente ou número ímpar em mata-mata | Validador aponta exatamente a fase, vaga ou participante inválido | `ValidationIssue::OrigemInvalida` bloqueia exportação |
| Alteração de `PrizeRule` / zonas | Faixas de zona sobrepostas ou fora do número de participantes | Sinaliza conflito de posições na tabela sem corromper o `.ron` | `ValidationIssue::ZonaInvalida` |

</frozen-after-approval>

## Code Map

- `crates/rules/src/competition.rs` -- `CompetitionDef`, `StageDef`, `EntrySource`, `Tiebreaker`, `ZoneDef`, `PrizeRule`
- `crates/pack/src/validate.rs` -- validação de grafo de competições compartilhada entre CLI (`pack validate`) e editor
- `crates/engine/src/pack_editor.rs` -- `PackEditCommand::UpdateCompetition` e revalidação automática de todas as competições afetadas
- `crates/engine/src/views/pack_editor.rs` -- `CompetitionEditorView` com participantes, fases, desempates, zonas e lista de `ValidationIssue`
- `app/ui/src/screens/editor-pack/` -- painel de edição de competições com `ZoneBadge.tsx` e lista clicável de erros de validação

## Tasks & Acceptance

**Execution:**
- [ ] `crates/pack/src/validate.rs` -- garantir diagnóstico estruturado (competição, fase, campo, motivo) reutilizável para ciclos e vagas sem origem -- unificar `pack validate` e editor
- [ ] `crates/engine/src/pack_editor.rs` e `views/pack_editor.rs` -- suportar edição de participantes, `StageDef`, `EntrySource`, `Tiebreaker`, `ZoneDef` e `PrizeRule` -- manter estado e validações síncronas no engine
- [ ] `app/ui/src/screens/editor-pack/` -- implementar interface de edição de `CompetitionDef` com indicadores visuais de erro em tempo real -- permitir montar campeonatos sem scroll horizontal em `1366×768`
- [ ] `crates/pack/tests/` e `crates/engine/tests/` -- testar edição válida, ciclo de `EntrySource`, vaga órfã e paridade com `uaifoot pack validate` -- garantir zero divergência

**Acceptance Criteria:**
- Given uma `CompetitionDef` aberta no editor, when o usuário altera participantes, fases, critérios de desempate, zonas ou vagas, then o engine valida a alteração com as mesmas regras de `pack validate` e aponta imediatamente erros como ciclos ou vagas sem origem.
- Given um erro de competição apontado pelo editor, when a mesma definição é submetida ao `uaifoot pack validate`, then ambos reportam exatamente a mesma falha sem aceitar o pack inválido.

## Implementation Notes

## Spec Change Log

## Review Triage Log

## Design Notes

Toda mutação em `CompetitionDef` roda a passagem completa de validação de competições em `crates/pack/src/validate.rs` sobre o `BTreeMap` de competições em sessão, garantindo paridade absoluta com a CLI sem manter dois validadores.

```rust
pub struct CompetitionValidationIssue {
    pub competition_id: String,
    pub stage_id: Option<String>,
    pub code: CompetitionErrorCode,
    pub message_key: String,
}
```

## Verification

**Commands:**
- `cargo test -p uaifoot-pack -p uaifoot-engine` -- expected: validação de ciclos, vagas sem origem, zonas e desempates passa em todos os casos
- `cargo run -p uaifoot-cli -- pack validate data/sample` -- expected: pack válido passa e fixtures inválidos falham com mesmo código do editor
