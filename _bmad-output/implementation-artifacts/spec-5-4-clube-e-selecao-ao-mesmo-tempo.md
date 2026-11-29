---
title: "Story 5.4: Clube e seleção ao mesmo tempo"
type: 'feature'
created: '2026-11-29'
status: 'ready-for-dev'
route: 'dispatch'
review_loop_iteration: 0
context:
  - '{project-root}/_bmad-output/implementation-artifacts/epic-5-context.md'
---

<frozen-after-approval reason="human-owned intent — do not modify unless human renegotiates">

## Intent

**Problem:** O técnico que aceita uma seleção precisa continuar comandando seu clube com contratos, metas e demissões separados, além de resolver deterministicamente conflitos de data entre partidas de clube e seleção.

**Approach:** Permitir até um `Contract` de `Clube(ClubId)` e um de `Selecao(NationId)` por `CoachId` em `Career`, mantendo métricas isoladas por empregador e criando `Delegacao { clube, motivo }` na véspera quando houver choque de agenda, salvo `UserCommand::EscolherPartida`.

## Boundaries & Constraints

**Always:** Manter `Career` como dona única dos contratos e delegações; somar salários apenas na remuneração acumulada do técnico; respeitar cláusulas de exclusividade do contrato atual; restringir a no máximo uma partida ao vivo por dia; manter execução pura e inteira.

**Never:** Permitir dois contratos de clube ou dois de seleção simultâneos; encerrar automaticamente o contrato do clube ao perder a seleção (ou vice-versa); permitir duas partidas ao vivo no mesmo dia.

## I/O & Edge-Case Matrix

| Scenario | Input / State | Expected Output / Behavior | Error Handling |
|----------|--------------|---------------------------|----------------|
| Aceite de dupla função | Usuário empregado em clube aceita seleção (sem cláusula de exclusividade bloqueante) | Cria segundo `Contract` com `Selecao(NationId)`, soma salários e isola metas, confiança e avaliação | Se houver exclusividade ativa, `CareerError::ExclusivityViolation` |
| Demissão em apenas um cargo | Confiança < 15 no clube ou na seleção | Encerra apenas o contrato daquele empregador; outro cargo permanece intacto; ambos seguem pesando em reputação/ranking | N/A |
| Conflito de agenda na véspera | Clube e seleção têm jogo na mesma data | `Career` do dia anterior cria `Delegacao { clube, motivo }` e auxiliar dirige clube via `politica_padrao` | N/A |
| Escolha explícita do usuário | Usuário envia `UserCommand::EscolherPartida(match_id)` na véspera/dia | Partida escolhida roda ao vivo e a outra é delegada à `politica_padrao` | Se `match_id` inválido no dia, `CommandError::InvalidMatchChoice` |

</frozen-after-approval>

## Code Map

- `crates/core/src/entities/contract.rs` -- `Contract` com `Employer::Clube(ClubId) | Selecao(NationId)` e flag de exclusividade
- `crates/core/src/entities/coach.rs` -- slots separados de vínculo (`club_contract`, `national_contract`), confiança e avaliação por empregador
- `crates/core/src/career/confidence.rs` e `crates/core/src/career/season_eval.rs` -- isolamento de confiança, metas e demissão entre clube e seleção
- `crates/core/src/national/appointment.rs` -- criação do vínculo paralelo de seleção, soma salarial e verificação de exclusividade
- `crates/core/src/inbox.rs` -- `Delegacao { clube, motivo }` e comando do auxiliar pela `politica_padrao`
- `crates/core/src/command.rs` -- `UserCommand::EscolherPartida(MatchId)` e invariante de no máximo um jogo ao vivo por dia

## Tasks & Acceptance

**Execution:**
- [ ] `crates/core/src/entities/contract.rs` e `crates/core/src/entities/coach.rs` -- suportar um `Contract` por tipo de empregador (`Clube`, `Selecao`) e estado independente de metas/confiança -- isolar carreiras paralelas
- [ ] `crates/core/src/national/appointment.rs` e `crates/core/src/career/confidence.rs` -- validar exclusividade no aceite, somar salários e garantir que demissão/saída em um cargo preserve o outro e ambos contribuam para reputação e ranking -- cumprir AD-16
- [ ] `crates/core/src/cycle.rs` e `crates/core/src/inbox.rs` -- detectar choque de datas na `Career` da véspera criando `Delegacao { clube, motivo }` com comando do auxiliar pela `politica_padrao`, respeitando `UserCommand::EscolherPartida` -- evitar duplo jogo ao vivo
- [ ] `crates/core/src/national/appointment.rs` -- escrever testes cobrindo dupla função, demissão unilateral, exclusividade e delegação em conflito -- validar invariantes

**Acceptance Criteria:**
- Given que o usuário aceita uma seleção, when o contrato é criado, then existe no máximo um `Contract` por tipo de empregador (`Clube`, `Selecao`), os salários se somam, e metas, confiança, avaliação e demissão são separadas.
- Given um técnico em dupla função, when ele perde um dos cargos, then o outro permanece ativo e ambos continuam afetando reputação e ranking mensal.
- Given um jogo do clube na mesma data de compromisso da seleção, when a `Career` do dia anterior detecta o conflito, then cria `Delegacao { clube, motivo }` para o auxiliar comandar o clube pela política padrão, salvo se o usuário enviar `UserCommand::EscolherPartida`.

## Implementation Notes

## Spec Change Log

## Review Triage Log

## Design Notes

`Coach` armazena contratos indexados por `EmployerKind` (`Clube` e `Selecao`), evitando colisão por construção. Na véspera (`date + 1`), `Career` verifica `fixtures_on(date + 1)` para ambos os empregadores e emite `Command::CreateDelegation(Delegacao { clube, motivo })` se não houver override prévio por `UserCommand::EscolherPartida`.

```rust
pub enum Employer {
    Clube(ClubId),
    Selecao(NationId),
}

pub struct Delegacao {
    pub clube: ClubId,
    pub motivo: DelegationReason,
}
```

## Verification

**Commands:**
- `cargo test -p uaifoot-core national::appointment` -- expected: dupla função, exclusividade e demissão independente passam
- `cargo test -p uaifoot-core career::confidence` -- expected: variação de confiança isolada por empregador
- `cargo test --workspace` -- expected: suíte inteira do core sem regressões em contratos de clubes
