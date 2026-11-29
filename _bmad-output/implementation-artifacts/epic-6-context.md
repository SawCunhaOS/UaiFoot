# Epic 6 Context: Jogar a carreira no navegador e no desktop

<!-- Compiled from planning artifacts. Edit freely. Regenerate with compile-epic-context if planning docs change. -->

## Goal

Entregar a carreira jogável no navegador e no desktop (Windows e Linux) sobre uma única UI React e o motor determinístico em Rust, cobrindo novo jogo, ficha do técnico, propostas, ciclo diário (Início, Caixa de entrada, Calendário e avanço assíncrono), saves intercambiáveis, configurações, fim de temporada, demissão, relatório de bug e execução offline, com paridade bit a bit entre plataformas.

## Stories

- Story 6.1: App nas duas plataformas com `GameClient`
- Story 6.2: Tokens, temas e tipografia
- Story 6.3: Layout de gestão, navegação e atalhos
- Story 6.4: Componentes de identidade visual
- Story 6.5: Componentes de interação e feedback
- Story 6.6: Assistente de novo jogo e ficha do técnico
- Story 6.7: Início
- Story 6.8: Propostas e escolha do clube
- Story 6.9: Caixa de entrada
- Story 6.10: Avançar o tempo sem travar a UI
- Story 6.11: Calendário
- Story 6.12: Salvar e carregar no desktop
- Story 6.13: Salvar e carregar no navegador
- Story 6.14: Configurações e Sobre
- Story 6.15: Fim de temporada e demissão
- Story 6.16: Erros tratados e relatório de bug
- Story 6.17: Site offline, seguro e versionado
- Story 6.18: Jornadas UJ-1, UJ-3 e UJ-5 de ponta a ponta

## Requirements & Constraints

- **Paridade e saves portáveis:** navegador (2 últimas versões de Chrome, Firefox e Safari) e desktop (`WebView2` no Windows 10+, `WebKitGTK 4.1` no Linux) exibem a mesma UI; saves `.uaifoot` exportados numa plataforma abrem na outra no mesmo dia e com o mesmo hash `blake3`.
- **Novo jogo, ficha e propostas:** assistente em etapas com seed `u64` informada ou gerada pelo host, modo carreira ou livre, 30 pontos em 6 atributos (1–20) e `PrevisaoReputacao` do motor; sem passado, as 3–5 propostas vêm de Série D e estaduais (aceitar, negociar ou recusar todas e aguardar nova leva).
- **Avanço, urgências e persistência:** avançar dia a dia ou até o próximo jogo nunca trava a UI, cancela entre dias, bloqueia com urgentes pendentes e para em interruptores rumo à Caixa de entrada; autosaves não pausam o jogo (2 últimos no desktop), `.uaifoot` importado é entrada não confiável e `format_version` diferente em `0.x` exibe erro claro sem travar.
- **Desempenho, segurança e offline:** novo jogo ≤ 3 s e carga ≤ 2 s no desktop (memória ≤ 1 GB nativo, ≤ 512 MB Worker); zero `fetch` externo, CSP `script-src 'self' 'wasm-unsafe-eval'` sem `unsafe-inline`, Service Worker em `/vX.Y.Z/` ativado só após reload confirmado, e relatório de bug `.zip` (último autosave + log de replay + log `tracing`).
- **Escopo do marco `0.1`:** não exibir caixa, folha, salários de atletas, satisfação, propostas de mercado, marcação de amistosos nem seções Treinos (`0.2`), Contratações (`0.3`), Meu clube (`0.4`) e Editor (`1.0.0`).

## Technical Decisions

