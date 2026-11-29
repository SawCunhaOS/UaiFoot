---
title: "Story 5.5: Convocação"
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

**Problem:** Sem fluxo de convocação antes das datas FIFA, o usuário não monta a seleção com atletas domésticos e do exterior, nem os clubes sofrem desfalques realistas ou pressão política quando o técnico convoca do próprio clube.

**Approach:** Abrir prazo de convocação via `InboxItem` interruptor em `callup.rs`, validar `UserCommand::Convocar(lista)` (ou aplicar `politica_padrao` no vencimento), marcar indisponibilidade a partir de `D+1` até o fim da janela e aplicar deltas inteiros de confiança no clube do usuário.

## Boundaries & Constraints

**Always:** Validar tamanho exato da lista e nacionalidade elegível antes de aplicar; gravar indisponibilidade com `desde: Date` entrando em vigor apenas em `D+1`; aplicar mudanças de confiança via comandos delta inteiros em `Career`; respeitar `politica_padrao` única em `inbox.rs`.

**Never:** Permitir convocação de atleta sem nacionalidade compatível, lesionado acima do permitido ou fora do limite de elenco; desfalcar clube no mesmo dia `D` antes de `D+1`; usar floats ou mutação direta fora de `apply`.

## I/O & Edge-Case Matrix

| Scenario | Input / State | Expected Output / Behavior | Error Handling |
|----------|--------------|---------------------------|----------------|
| Convocação válida do usuário | `UserCommand::Convocar(lista)` dentro do tamanho do `RuleSet` e todos elegíveis | Registra convocados e ativa indisponibilidade nos clubes de `D+1` até fim da janela FIFA | N/A |
| Prazo expirado sem resposta | Usuário não responde ao `InboxItem` até a data-limite | `politica_padrao` seleciona a melhor lista elegível e aplica desfalques em `D+1` | N/A |
| Convocação de atleta do próprio clube | Usuário em dupla função convoca jogador do clube que dirige | Aplica delta inteiro negativo/alerta na confiança da diretoria e da torcida do clube conforme `career_rules.rs` | N/A |
| Lista inválida | Quantidade errada de jogadores, duplicados ou nacionalidade incompatível | Comando rejeitado sem alterar estado nem fechar o prazo antes do vencimento | `CommandError::InvalidCallup` |

</frozen-after-approval>

## Code Map

- `crates/core/src/national/callup.rs` -- abertura de prazo, validação de lista (tamanho, duplicidade, nacionalidade), aplicação de `politica_padrao`, indisponibilidade `D+1` e deltas de confiança
- `crates/core/src/entities/player.rs` -- campo de indisponibilidade (`UnavailableUntil { reason, desde, ate }`) consultado na escalação de clubes
- `crates/core/src/command.rs` -- `UserCommand::Convocar(Vec<PlayerId>)` e comandos delta de convocação/confiança
- `crates/core/src/inbox.rs` e `crates/core/src/events.rs` -- `InboxItemKind::CallupWindow` (`EventPriority::Interrompe`) e fallback via `politica_padrao`
- `crates/rules/src/career_rules.rs` -- limites de convocados e pesos inteiros de reação da diretoria/torcida ao desfalcar o próprio clube

## Tasks & Acceptance

**Execution:**
- [ ] `crates/rules/src/career_rules.rs` -- definir tamanho da lista de convocação (mín/máx e goleiros mínimos) e deltas de confiança ao convocar do próprio clube -- evitar números mágicos
- [ ] `crates/core/src/national/callup.rs` -- implementar disparo de prazo pré-data FIFA, validação de `UserCommand::Convocar`, fallback por `politica_padrao` e liberação automática ao fim da janela -- cobrir ciclo completo
- [ ] `crates/core/src/entities/player.rs` e `crates/core/src/tactics.rs` -- marcar indisponibilidade `desde: D+1` e impedir escalação de convocado pelo clube durante a janela -- garantir desfalque real nos clubes
- [ ] `crates/core/src/career/confidence.rs` -- aplicar reação na confiança de diretoria e torcida quando atleta do próprio clube é convocado -- refletir conflito de interesses
- [ ] `crates/core/src/national/callup.rs` -- adicionar testes cobrindo validação, timeout, `D+1`, retorno pós-janela e reação no clube -- validar matriz I/O

**Acceptance Criteria:**
- Given uma data FIFA próxima e o usuário como técnico de seleção, when chega o prazo de convocação, then surge um `InboxItem` interruptor e `UserCommand::Convocar(lista)` valida tamanho e elegibilidade por nacionalidade; sem resposta no prazo, a `politica_padrao` realiza a convocação.
- Given jogadores convocados para a janela, when a janela começa, then ficam indisponíveis para seus clubes a partir de `D+1` até o fim da janela.
- Given o usuário em dupla função, when convoca jogador do próprio clube, then a confiança da diretoria e da torcida do clube sofre reação correspondente.

## Implementation Notes

## Spec Change Log

## Review Triage Log

## Design Notes

A convocação separa validação pura (`validate_callup_list(&World, nation, &players)`) da mutação em `apply`. A indisponibilidade armazena `desde = callup_confirm_date.next_day()`, assegurando que partidas do próprio dia `D` não percam atletas em cima da hora.

```rust
pub struct CallupAssignment {
    pub nation: NationId,
    pub players: Vec<PlayerId>,
    pub from: Date,
    pub until: Date,
}
```

## Verification

**Commands:**
- `cargo test -p uaifoot-core national::callup` -- expected: validação de nacionalidade/tamanho, timeout, `D+1` e confiança passam
- `cargo test -p uaifoot-core tactics` -- expected: escalação automática do clube exclui atletas em `Callup` ativo a partir de `D+1`
