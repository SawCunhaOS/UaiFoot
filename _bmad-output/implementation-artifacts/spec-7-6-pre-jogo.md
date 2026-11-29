---
title: "Story 7.6: Pré-jogo"
type: 'feature'
created: '2026-11-29'
status: 'ready-for-dev'
route: 'dispatch'
review_loop_iteration: 0
context:
  - '{project-root}/_bmad-output/implementation-artifacts/epic-7-context.md'
---

<frozen-after-approval reason="human-owned intent — do not modify unless human renegotiates">

## Intent

**Problem:** Ao atingir uma data de jogo do usuário, o jogador precisa comparar sua escalação com a provável formação do adversário e decidir ajustes táticos finais antes do apito inicial.

**Approach:** Expor um DTO de pré-jogo em `crates/engine/src/views/match_live.rs` alimentado pelo estado `PreMatch(match_id)` da sessão e renderizar a tela de confronto em `app/ui/src/screens/partida/` dentro do `MatchShell`, com acesso direto a `/tatica` e disparo da partida ao vivo.

## Boundaries & Constraints

**Always:** Manter cálculo de força média, XI provável do adversário e sequência recente exclusivamente em `crates/engine/src/views/match_live.rs`; exportar tipos via `specta` para `app/ui/src/bindings.ts` (`camelCase`); abrir `PlayerDrawer.tsx` ao clicar em qualquer nome de atleta; garantir operação completa por teclado, contraste AA, `1366×768` sem scroll horizontal e textos em `app/ui/src/i18n/pt-BR/match.json`.

**Never:** Calcular força ou prever escalação rival na UI; persistir ou simular o minuto 1 antes do comando Iniciar; incluir scout pago, mercado, clima dinâmico ou dados de lesões adversárias além do público; usar float ou `HashMap` no núcleo.

## I/O & Edge-Case Matrix

| Scenario | Input / State | Expected Output / Behavior | Error Handling |
|----------|--------------|---------------------------|----------------|
| Dia de jogo do usuário | `advance()` retorna `PreMatch(match_id)` | Rota navega para pré-jogo exibindo XI do usuário, formação, força média, últimos 5 jogos e provável XI rival | N/A |
| Ajuste tático pré-apito | Usuário clica em "Ajustar tática" | Navega para `/tatica` no `AppShell`, aplica `DefinirEscalacao` e retorna ao pré-jogo mantendo `PreMatch` ativo | N/A |
| Partida neutra / sem histórico | Clube adversário sem jogos prévios na temporada | Lista de últimos jogos exibe estado vazio padronizado (`match.pre.noHistory`) sem quebrar layout | N/A |
| Escalação inválida antes do apito | Usuário tenta iniciar com titular suspenso/lesionado | Botão Iniciar fica bloqueado com banner explicativo e atalho direto para corrigir em `/tatica` | `EngineError::InvalidLineup` |

</frozen-after-approval>

## Code Map

- `crates/engine/src/views/match_live.rs` -- `PreMatchView`, força média e XI provável do adversário
- `crates/engine/src/dto.rs` -- DTOs `PreMatchDto` e `ClubFormSummaryDto` derivados com `specta`
- `app/ui/src/bindings.ts` -- bindings TypeScript gerados pelo `uaifoot` CLI
- `app/ui/src/api/useAdvance.ts` -- transição automática para `/partida` ao receber `PreMatch`
- `app/ui/src/screens/partida/PreMatchScreen.tsx` -- visualização comparativa, atalho para Tática e botão Iniciar
- `app/ui/src/components/TacticalGrid.tsx` -- exibição da disposição tática do XI e abertura de `PlayerDrawer`
- `app/ui/src/components/ClubCrest.tsx` -- escudos dos clubes mandante e visitante
- `app/ui/src/i18n/pt-BR/match.json` -- chaves `match.pre.*` externalizadas

## Tasks & Acceptance

**Execution:**
- [ ] `crates/engine/src/views/match_live.rs` -- implementar projeção `PreMatchDto` com XI do usuário, formação, força média, últimos resultados e provável XI rival -- centralizar cálculos no engine
- [ ] `crates/engine/src/dto.rs` -- registrar DTOs `PreMatchDto` e subtipos `specta` e regenerar `app/ui/src/bindings.ts` -- manter contrato único desktop/web
- [ ] `app/ui/src/screens/partida/PreMatchScreen.tsx` -- implementar tela comparativa dentro de `MatchShell`, botão "Ajustar tática", botão "Iniciar" e integração com `PlayerDrawer` -- entregar fluxo pré-apito
- [ ] `crates/engine/tests/` e `app/ui/src/__tests__/PreMatchScreen.test.tsx` -- testar projeção determinística, retorno de `/tatica` e bloqueio de escalação inválida -- garantir regressão zero

**Acceptance Criteria:**
- Given `PreMatch`, when a tela de pré-jogo abre, then mostra minha escalação e a provável escalação do adversário (formação, força média, últimos jogos, XI com força), com atalho para a Tática e o botão Iniciar.
- Given clique em qualquer atleta do XI próprio ou adversário, when acionado por mouse ou teclado, then abre `PlayerDrawer.tsx` com retorno de foco ao fechar.

## Implementation Notes

## Spec Change Log

## Review Triage Log

## Design Notes

O engine resolve a provável escalação do adversário deterministicamente a partir da tática atual da IA em `World` sem mutar estado de partida. A tela não importa `screens/tatica/`; apenas navega via `router.tsx` e revalida a query de pré-jogo ao retornar.

```rust
#[derive(Serialize, specta::Type)]
#[serde(rename_all = "camelCase")]
pub struct PreMatchDto {
    pub match_id: u32,
    pub competition_name: String,
    pub home: PreMatchClubDto,
    pub away: PreMatchClubDto,
    pub can_start: bool,
    pub lineup_block_reason: Option<String>,
}
```

## Verification

**Commands:**
- `cargo test -p uaifoot-engine pre_match` -- expected: testes de `PreMatchDto` e bloqueio de escalação passam
- `pnpm --filter uaifoot-ui test PreMatchScreen` -- expected: suíte Vitest passa sem warnings de acessibilidade
