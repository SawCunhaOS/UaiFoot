---
title: "Story 12.5: Tela Meu clube"
type: 'feature'
created: '2026-11-29'
status: 'ready-for-dev'
route: 'dispatch'
review_loop_iteration: 0
context:
  - '{project-root}/_bmad-output/implementation-artifacts/epic-12-context.md'
---

<frozen-after-approval reason="human-owned intent — do not modify unless human renegotiates">

## Intent

**Problem:** Sem uma visão unificada de estádio, obras, patrocínios, diretoria e troféus, o usuário não consegue operar a gestão estrutural e comercial do clube nem acompanhar metas de bônus no dia a dia.

**Approach:** Expor views puras em `uaifoot-engine` (`my_club.rs`, `home.rs`, `dto.rs` via `specta`), liberar `Meu clube` na sidebar do `AppShell.tsx` e construir a tela isolada em `app/ui/src/screens/meu-clube/` com acesso a ≤ 2 cliques e resumo de metas no `Início`.

## Boundaries & Constraints

**Always:**
- Ler estado apenas via `GameClient` e hooks em `app/ui/src/api/`, enviando comandos tipados (`SetSectorPrice`, `StartClubConstruction`, `RentStadium`, resposta de patrocínio) sem lógica de regra na UI.
- Reusar `PillTabs.tsx`, `MeterBar.tsx` (número + rótulo textual), `ConfirmDialog.tsx` (custo, prazo, queda de capacidade ou multa) e `ClubCrest.tsx` dentro do tema `#0F1512`/`#17201B` e acento `#4ADE80`.
- Garantir teclado completo (`shortcuts.ts`, `Esc` com retorno de foco), alvos ≥ 36 px (44 px primários), 1366×768 HiDPI sem scroll horizontal e textos em `app/ui/src/i18n/pt-BR/`.
- Separar troféus históricos do clube dos conquistados pelo técnico, exibindo estado vazio explicativo quando não houver troféus do técnico.

**Never:**
- Importar outras pastas de `screens/` ou computar projeções de público/bônus no TypeScript.
- Alterar `bindings.ts` manualmente (gerar exclusivamente via `uaifoot bindings`).

## I/O & Edge-Case Matrix

| Scenario | Input / State | Expected Output / Behavior | Error Handling |
|----------|--------------|---------------------------|----------------|
| Abertura de `Meu clube` | Usuário clica em Gestão -> `Meu clube` (≤ 2 cliques) | Exibe abas/seções de Estádio, Obras, Patrocínios, Diretoria e Troféus | N/A |
| Ajuste de preço `−/+` | Clique em `+` na arquibancada da Série A | Envia comando; atualiza ocupação, público projetado e renda por jogo | Toast i18n se limite excedido |
| Início de obra ou rescisão | Clique em iniciar obra ou rescindir patrocínio | `ConfirmDialog` exibe custo, prazo, impacto na capacidade ou multa antes de confirmar | Botão bloqueado se saldo insuficiente |
| Resumo no `Início` | Clube com meta ativa de patrocínio (ex.: G5) | Card no `Início` exibe meta, progresso e valor do bônus | Estado vazio discreto se sem metas |

</frozen-after-approval>

## Code Map

- `crates/engine/src/views/my_club.rs` -- view pura `MyClubView` (setores, projeções, obras, gramado, aluguel, patrocínios, diretoria, troféus)
- `crates/engine/src/views/home.rs` -- inclusão de `active_sponsor_goals` no `HomeView`
- `crates/engine/src/dto.rs` -- DTOs `specta` e sincronização para `app/ui/src/bindings.ts`
- `app/ui/src/layouts/AppShell.tsx` -- habilitação do item `Meu clube` no grupo Gestão
- `app/ui/src/router.tsx` -- rota `/meu-clube` e deep links para abas internas
- `app/ui/src/api/` -- hooks React Query de consulta e mutações de `Meu clube`
- `app/ui/src/screens/meu-clube/` -- componentes da tela (`Estádio`, `Obras`, `Patrocínios`, `Diretoria`, `Troféus`)
- `app/ui/src/screens/inicio/` -- card de metas de patrocínio no painel inicial
- `app/ui/src/i18n/pt-BR/` -- chaves de interface, rótulos acessíveis e mensagens de confirmação

## Tasks & Acceptance

**Execution:**
- [ ] `crates/engine/src/views/my_club.rs` -- montar `MyClubView` agregando `stadium`, `sponsorship`, `confidence` e galeria histórica × técnico -- centralizar leitura pura no engine
- [ ] `crates/engine/src/views/home.rs` -- expor metas de patrocínio com bônus e progresso no `HomeView` -- cumprir visibilidade imediata no `Início`
- [ ] `crates/cli/src/cmd_bindings.rs` -- regenerar `app/ui/src/bindings.ts` após atualizar `dto.rs` -- manter contrato tipado Rust/TS
- [ ] `app/ui/src/screens/meu-clube/` -- implementar tela com `PillTabs`, botões `−/+` por competição, `MeterBar`, `ConfirmDialog`, diretoria e troféus -- atender UX-DR48 e acessibilidade
- [ ] `app/ui/src/screens/inicio/` -- adicionar bloco de metas de patrocínio com link direto para `/meu-clube` -- manter navegação ≤ 2 cliques
- [ ] `app/ui/src/__tests__/` -- adicionar testes Vitest cobrindo renderização de setores, confirmação de obra, metas e estado vazio de troféus -- validar UI sem backend acoplado

**Acceptance Criteria:**
- Given a sidebar no marco `0.4`, when o usuário abre `Meu clube` (≤ 2 cliques), then a tela exibe setores com preço `−/+` por competição, ocupação, público projetado, renda/jogo, gramado, aluguel, obras disponíveis/em andamento, patrocínios (fixo, bônus por meta, pago e a conquistar), diretoria (perfil, confiança, metas) e troféus (históricos × técnico).
- Given contratos de patrocínio com metas ativas, when o usuário visualiza o `Início`, then as metas e seus respectivos bônus são exibidos de forma clara e acionável.

## Implementation Notes

## Spec Change Log

## Review Triage Log

## Design Notes

Toda alteração de preço ou confirmação de obra envia o comando via `GameClient.send(...)` e invalida as queries de `my_club` e `home`, mantendo a UI puramente declarativa sobre os DTOs gerados em `bindings.ts`.

```typescript
export interface SectorPriceRowDto {
  sector: SectorKind;
  ticketPriceCents: number;
  activeCapacity: number;
  projectedOccupancyBp: number;
  projectedAttendance: number;
  projectedRevenueCents: number;
}
```

## Verification

**Commands:**
- `cargo run -p uaifoot-cli -- bindings --check` -- expected: `app/ui/src/bindings.ts` sincronizado sem diffs
- `pnpm --dir app/ui test` -- expected: suíte Vitest passa incluindo testes de `meu-clube` e `inicio`
- `pnpm --dir app/ui build` -- expected: build Vite + TypeScript sem erros de tipo
