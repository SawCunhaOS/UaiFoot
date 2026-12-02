---
title: "Story 6.14: Configurações e Sobre"
type: 'feature'
created: '2026-11-29'
status: 'done'
followup_review_recommended: false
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

### 2026-12-02 — Review pass
- verdicts: 12 achados (agrupados por causa raiz; 4 camadas) — high 0, medium 10, low 1, false 0, maybe-false 1
- findings:
  - `[medium]` `[patch]` Pasta de saves/threads só valem após reiniciar, mas o toast diz "salvo" — `IoHandle::spawn` lê o diretório uma vez (`lib.rs`). Corrigir: avisar na UI que exige reinício.
  - `[medium]` `[patch]` `desktop-settings.json` corrompido é trocado por padrões e sobrescrito no próximo save — Corrigir: preservar o arquivo ruim como `.bak` e logar.
  - `[medium]` `[patch]` `SettingsStore::set_json` grava no disco antes de tomar o mutex (disco e memória divergem) — Corrigir: segurar o lock durante escrita e atribuição.
  - `[medium]` `[patch]` Validação frouxa: `saves_dir` sem checagem (absoluto/gravável), `threads` sem teto no Rust, `fontScale` sem faixa no worker; ordem IDB→WASM; leitura do IDB sem validar — Corrigir os limites e a ordem (WASM primeiro).
  - `[medium]` `[patch]` Slider de caos envia comando a cada tick e desabilita no meio do arrasto; `chaosDraft` nunca limpo — Corrigir: confirmar em pointerup/keyup, não desabilitar, limpar rascunho no erro.
  - `[medium]` `[patch]` Toggles de interrupção usam cache velho; tema/escala sem rollback; `update()` sobreposto perde mudança — Corrigir: ler dados frescos, reverter no erro, desabilitar controles durante a mutação.
  - `[medium]` `[patch]` Lacunas de teste: `send_command_json` do web com sessão ativa, merge real de `settings.update` (Tauri/Worker), round-trip das chaves de evento — Mutações nesses caminhos não quebram testes.
  - `[medium]` `[defer]` `threads` e `liveSpeed` persistidos sem consumidor — Consumo vem com 6.10 (avanço sem travar) e 7.7 (rodada ao vivo).
  - `[medium]` `[defer]` `settings_view` reimplementa replay de comandos; `Prioridade` inalcançável; `apply_user_command_dto` agora aplica `ResponderInbox`/`AvancarDia` sem teste — Refatorar com função de opções efetivas no core; cobrir quando essas telas existirem.
  - `[medium]` `[defer]` Repositório sem arquivo `LICENSE` e URL/licença fixas em i18n; sem teste de 1366×768 em Configurações — Confirmado: `ls LICENSE*` vazio, `Cargo.toml` só declara `license`. E2E de layout com o job de CI da 6.2.
  - `[maybe-false]` `[defer]` `target=_blank` pode não abrir o navegador no webview do Tauri — Verificar no app desktop; pode exigir plugin opener.
  - `[low]` `[reject]` Código morto em `EngineHandle`, a11y do slider, idioma único, tipo de `fontScale`, mensagem de erro genérica — Cosmético; sem dano demonstrado.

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

## Auto Run Result

Status: done
Review: 4 camadas (Blind Hunter, Edge Case Hunter, Verification Gap, Intent Alignment) em 2026-12-02; triagem no Review Triage Log.
Patches aplicados: todos os achados `patch` (ver log). Deferidos: itens `defer` do log (dependem de stories seguintes ou decisão de produto).
Verification: cargo fmt/clippy --workspace -D warnings, cargo test --workspace (561 ok), bindings --check, app/src-tauri clippy+test (19 ok), tsc, eslint, vitest (138 ok).
Follow-up review recommended: false — nenhum achado high; os patches medium foram aplicados e testados.
Residual risks: pack padrão não empacotado (defer), threads/liveSpeed sem consumidor (defer), tempo de 3 s do new_game não medido.
