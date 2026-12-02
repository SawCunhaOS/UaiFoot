---
title: "Story 6.15: Fim de temporada e demissão"
type: 'feature'
created: '2026-11-29'
status: 'done'
baseline_commit: 'e9d9065ea4dd978738f720b58354a8cd7342f3af'
route: 'dispatch'
review_loop_iteration: 0
context:
  - '{project-root}/_bmad-output/implementation-artifacts/epic-6-context.md'
---

<frozen-after-approval reason="human-owned intent — do not modify unless human renegotiates">

## Intent

**Problem:** A virada anual e a demissão do técnico são marcos emocionais da carreira que precisam de síntese clara e encaminhamento imediato para o próximo passo, sem ficarem perdidos na caixa de entrada.

**Approach:** Expor `SeasonEndView` e `DismissalView` a partir de `crates/engine/src/views/career.rs` e construir rotas dedicadas em `app/ui/src/screens/fim-temporada/` e `app/ui/src/screens/demissao/` acionadas pelos eventos de `Virada` e demissão.

## Boundaries & Constraints

**Always:**
- Todos os dados (nota `0–10`, comentários da diretoria, meta seguinte, campeões, acessos, rebaixamentos, craque, seleção do campeonato, multa e impacto na reputação) vêm do motor em `uaifoot-engine`.
- A tela de demissão leva diretamente à rota de novas propostas (`propostas/`).
- Respeitar contraste AA, navegação por teclado, zero scroll horizontal em `1366×768` e textos coloquiais de boleiro em `app/ui/src/i18n/pt-BR/career.json`.

**Never:**
- Calcular nota, multa ou impacto na reputação na UI.
- Exibir indicadores de finanças/caixa fora do escopo do marco `0.1` na tela de fim de temporada (multa contratual da demissão vem formatada de `Money(i64)` pelo motor).

## I/O & Edge-Case Matrix

| Scenario | Input / State | Expected Output / Behavior | Error Handling |
|----------|--------------|---------------------------|----------------|
| Virada com clube ativo | Evento de `Virada` concluída com avaliação da diretoria | Abre `fim-temporada/` com nota `0–10`, comentários, meta seguinte, campeões, acessos/rebaixamentos, craque e seleção | N/A |
| Virada desempregado | Técnico sem clube na data da `Virada` | Mostra resumo da temporada (campeões, acessos, rebaixamentos, prêmios) sem bloco de diretoria/meta | N/A |
| Demissão por baixa confiança | Confiança `< 15` pós-proteção dispara demissão | Abre `demissao/` com multa rescisória (`Money`), variação de reputação e CTA direto para `propostas/` | N/A |
| Navegação sem evento ativo | Acesso direto à rota sem payload pendente | Redireciona ou exibe estado vazio seguro com retorno ao `Início` | Fallback sem pânico |

</frozen-after-approval>

## Code Map

- `crates/engine/src/views/career.rs` -- `SeasonEndView` (nota, chaves de comentário da diretoria, meta seguinte, resumo de competições, craque e seleção) e `DismissalView` (clube, multa `Money`, delta de reputação)
- `crates/engine/src/dto.rs` & `app/ui/src/bindings.ts` -- DTOs `specta` expostos pelo `GameClient`
- `app/ui/src/router.tsx` -- rotas `/fim-temporada` e `/demissao` integradas aos interruptores de `useAdvance.ts`
- `app/ui/src/screens/fim-temporada/FimTemporadaScreen.tsx` -- resumo anual estruturado com `ClubCrest`, prêmios e ação de continuar carreira
- `app/ui/src/screens/demissao/DemissaoScreen.tsx` -- card de demissão com multa, impacto na reputação e botão direto para `/propostas`
- `app/ui/src/i18n/pt-BR/career.json` -- mensagens da diretoria, rótulos de avaliação, prêmios e demissão

## Tasks & Acceptance

**Execution:**
- [x] `crates/engine/src/views/career.rs` -- implementar projeções `SeasonEndView` e `DismissalView` lendo resultados da `Virada` e de `career/confidence.rs` -- manter regras no motor
- [x] `app/ui/src/screens/fim-temporada/FimTemporadaScreen.tsx` -- renderizar nota, comentários da diretoria, meta seguinte, campeões, acessos, rebaixamentos, craque e seleção do campeonato -- cumprir UX-DR42
- [x] `app/ui/src/screens/demissao/DemissaoScreen.tsx` & `app/ui/src/router.tsx` -- renderizar multa recebida, efeito na reputação e encaminhar direto para `/propostas` -- cumprir UX-DR43 e UJ-3
- [x] `app/ui/src/__tests__/career-transitions.test.tsx` -- testar `Virada` (com e sem clube), demissão e navegação para propostas com axe -- cobrir matriz I/O

