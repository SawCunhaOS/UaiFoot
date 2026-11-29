---
title: "Story 14.2: Cursos de licença"
type: 'feature'
created: '2026-11-29'
status: 'ready-for-dev'
route: 'dispatch'
review_loop_iteration: 0
context:
  - '{project-root}/_bmad-output/implementation-artifacts/epic-14-context.md'
---

<frozen-after-approval reason="human-owned intent — do not modify unless human renegotiates">

## Intent

**Problem:** Técnicos não possuem trilha formal de qualificação (`C → B → A → Pro`), impedindo evolução estruturada de licença, ganho de atributos e desbloqueio de propostas de clubes e seleções maiores (FR-34).

**Approach:** Implementar matrícula em cursos via `UserCommand` na tela Carreira com duração em meses, lançamento de despesa ao clube empregador (zero custo se desempregado), delegação automática ao auxiliar nas datas marcadas e elevação de licença, atributos e reputação na conclusão.

## Boundaries & Constraints

**Always:** Usar sequência estrita `Nenhuma → C → B → A → Pro`; debitar caixa em `Money(i64)` (centavos via `checked_*`) por pedido de `Career` aplicado em `Club`; emitir `InboxItem::Delegacao { clube, motivo }` na véspera de datas de ausência; respeitar teto `20` nos atributos (`14.1`); confirmar matrícula em `ConfirmDialog.tsx` mostrando prazo, custo ao clube e datas de ausência.

**Never:** Impedir trabalho ou rescindir contrato durante curso; cobrar do caixa pessoal inexistente quando desempregado; permitir pular níveis de licença ou matricular em dois cursos simultâneos; aceitar `HashMap`/float/I/O no core.

## I/O & Edge-Case Matrix

| Scenario | Input / State | Expected Output / Behavior | Error Handling |
|----------|--------------|---------------------------|----------------|
| Matrícula empregado | Técnico licença `C` clica iniciar licença `B` | Curso inicia, clube recebe despesa em `Money(i64)` e agenda ausências | N/A |
| Matrícula desempregado | Técnico sem clube matricula-se no próximo nível | Curso inicia normalmente sem débito em caixa de clube | N/A |
| Data de ausência | Dia seguinte coincide com módulo presencial do curso | Emite `Delegacao { clube, motivo }` e auxiliar comanda jogo/treino | N/A |
| Conclusão do curso | Meses do curso completam em `MonthStart`/`DayReport` | Licença sobe, atributos ganham bônus (teto `20`), reputação sobe e ofertas ampliam | N/A |
| Curso já ativo ou `Pro` | Tentativa de matrícula com curso em andamento ou licença `Pro` | Comando rejeitado preservando estado e caixa intactos | `CommandError::CourseUnavailable` |

</frozen-after-approval>

## Code Map

- `crates/rules/src/career_rules.rs` -- define `LicenseCourseRule` (`LicenseTier`, duração, custo, dias de ausência, bônus)
- `crates/core/src/entities/coach.rs` -- adiciona estado `ActiveCourse` e enum `LicenseLevel` (`C`, `B`, `A`, `Pro`)
- `crates/core/src/career/progression.rs` -- processa matrícula, avanço mensal, agendamento de ausências e conclusão
- `crates/core/src/career/offers.rs` -- filtra propostas de clubes e convites de seleções por licença e reputação
- `crates/core/src/living_world/finance.rs` -- aplica despesa de curso lançada contra o clube empregador
- `crates/core/src/inbox.rs` -- emite `Delegacao { clube, motivo }` na véspera de ausência marcada
- `crates/engine/src/views/career.rs` -- expõe curso disponível, progresso (`MeterBar.tsx`) e calendário de ausências
- `app/ui/src/screens/carreira/` -- fluxo de matrícula com `ConfirmDialog.tsx` e visualização de progresso

## Tasks & Acceptance

**Execution:**
- [ ] `crates/rules/src/career_rules.rs` -- adicionar regras dos cursos `C`, `B`, `A` e `Pro` -- parametrizar duração, custo e bônus
- [ ] `crates/core/src/career/progression.rs` -- implementar `enroll_license_course`, tick de progresso e conclusão -- emitir despesas e delegações
- [ ] `crates/core/src/career/offers.rs` -- integrar requisito de licença na geração de propostas e convites -- liberar clubes maiores em níveis altos
- [ ] `crates/engine/src/views/career.rs` -- atualizar DTO da Carreira e `bindings.ts` -- suportar matrícula e acompanhamento
- [ ] `app/ui/src/screens/carreira/` -- adicionar cartão de cursos, `ConfirmDialog.tsx` e `MeterBar.tsx` -- respeitar acessibilidade AA e pt-BR
- [ ] `tests/uj_core.rs` -- testar matrícula empregado/desempregado, delegação ao auxiliar, conclusão e desbloqueio de propostas -- validar determinismo

**Acceptance Criteria:**
- Given a tela Carreira, when o usuário se matricula no próximo curso disponível, then a duração em meses é iniciada, o custo entra como despesa do clube empregador (ou sem custo de caixa quando desempregado) e ausências em datas marcadas geram delegação ao auxiliar sem impedir o trabalho.
- Given um curso concluído, when o prazo termina, then a licença sobe na ordem `C → B → A → Pro`, atributos recebem pontos (teto `20`) e clubes e seleções maiores passam a enviar propostas.

## Implementation Notes

## Spec Change Log

## Review Triage Log

## Design Notes

A matrícula valida sequência `C → B → A → Pro` em `ComandosDoUsuario`, cria `ActiveCourse` em `Coach` e dispara `ClubExpense` quando `coach.club_id` existe. Na véspera de cada data marcada, `Career` emite `Delegacao` para o auxiliar assumir treinos e partidas do dia.

```rust
pub enum LicenseLevel { None, C, B, A, Pro }
pub struct ActiveCourse {
    pub target: LicenseLevel,
    pub start_date: Date,
    pub end_date: Date,
    pub absence_dates: Vec<Date>,
}
```

## Verification

**Commands:**
- `cargo test -p uaifoot-core -- career::progression career::offers` -- expected: matrícula, custo condicional, delegação e propostas por licença aprovados
- `pnpm --dir app/ui test -- carreira` -- expected: renderização de progresso e `ConfirmDialog` sem erros
- `cargo clippy --workspace --all-targets -- -D warnings` -- expected: zero warnings
