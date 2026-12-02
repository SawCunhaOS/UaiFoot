---
title: "Story 6.14: Configurações e Sobre"
type: 'feature'
created: '2026-11-29'
status: 'in-review'
baseline_revision: 'd89b1ab1e0cccc4374b710aac0f9f1f172b6a3e6'
route: 'dispatch'
review_loop_iteration: 0
context:
  - '{project-root}/_bmad-output/implementation-artifacts/epic-6-context.md'
---

<frozen-after-approval reason="human-owned intent — do not modify unless human renegotiates">

## Intent

**Problem:** O jogador precisa consultar parâmetros fixos da carreira, alterar preferências ajustáveis da simulação e ajustar opções globais da plataforma sem confundir escopos nem exibir opções desktop no navegador.

**Approach:** Separar na tela `Configurações` os três níveis (fixas de leitura, ajustáveis via `UserCommand::DefinirOpcao` e globais via `GameClient.settings`) e entregar a tela `Sobre` com metadados reais de build e pack.

## Boundaries & Constraints

**Always:**
- Três grupos claros em `configuracoes/`: fixas do save (`pack`, `seed`, `modo`, `seleção-alvo`) somente leitura; ajustáveis (`VAR`, `nível de caos`, `o que interrompe`, `autosave`) enviadas por `UserCommand::DefinirOpcao`; globais (`idioma`, `tema`, `escala de fonte`, `velocidade da rodada ao vivo`, `nº de threads`, `pasta de saves`) via `GameClient.settings`.
- No navegador, ocultar `nº de threads` e `pasta de saves` e persistir globais no armazenamento local do Worker.
- Aplicar tema e escala de fonte imediatamente sem perder paridade nem causar scroll horizontal em `1366×768`.

**Never:**
- Permitir edição de `seed`, `pack`, `modo` ou `seleção-alvo` após `new_game`.
- Acessar `localStorage` ou `@tauri-apps/*` diretamente dentro de `src/screens/configuracoes/` ou `src/screens/sobre/`.


**Decision (Licença em Sobre):** Exibir a licença oficial `MIT OR Apache-2.0` na tela `Sobre`, alinhada ao `Cargo.toml` e ao arquivo `LICENSE`.

## I/O & Edge-Case Matrix

| Scenario | Input / State | Expected Output / Behavior | Error Handling |
|----------|--------------|---------------------------|----------------|
| Configurações com save ativo | Plataforma desktop e save carregado | Exibe os 3 níveis; editar VAR/caos/interruptores/autosave envia `DefinirOpcao`; globais atualizam `settings` | Erro ao salvar `settings` exibe toast i18n |
| Configurações no navegador | `WorkerClient` ativo com ou sem save | Oculta `nº de threads` e `pasta de saves`; sem save ativo mostra só globais; Worker persiste globais | N/A |
| Escala de fonte e tema | Alternar claro/escuro e escala maior em `1366×768` | `ThemeProvider` atualiza tokens CSS imediatamente sem scroll horizontal | N/A |
| Tela Sobre | Qualquer plataforma | Mostra versão do app, `pack_id`, licença escolhida e link do repositório | Se sem pack ativo, indica `pack_id` padrão/nenhum |

</frozen-after-approval>


## Code Map

- `crates/engine/src/views/career.rs` -- `SettingsView` com opções fixas (`FixedSaveOptions`) e ajustáveis (`SaveOptions`) do save atual
- `app/src-tauri/src/settings.rs` -- leitura e gravação atômica de `GlobalSettings` em arquivo de configuração do desktop (`threads`, `savesDir`, tema, fonte, idioma, velocidade)
- `app/ui/src/client/GameClient.ts` & `app/ui/src/client/WorkerClient.ts` -- contrato `GameClient.settings` (`get`, `update`, `capabilities`) e persistência local no Worker
- `app/ui/src/screens/configuracoes/ConfiguracoesScreen.tsx` -- formulário dos 3 níveis com ocultação condicional por capacidade da plataforma
- `app/ui/src/screens/sobre/SobreScreen.tsx` -- versão, `pack_id`, licença e link do repositório
- `app/ui/src/i18n/pt-BR/settings.json` -- rótulos dos três níveis de configuração e tela Sobre

## Tasks & Acceptance

**Execution:**
- [ ] `crates/engine/src/views/career.rs` & `app/ui/src/bindings.ts` -- expor opções fixas e ajustáveis do save atual via `specta` e validar `UserCommand::DefinirOpcao` -- garantir fonte única no motor
- [ ] `app/src-tauri/src/settings.rs` & `app/ui/src/client/WorkerClient.ts` -- implementar persistência de `GlobalSettings` no desktop e no armazenamento do Worker com capabilities de plataforma -- separar globais do estado de simulação
- [ ] `app/ui/src/screens/configuracoes/ConfiguracoesScreen.tsx` & `app/ui/src/screens/sobre/SobreScreen.tsx` -- construir telas com os 3 níveis, ocultação web de threads/pasta e informações de Sobre -- cumprir FR-36 e UX-DR41
- [ ] `app/ui/src/__tests__/configuracoes.test.tsx` -- testar desktop vs. navegador, envio de `DefinirOpcao`, leitura de fixas e tela Sobre -- cobrir matriz I/O

**Acceptance Criteria:**
- Given a tela de configurações, when abre com um save carregado, then mostra fixas do save (pack, seed, modo, seleção-alvo) só para leitura, ajustáveis (VAR, nível de caos, o que interrompe, autosave) enviando `DefinirOpcao` e globais via `GameClient.settings` (idioma, tema, escala de fonte, velocidade da rodada ao vivo, nº de threads, pasta de saves).
- Given o navegador, when a tela de configurações abre, then nº de threads e pasta de saves não aparecem e as globais ficam no armazenamento local do Worker.
- Given a tela Sobre, when abre, then mostra versão, `pack_id`, licença e o link do repositório.

## Implementation Notes

## Spec Change Log

## Review Triage Log

## Design Notes

`GameClient.settings` expõe flags de capacidade (`supportsThreads`, `supportsCustomSavesDir`) para que a UI permaneça agnóstica de plataforma sem checar `window.__TAURI__`.

```ts
export interface GlobalSettings {
  language: 'pt-BR'; theme: 'dark' | 'light'; fontScale: 1 | 1.125 | 1.25;
  liveSpeed: 1 | 2 | 4; threads?: number; savesDir?: string;
}
```

## Verification

**Commands:**
- `cargo test -p uaifoot-desktop settings` -- expected: persistência de `GlobalSettings` e `UserCommand::DefinirOpcao` passam
- `pnpm --filter @uaifoot/ui test configuracoes` -- expected: renderização dos 3 níveis, ocultação no navegador e tela Sobre passam
