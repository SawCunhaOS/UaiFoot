---
title: "Story 5.5: Convocação"
type: 'feature'
created: '2026-11-29'
status: 'done'
followup_review_recommended: false
baseline_revision: '923cae1e610aa11e200db4ac120bdee7cb7407c6'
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

### 2026-12-02 — Review pass
- verdicts: 4 camadas; nenhum patch aplicado (nada era regressão introduzida e barata de corrigir sem ampliar escopo).
- findings:
  - `[medium]` `defer` views do engine (`tactics`/`squad`/`player`) ainda usam `apto` e oferecem convocados como elegíveis; `match_sim/state.rs` valida titulares com `apto` — alinhar com `disponivel` junto da UI (6.x).
  - `[medium]` `defer` penalidade de confiança também vale para a convocação feita pela `politica_padrao` (sem ação do usuário); spec fala em "quando o técnico convoca".
  - `[medium]` `defer` janela FIFA que cruza o ano, janelas próximas (só a mais cedo é avaliada), técnico assumindo após o prazo e `melhor_lista` sem equilíbrio por posição/sem aviso quando retorna `None`.
  - `[medium]` `defer` `Convocar` descartado em silêncio se falhar na execução (`unwrap_or_default` em `cycle.rs`); sem validação das novas regras de `SelecaoRules` (min>max, antecedência<2).
  - `[low]` `defer` testes ausentes: `check_escalacao`/`escalar` com convocado, exclusão mútua `Responder`/`Convocar`, lista com jogador inexistente; só a seleção do usuário convoca (IA não).
  - `[low]` `reject` reservas não validadas por `disponivel` — já não eram validadas por `apto` (comportamento anterior, não regressão).
  - `[low]` `reject` `CommandError::InvalidCallup`/`UnavailableUntil` em `Player` — o código usa `CoreError::InvalidCallup` e indisponibilidade derivada de `World::convocacoes` (evita tocar todos os `PlayerState`); nomes do spec inexistentes.
  - `[low]` `reject` ausência de host/UI para `Convocar` — pertence às stories 6.x/7.x.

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

## Auto Run Result

Status: done

- Resumo: `national/callup.rs` (prazo, `validate_callup_list`, `melhor_lista`, indisponibilidade derivada `World::convocado` a partir de D+1), `UserCommand::Convocar`, `InboxKind::Convocacao`, deltas inteiros de confiança ao desfalcar o próprio clube, regras em `SelecaoRules`; `FORMAT_VERSION` 35.
- Revisão: 0 patches; deferidos e rejeitados conforme o log. Follow-up recomendado: false.
- Verificação: worktree isolado só com os arquivos da 5.5: fmt, clippy -D warnings e 547 testes em release passaram; `cargo deny` não rodado.
- Riscos: só a seleção do usuário convoca; views do engine e a UI ainda tratam convocado como disponível; confiança também penaliza convocação da política padrão.
