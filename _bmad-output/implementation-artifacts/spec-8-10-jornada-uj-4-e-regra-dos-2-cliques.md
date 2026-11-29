---
title: "Story 8.10: Jornada UJ-4 e regra dos 2 cliques"
type: 'feature'
created: '2026-11-29'
status: 'ready-for-dev'
route: 'dispatch'
review_loop_iteration: 0
context:
  - '{project-root}/_bmad-output/implementation-artifacts/epic-8-context.md'
---

<frozen-after-approval reason="human-owned intent — do not modify unless human renegotiates">

## Intent

**Problem:** Sem testes automatizados de ponta a ponta sobre o fluxo completo de dupla função e sobre a profundidade de navegação, regressões sutis em telas ou rotas podem quebrar a jornada `UJ-4` e violar a regra de até 2 cliques do marco `0.1`.

**Approach:** Criar uma suíte Playwright em `app/ui/e2e/` usando um fixture determinístico com reputação próxima ao convite de seleção para exercitar `UJ-4` e auditar a contagem de cliques a partir do Início para todas as ações comuns.

## Boundaries & Constraints

**Always:** Rodar contra a UI real conectada ao `WorkerClient` WASM sem mocks de regra de negócio; usar save/seed determinístico em 1366×768 HiDPI; contar explicitamente cliques reais a partir da tela Início (`≤ 2`); verificar que não há erros de console nem travamento da UI durante avanço e delegação ao auxiliar.

**Never:** Burlar fluxos com chamadas diretas ao engine ou `localStorage` nos testes; aceitar > 2 cliques para escalar, responder item da Caixa, ver tabela, abrir ficha, salvar ou avançar; introduzir flakiness dependente de relógio real.

## I/O & Edge-Case Matrix

| Scenario | Input / State | Expected Output / Behavior | Error Handling |
|----------|--------------|---------------------------|----------------|
| Convite e dupla função (`UJ-4`) | Save preparado com técnico perto da reputação exigida | Avança até receber convite na Caixa, aceita, convoca na tela Seleção, avança e vê auxiliar assumir o clube em conflito | Falha explícita no Playwright se convite ou delegação não ocorrer |
| Auditoria dos 2 cliques | Usuário na tela Início (`1366×768`) | Escalar, responder item da Caixa, ver tabela, abrir ficha, salvar e avançar executam em ≤ 2 cliques reais | Falha o asserto se qualquer ação exigir ≥ 3 cliques |
| Seleção de partida no conflito | Usuário aciona `EscolherPartida` no conflito | Verifica troca de prioridade de comando registrada no turno sem erro de console | Falha se estado após avanço divergir |

</frozen-after-approval>

## Code Map

- `app/ui/e2e/uj4-national-team.spec.ts` -- teste E2E cobrindo convite na Caixa, aceite, convocação na tela Seleção, avanço em data FIFA e relatório de `Delegacao` do auxiliar no clube
- `app/ui/e2e/two-click-rule.spec.ts` -- auditoria automatizada medindo cliques a partir do Início para escalar, responder Caixa, ver tabela, abrir ficha, salvar e avançar
- `app/ui/e2e/fixtures/uj4-near-callup.ts` -- utilitário determinístico de preparação/carregamento do cenário no navegador via fluxo real de `Novo Jogo` ou carga de fixture `.uaifoot` válido
- `tests/uj_core.rs` -- teste espelho de integração Rust validando `UJ-4` ponta a ponta no `engine` para isolar falhas de núcleo vs. UI

## Tasks & Acceptance

**Execution:**
- [ ] `tests/uj_core.rs` -- garantir cenário determinístico da `UJ-4` (convite por reputação, aceite, convocação e delegação ao auxiliar em conflito) -- servir de oráculo rápido antes do E2E no browser
- [ ] `app/ui/e2e/fixtures/uj4-near-callup.ts` -- preparar fixture reprodutível em `.uaifoot` com reputação próxima ao limiar da seleção-alvo -- evitar tempo longo de simulação no E2E
- [ ] `app/ui/e2e/uj4-national-team.spec.ts` -- automatizar convite na Caixa, aceite, convocação filtrada na tela Seleção, avanço e verificação da delegação ao auxiliar -- validar `UJ-4` no browser real
- [ ] `app/ui/e2e/two-click-rule.spec.ts` -- medir contagem de cliques a partir de `/` (Início) em 1366×768 para escalar, responder item, ver tabela, abrir ficha, salvar e avançar -- garantir regra dos 2 cliques do `0.1`

**Acceptance Criteria:**
- Given um save preparado com reputação próxima da exigida, when a suíte E2E executa em `app/ui/e2e/`, then o técnico recebe o convite da seleção na Caixa, aceita, convoca na tela Seleção, avança a data FIFA e visualiza o auxiliar técnico assumindo a partida do clube no conflito.
- Given a tela Início carregada em 1366×768, when o teste percorre as ações comuns (escalar, responder item da Caixa, ver tabela de competição, abrir ficha de atleta/clube, salvar e avançar), then cada ação é alcançada e executada em no máximo 2 cliques.

## Implementation Notes

## Spec Change Log

## Review Triage Log

## Design Notes

O helper de medição de cliques intercepta eventos reais de ponteiro no Playwright sobre um contador explícito resetado na tela Início antes de cada jornada auditada, garantindo que modais intermediários não mascarem cliques extras. O fixture de `UJ-4` é gerado deterministicamente via CLI (`uaifoot`) se ausente ou versionado em teste.

```ts
async function assertMaxClicksFromHome(page: Page, target: () => Promise<void>, max = 2) {
  let clicks = 0;
  await page.goto('/');
  await page.exposeFunction('__recordClick', () => { clicks += 1; });
  await target();
  expect(clicks).toBeLessThanOrEqual(max);
}
```

## Verification

**Commands:**
- `cargo test --test uj_core uj4` -- expected: jornada `UJ-4` passa no engine em modo determinístico
- `pnpm --filter @uaifoot/ui test:e2e uj4-national-team two-click-rule` -- expected: ambos os specs Playwright passam em 1366×768 sem erros de console