- **Fronteira `GameClient` (`app/ui`):** React 19.3, TypeScript `strict`, Vite 8 (`base: './'`), TanStack Router/Query e Zustand (só estado efêmero) usam apenas `src/client/GameClient.ts` (`jogo`, `saves`, `settings`) via `TauriClient.ts` (`invoke`) e `WorkerClient.ts` (`postMessage`). Rotas em `src/screens/*` nunca importam outra tela nem `@tauri-apps/*`, Worker, `localStorage` ou IndexedDB (regra de lint).
- **Views, DTOs e `specta`:** Views puras em `crates/engine/src/views/{home.rs, inbox.rs, calendar.rs, career.rs}` (`uaifoot-engine`); UI nunca calcula regra. Ambos os transportes trafegam a mesma string `serde_json` (`camelCase`, enums `tag = "type", content = "data"`, `u64` string, `Money(i64)` em centavos `< 2^53`, mapas como pares/chaves string, `None` → `null`). Tipos em `app/ui/src/bindings.ts` gerados por `specta`/`specta-typescript` e checados no CI.
- **Hosts fora da thread de UI:** `app/src-tauri/src/{engine_thread.rs, io_thread.rs, settings.rs, commands.rs, bug_report.rs}` isola o motor, grava saves com temporário + `sync_all` + `rename` e usa `capabilities/default.json` mínimas. Na web, `crates/web` (`uaifoot-web`, `wasm32` single-thread com `panic_guard.rs` e `log_buffer.rs`) roda em `worker.ts`, dono único do IndexedDB (`idbStorage.ts`) com transação única, Web Locks por save e `navigator.storage.persist()`.
- **Comandos, opções e i18n:** opções fixas e ficha entram em `new_game`; clube no dia 0, respostas a `InboxItemId` e ajustes (`UserCommand::DefinirOpcao`) vão via `send`, invalidando TanStack Query por dia em `engine::run_until` (`src/api/useAdvance.ts`); globais ficam em `GameClient.settings`. Eventos trazem só IDs/números; frases vêm de `src/i18n/pt-BR/*.json` com variação em `src/i18n/textRng.ts`.

## UX & Interaction Patterns

- **Tokens e tipografia (`src/theme/tokens.ts`):** tema escuro (`#0F1512`/`#17201B`/`#1E2A23`, bordas `#2A3830`/`#22302A`, texto `#E8EFEA`/`#9FB0A5`, acento `#4ADE80`, âmbar `#F5B841`, vermelho `#F87171`, azul `#93C5FD`) e tema claro nos mesmos papéis semânticos, ambos AA no axe. Fontes locais `public/fonts/{Inter,SpaceGrotesk}` com escala ajustável sem scroll horizontal em `1366×768` até HiDPI.
- **Shell, rotas e atalhos:** `AppShell.tsx` (sidebar Principal/Time/Mundo/Gestão; topo com clube/temporada, data, próximo compromisso, `?` e Avançar) e `MatchShell.tsx`; ações comuns a ≤ 2 cliques e deep links (`router.tsx`). Atalhos em `src/shortcuts.ts` (`Espaço`, `Esc`, `1–0`, `?` em `ShortcutsHelpModal.tsx`), inativos em campos de texto.
- **Componentes e acessibilidade:** `KitSvg.tsx`, `ClubCrest.tsx` (`Escudo::Pack | Gerado`) e `CountryFlag.tsx`; `PillTabs.tsx` (ARIA tabs), `MeterBar.tsx` (valor + rótulo textual), `ConfirmDialog.tsx` (efeito/multa + trap/retorno de foco), `InboxCard.tsx`, `ToastBanner.tsx`, `ProgressModal.tsx`, `AttributeTooltip.tsx`, `TutorialCoachmark.tsx` e `ErrorReportScreen.tsx`. Alvos ≥ 36 px (≥ 44 px principais), foco `#4ADE80` e pt-BR coloquial de boleiro sem regionalismos.

## Cross-Story Dependencies

- **Ordem interna (`6.1..6.18`):** `6.1` e `6.2` habilitam `6.3`, `6.4` e `6.5`. Com shell e componentes prontos, rodam em paralelo novo jogo (`6.6` → `6.8` → `6.7`), rotina diária (`6.9`, `6.10`, `6.11`), saves (`6.12`, `6.13`), suporte/transições (`6.14`, `6.15`, `6.16`) e offline/CSP (`6.17`). `6.18` fecha o épico validando `UJ-1`, `UJ-3` e `UJ-5` em `1366×768` via Playwright e `tauri-driver` com axe e teclado.
- **Interfaces externas:** consome `uaifoot-{rules,core,pack,save,engine}` e `data/sample/` dos Épicos 1–5; entrega `AppShell`, `MatchShell`, `GameClient` e componentes ao Épico 7 (Elenco, Tática, botões tática/ao vivo do Início e partida), ao Épico 8 (mundo, ticker e `Ctrl+K`) e ao release web do Épico 9.
