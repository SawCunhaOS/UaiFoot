---
title: "Story 7.10: Jornada UJ-2 de ponta a ponta"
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

**Problem:** As telas e regras de dia de jogo só geram confiança quando validadas juntas numa jornada real completa nos dois alvos de entrega (navegador WASM e desktop Tauri), garantindo paridade entre assistir e pular jogos.

**Approach:** Criar uma suíte E2E determinística para a jornada UJ-2 em `app/ui/e2e/` executável via Playwright (Web Worker) e `tauri-driver` (Desktop), complementada por teste de integração em `tests/determinism.rs` comparando assistir com intervenção versus pular.

## Boundaries & Constraints

**Always:** Usar fixture de save determinístico preparado com item urgente na Caixa e jogo no sábado; navegar a escalação integralmente por teclado; testar lesão sem trocas disponíveis escolhendo jogar com 10; validar abertura do cálculo de notas no pós-jogo; provar placar e hash idênticos entre assistir sem intervenção e pular em ambos os hosts.

**Never:** Mockar o engine ou `WorkerClient`/`TauriClient` no teste E2E; depender de rede externa ou timestamps do relógio real; alterar código de produção apenas para satisfazer seletores frágeis (usar `aria-label` e papéis semânticos).

## I/O & Edge-Case Matrix

| Scenario | Input / State | Expected Output / Behavior | Error Handling |
|----------|--------------|---------------------------|----------------|
| Jornada UJ-2 completa (Web + Desktop) | Save fixture com urgente na Caixa e jogo sábado | Resolve Caixa, ajusta XI por teclado, entra em `PreMatch`, assiste com preleção/troca no intervalo, joga com 10 após lesão sem trocas e abre cálculo das notas | N/A |
| Paridade assistir × pular | Save fixture idêntico sem intervenções | Avançar minuto a minuto (`match_step(Minuto)`) e clicar "Pular para o resultado" (`match_step(Fim)`) geram mesmo placar, notas e hash de estado | N/A |
| Execução em viewport mínimo | Janela `1366×768` nos dois drivers | Nenhum scroll horizontal nem sobreposição em `AppShell` e `MatchShell` durante toda a jornada | Falha no assert de layout |

</frozen-after-approval>

## Code Map

- `app/ui/e2e/uj2-matchday.spec.ts` -- roteiro Playwright da jornada UJ-2 no browser WASM e via `tauri-driver`
- `app/ui/e2e/fixtures/` -- geração/carregamento determinístico do save com urgente na Caixa e lesão no 2º tempo
- `tests/determinism.rs` -- verificação de hash idêntico entre replay ao vivo com intervenção, sem intervenção e `match_step(Fim)`
- `crates/cli/src/cmd_replay.rs` -- validação por linha de comando do log com `MatchStep` e intervenções
- `app/ui/playwright.config.ts` -- configuração dos alvos Web e Desktop (`tauri-driver`)

## Tasks & Acceptance

**Execution:**
- [ ] `tests/determinism.rs` -- adicionar cenário UJ-2 comparando hash entre `match_step(Minuto)` sem intervenção, `match_step(Fim)` e replay com intervenção no intervalo + lesão com 10 -- provar determinismo no núcleo
- [ ] `app/ui/e2e/fixtures/` -- preparar fixture reproduzível de save com urgente pendente e cenário de jogo no sábado -- evitar flakiness nos testes
- [ ] `app/ui/e2e/uj2-matchday.spec.ts` -- implementar fluxo completo (Caixa → Tática por teclado → `PreMatch` → Ao vivo → Intervalo/Preleção → Lesão com 10 → Pós-jogo com cálculo + comparação de placar ao pular) -- validar UJ-2 fim a fim
- [ ] `app/ui/playwright.config.ts` -- habilitar execução em Playwright Web e `tauri-driver` no CI -- cobrir navegador e desktop

**Acceptance Criteria:**
- Given um save preparado com urgente pendente e jogo no sábado, when a suíte e2e roda (Playwright + `tauri-driver`), then resolve a Caixa, ajusta escalação por teclado, avança até o jogo, assiste com intervenção no intervalo, enfrenta lesão sem trocas (time com 10) e chega às notas com o cálculo.
- Given o mesmo save idêntico sem intervenções, when pula o jogo em vez de assistir, then produz exatamente o mesmo placar.

## Implementation Notes

## Spec Change Log

## Review Triage Log

## Design Notes

Para evitar flakiness no gatilho de lesão sem trocas, o fixture usa uma `SeedTree` conhecida e fadiga configurada para que, após esgotar as substituições no intervalo/2º tempo, o evento de lesão ocorra determinística e rapidamente durante o teste.

```typescript
test('UJ-2: semana de jogo completa e paridade ao pular', async ({ page }) => {
  await loadUj2Fixture(page);
  await resolveUrgentInboxItem(page);
  await adjustLineupWithKeyboard(page);
  await advanceToPreMatchAndPlay(page);
  await expect(page.getByTestId('rating-breakdown').first()).toBeVisible();
});
```

## Verification

**Commands:**
- `cargo test --test determinism uj2` -- expected: hashes idênticos entre assistir, pular e replay
- `pnpm --filter uaifoot-ui test:e2e uj2-matchday` -- expected: jornada UJ-2 passa no Playwright e no `tauri-driver`