**Acceptance Criteria:**
- Given a `Virada`, when a temporada fecha, then a tela de fim de temporada mostra a nota da temporada, comentários da diretoria, a meta seguinte, campeões, acessos, rebaixamentos, craque e seleção do campeonato.
- Given uma demissão, when ela acontece, then a tela mostra a multa recebida e o efeito na reputação e leva direto às novas propostas.

## Implementation Notes

## Spec Change Log

## Review Triage Log

| ID | Camada | Localização | Veredito | Rota | Evidência |
|----|--------|-------------|----------|------|-----------|
| BH-1 | blind-hunter | `crates/engine/src/views/career.rs` | `high` | `patch` | `Command::SackCoach`/`demitir` em `crates/core/src/apply.rs` não altera `coach.reputacao`; `dismissal_view` fabricava queda `-5`/`-8`, divergindo do `World` e de `/carreira` e `/propostas`. |
| BH-2 | blind-hunter | `crates/engine/src/views/career.rs` | `medium` | `patch` | `dismissal_view` só checava `has_club_contract` ativo (`end_date > world.data`); um novo contrato posterior encerrado/rescindido fazia a demissão antiga reaparecer como `active: true`. |
| BH-3 | blind-hunter | `crates/engine/src/views/career.rs` | `low` | `patch` | `had_ultimatum` casava qualquer `UltimatoDado` anterior do clube sem restringir ao contrato demitido, podendo classificar demissão posterior como `ultimatoFalhou`. |
| BH-4 | blind-hunter | `app/ui/src/client/worker.ts` | `high` | `defer` | `saves_autosave` chama `session_summary_json()` antes de `autosave_bytes()` zerar `dias_desde_autosave`; código pré-existente da Story 6.10. |
| BH-5 | blind-hunter | `app/ui/src/api/useAdvance.ts` | `medium` | `defer` | Loop de `useAdvance` não cancela no unmount de `AppShellLayout`; código pré-existente da Story 6.10. |
| BH-6 | blind-hunter | `app/ui/src/layouts/AppShell.tsx` | `low` | `defer` | `ProgressModal` exibe `advance.date` em ISO `YYYY-MM-DD` em vez de `DD/MM/YYYY`; código pré-existente da Story 6.10. |
| BH-7 | blind-hunter | `app/ui/src/screens/fim-temporada/FimTemporadaScreen.tsx` | `medium` | `patch` | `MeterBar` recebe `value={board.gradeTenths}` (`0..=100`) e renderiza `85 · Meta cumprida` logo abaixo de `8,5 / 10`, misturando escalas visualmente e no `aria-valuetext`. |
| BH-8 | blind-hunter | `app/ui/src/api/useAdvance.ts` | `low` | `patch` / `defer` | `step.transition === 'seasonEnd'` não atualiza `season` no `sessionStore` (`patch`); perda do toast de autosave no unmount pertence à arquitetura de toast da Story 6.10 (`defer`). |
| BH-9 | blind-hunter | `app/ui/src/layouts/AppShell.tsx` | `low` | `defer` | Menu dropdown de avanço não fecha com `Escape`, clique fora ou quando `advanceLocked` vira `true`; código pré-existente da Story 6.10. |
| BH-10 | blind-hunter | `app/ui/src/screens/demissao/DemissaoScreen.tsx`, `FimTemporadaScreen.tsx` | `low` | `patch` | Estados `isPending` e `error` renderizam `<main>` sem `<h1>`, quebrando a invariante de heading principal único por tela. |
| BH-11 | blind-hunter | `crates/web/src/lib.rs`, `contract.test.ts`, `crates/engine/src/dto.rs`, `useAdvance.ts` | `medium` | `patch` / `defer` | Faltam testes para `ViewKey::SeasonEnd`/`Dismissal` em `crates/web`, `contract.test.ts` e `advance_step` transitions (`patch`); cobertura de loop/autosave da 6.10 vai para `defer`. |
| BH-12 | blind-hunter | `crates/engine/src/dto.rs` | `false` | `reject` | `ViradaDeTemporada` ocorre em 31/12 sem rodada/confiança no mesmo dia; ainda que coincidissem, `Dismissal` tem prioridade operacional sobre `SeasonEnd`. |
| BH-13 | blind-hunter | `app/ui/src/i18n/pt-BR/career.json`, `useAdvance.ts` | `low` | `patch` / `defer` | Chaves `seasonEnd.competitions.none` e `dismissal.actions.backHome` não são usadas (`patch`, remoção direta); `AdvanceEvent` pertence à Story 6.10 (`defer`). |
| EC-1 | edge-case-hunter | `app/ui/src/client/worker.ts` | `high` | `defer` | Mesma causa raiz de BH-4 (hash de autosave web na Story 6.10). |
| EC-2 | edge-case-hunter | `crates/engine/src/dto.rs`, `crates/engine/src/views/career.rs` | `high` | `patch` | `confidence.rs` emite `TecnicoDemitido` também para seleções (`selecao.is_some()`); se demitido da seleção enquanto comanda clube, `useAdvance` limpa `activeClub` e abre `/demissao` vazio. |
| EC-3 | edge-case-hunter | `crates/engine/src/views/career.rs` | `medium` | `patch` | Mesma causa raiz de BH-2 (re-ativação de demissão antiga após contrato posterior encerrar). |
| EC-4 | edge-case-hunter | `crates/engine/src/views/career.rs` | `medium` | `patch` | `StageDef::Groups(g)` também possui `g.liga.zonas` (`ZoneKind::Promotion`/`Relegation`), mas `season_end_view` só lia `StageDef::League`, omitindo acessos/rebaixamentos de competições com grupos. |
| EC-5 | edge-case-hunter | `app/ui/src/api/useAdvance.ts` | `medium` | `defer` | Mesma causa raiz de BH-5 (cancelamento no unmount da Story 6.10). |
| EC-6 | edge-case-hunter | `app/ui/src/layouts/AppShell.tsx` | `low` | `defer` | Mesma causa raiz de BH-9 (fechamento do menu dropdown da Story 6.10). |
| EC-7 | edge-case-hunter | `crates/engine/src/views/career.rs` | `high` | `patch` | Mesma causa raiz de BH-1 (penalidade de reputação fabricada na view). |
| EC-8 | edge-case-hunter | `app/ui/src/__tests__/career-transitions.test.tsx` | `low` | `defer` | `app/ui/package.json` possui apenas `@axe-core/playwright` (sem `axe-core`/`vitest-axe` no Vitest); auditoria axe completa em browser fica coberta na Story 6.18. |
| VG-1 | verification-gap | `crates/engine/src/dto.rs` | `medium` | `patch` | Pré-verificado: `advance_step` não tem teste de integração cobrindo `AdvanceTransitionDto::SeasonEnd` / `Dismissal` (e ignorando IA/seleção). |
| VG-2 | verification-gap | `app/ui/src/api/useAdvance.ts`, `AppShell.tsx` | `medium` | `defer` | Pré-verificado: cobertura de loop multi-dia, cancelamento, bloqueio e toast de autosave pertence à Story 6.10. |
| VG-3 | verification-gap | `app/ui/src/__tests__/contract.test.ts` | `medium` | `patch` / `defer` | Pré-verificado: `seasonEnd` e `dismissal` foram adicionados às fixtures mas ficaram fora do loop na linha 177 (`patch`); paridade de `advanceStep`/`autosave` pertence à Story 6.10 (`defer`). |
| VG-4 | verification-gap | `crates/web/src/lib.rs`, `app/ui/src/__tests__/worker.test.ts` | `medium` | `patch` / `defer` | Pré-verificado: `ViewKey::SeasonEnd`/`Dismissal` faltam nos testes de paridade/fallback (`patch`); testes de `advance_step_json`/`saves_autosave` pertencem à Story 6.10 (`defer`). |
| VG-5 | verification-gap | `crates/engine/src/views/career.rs` | `medium` | `patch` | Pré-verificado: `career_views` não testava extração de zonas (`promoted`/`relegated`), `UltimatoDado` (`ultimatoFalhou`) nem supressão por contrato de clube ativo/posterior. |
| VG-Other-1 | verification-gap | `crates/engine/src/views/career.rs` | `high` | `patch` | Mesma causa raiz de BH-1 / EC-7 (penalidade de reputação fabricada em `dismissal_view`). |

## Design Notes

As mensagens da diretoria são emitidas como chaves/parâmetros determinísticos para que `pt-BR/career.json` produza variação coloquial sem que o motor dependa de textos fixos.

```rust
pub struct DismissalView {
    pub club_id: ClubId, pub severance_cents: i64,
    pub reputation_before: u8, pub reputation_after: u8, pub reason_key: String,
}
```

## Verification

**Commands:**
- `cargo test -p uaifoot-engine career_views` -- expected: `SeasonEndView` e `DismissalView` serializam corretamente após `Virada` e demissão
- `pnpm --filter @uaifoot/ui test career-transitions` -- expected: telas de fim de temporada e demissão, CTA para propostas e checagem axe passam
