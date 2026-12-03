---
title: "Story 8.0: Adequação e modernização da UI/UX"
type: 'feature'
created: '2026-12-03'
status: 'ready-for-dev'
route: 'dispatch'
review_loop_iteration: 0
context:
  - '{project-root}/_bmad-output/implementation-artifacts/epic-8-context.md'
  - '{project-root}/_bmad-output/planning-artifacts/ux-designs/ux-UaiFoot-2026-12-03/EXPERIENCE.md'
  - '{project-root}/_bmad-output/planning-artifacts/ux-designs/ux-UaiFoot-2026-12-03/DESIGN.md'
  - '{project-root}/_bmad-output/planning-artifacts/ux-designs/ux-UaiFoot-2026-12-03/AUDITORIA.md'
---

<frozen-after-approval reason="human-owned intent — do not modify unless human renegotiates">

## Intent

**Problem:** No celular o menu de 232 px esmaga o conteúdo; o desktop não cria jogo sem `UAIFOOT_PACKS_DIR`; Configurações, Propostas e Caixa têm falhas; a interface está distante do protótipo (ver `AUDITORIA.md`).

**Approach:** Visual minimalista, de uso rápido, nos tons do clube (UX-DR61–63; referência: protótipo). Corrigir os bloqueadores e adaptar o único `app/ui` às três faixas do AD-28, aplicando o contrato `DESIGN.md`/`EXPERIENCE.md`, sem mudar regras de jogo.

## Boundaries & Constraints

**Always:**
- Um só `app/ui`; mesmas rotas e hooks; arranjo por CSS sempre que possível.
- Textos em `i18n/pt-BR`; tokens em `theme/tokens.ts`; ícones SVG locais.
- Incluir as telas entregues pelo Epic 7 (ficha em gaveta, tática, partida), não só as auditadas.

**Never:**
- Dependência nova de UI ou de ícones.
- Regra de jogo calculada na UI; mudança em `SimState` ou `format_version`.
- Esconder conteúdo com `overflow` para passar no teste.

## I/O & Edge-Case Matrix

| Scenario | Input / State | Expected Output / Behavior | Error Handling |
|----------|--------------|---------------------------|----------------|
| Desktop recém-aberto | Sem `UAIFOOT_PACKS_DIR`, diretório qualquer | Novo jogo usa o pack empacotado | Pack ilegível: erro explica como resolver |
| Celular | 360×800, só toque | Barra inferior, Avançar fixo, nada cortado | N/A |
| Paisagem | 844×390 | Conteúdo rola; navegação não cobre a ação principal | N/A |
| Aceitar uma proposta | Outras ainda no prazo | Recusadas com motivo correto | N/A |
| Tema do clube | Clube colorido ou preto e branco, escuro e claro | Tons suaves com contraste ≥ 4,5:1 | Clube sem cores: tema padrão |
| Movimento reduzido | `prefers-reduced-motion` | Sem transições | N/A |

</frozen-after-approval>

## Code Map

- `app/src-tauri/{tauri.conf.json,src/commands.rs}` -- pack como recurso; `read_pack` com override por ambiente
- `app/ui/src/theme/{tokens.ts,global.css}` -- faixas, movimento, formulários, `.uaifoot-dl`
- `app/ui/src/layouts/AppShell.tsx`, `app/ui/src/nav/sections.ts` -- barra lateral/inferior, Avançar fixo, ícones, seções prontas
- `app/ui/src/screens/` -- configurações, propostas, inbox, início, tela inicial, novo jogo, elenco, calendário
- `app/ui/src/i18n/pt-BR/{inbox,inicio}.json` -- motivo da recusa e textos do feed
- `crates/engine/src/views/` -- apenas se o motivo da recusa não chegar na View
- `app/ui/e2e/`, `.github/workflows/ci.yml` -- tamanhos do AD-28, alcance dos controles, screenshots, desktop sem variável

## Tasks & Acceptance

**Execution (nesta ordem):**
- [ ] Pack empacotado no Tauri e e2e desktop sem `UAIFOOT_PACKS_DIR`
- [ ] Configurações, Propostas, Caixa, textos do feed, competições repetidas (investigar causa)
- [ ] Faixas, shell responsivo, ícones SVG, menu só com telas prontas
- [ ] Elenco, Calendário, gaveta, tática e partida na faixa de celular
- [ ] Início, tela inicial, formulários, movimento e esqueletos conforme `mockups/inicio.html`
- [ ] Tema derivado do clube em `theme/` (cores vindas de View do engine; expor se faltar), com teste de contraste para todos os clubes do pack
- [ ] Tipografia, espaços, cartões de tabela e calendário conforme `DESIGN.md` (UX-DR64)
- [ ] axe nos dois temas e jornadas em WebKit com perfil de iPhone no CI; nomes acessíveis e áreas roláveis focáveis (UX-DR65)
- [ ] Varredura automática de todos os estados (abas, diálogos, fichas, partida): texto cortado, fora do quadro, sobreposto, seletor truncado, nos três alvos: celular, web desktop e desktop (UX-DR66)
- [ ] Testes de alcance e screenshot no CI, incluindo texto < 11 px, texto cortado e alvos < 44 px no celular

**Acceptance Criteria:**
- Given o desktop sem `UAIFOOT_PACKS_DIR`, when cria um jogo, then a carreira é criada.
- Given 360×800, 390×844, 844×390, 768×1024 e 1366×768, when percorre as telas só com toque, then nada fica cortado ou fora de alcance e valores não quebram linha.
- Given uma proposta recusada ao assinar com outro clube, when vê a Caixa, then o motivo está correto.
- Given o menu, when uma seção não tem tela, then ela não aparece.
- Given o contrato de UX, when a story fecha, then UX-DR53–60 estão atendidos e verificados no CI.
- Given qualquer tela, when medida em 360×800 e 1366×768, then não há texto abaixo de 11 px, texto cortado nem alvo abaixo de 44 px no celular (UX-DR64).
- Given as telas nos temas escuro e claro, when o axe roda (WCAG 2 A e AA), then não há violações.
- Given cada aba, diálogo, ficha e estado de partida, when medido nos tamanhos do AD-28, then não há texto cortado, fora do quadro ou sobreposto (UX-DR66).
- Given uma carreira em um clube, when vê as telas nos dois temas, then os tons seguem o clube com contraste AA.

## Implementation Notes

## Spec Change Log

## Review Triage Log

## Design Notes

A story é grande. Se não couber em uma execução, dividir na ordem das tarefas (bloqueadores, shell, telas, acabamento) sem mudar os critérios.

## Verification

**Commands:**
- `pnpm --dir app/ui test && pnpm --dir app/ui typecheck && pnpm --dir app/ui lint` -- expected: sem falhas
- `pnpm --dir app/ui test:e2e` -- expected: jornadas passam nos tamanhos do AD-28
- `cargo test --workspace` -- expected: sem falhas

**Manual:** conferir em um celular real (Android e iOS), com TalkBack e VoiceOver, e no binário desktop aberto fora do repositório.
