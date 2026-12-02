---
title: "Story 6.11: Calendário"
type: 'feature'
created: '2026-11-29'
status: 'done'
followup_review_recommended: false
baseline_revision: 'c732184bd4fa7f4296ccd5c8cf0c8c974e18260b'
route: 'dispatch'
review_loop_iteration: 0
context:
  - '{project-root}/_bmad-output/implementation-artifacts/epic-6-context.md'
---

<frozen-after-approval reason="human-owned intent — do not modify unless human renegotiates">

## Intent

**Problem:** O técnico precisa visualizar jogos futuros, datas FIFA e prazos da temporada para planejar rodízio e preparação antes de avançar os dias.

**Approach:** Expor projeção pura em `crates/engine/src/views/calendar.rs` via `GameClient` e renderizar a grade mensal Dom–Sáb com navegação por teclado em `app/ui/src/screens/calendario/`.

## Boundaries & Constraints

**Always:**
- Todos os jogos, datas FIFA e prazos vêm exclusivamente do DTO de `uaifoot-engine` em `app/ui/src/bindings.ts` (`specta`).
- Manter paridade visual e funcional entre desktop e navegador, zero cálculos de regra na UI e rótulos textuais na legenda (não só cor).
- Navegação por teclado completa (setas/Tab/Enter entre dias e meses) em `1366×768` sem scroll horizontal, alvos ≥ 36 px e foco `#4ADE80`.
- Todas as strings visíveis em `app/ui/src/i18n/pt-BR/*.json`.

**Never:**
- Importar outra tela, `@tauri-apps/*`, Worker ou `IndexedDB` dentro de `src/screens/calendario/`.
- Exibir marcação de amistosos (fora do escopo do marco `0.1`).
- Usar `float`, `HashMap` ou I/O na view Rust.

## I/O & Edge-Case Matrix

| Scenario | Input / State | Expected Output / Behavior | Error Handling |
|----------|--------------|---------------------------|----------------|
| Mês com jogos e marcos | `CalendarView` para mês corrente e filtro `MeuClube` | Grade Dom–Sáb destaca partidas, Data FIFA e prazos; lista exibe próximos compromissos | N/A |
| Jogo condicional | Chave de mata-mata ainda indefinida no filtro | Exibe marcador "se classificar" na data prevista sem inventar adversário | N/A |
| Seleção de dia e teclado | Clique ou `Enter`/setas em dia da grade; filtro `Todas` | Painel lateral detalha eventos do dia; troca de mês recalcula grade sem perder foco | N/A |
| Mês sem eventos ou sem clube | Técnico desempregado ou mês de férias | Grade vazia válida com legenda textual e lista vazia com estado explicativo i18n | Fallback i18n sem erro |

</frozen-after-approval>

## Code Map

- `crates/engine/src/views/calendar.rs` -- `CalendarView`, `CalendarDayEntry`, `UpcomingCommitment`, filtro `MeuClube` vs. `Todas`, projeção determinística de jogos, "se classificar", datas FIFA e prazos de meta
- `crates/engine/src/dto.rs` -- inclusão dos parâmetros e DTO de `CalendarView` com `specta::Type`
- `app/ui/src/bindings.ts` -- tipos TypeScript gerados pelo CI/CLI para `CalendarView`
- `app/ui/src/api/useGameQuery.ts` -- hook de leitura de calendário por `(ano, mes, escopo)` invalidado após `run_until`/`send`
- `app/ui/src/screens/calendario/CalendarioScreen.tsx` -- grade Dom–Sáb, seletor de filtro, legenda textual por tipo, detalhe do dia e painel "Próximos compromissos"
- `app/ui/src/i18n/pt-BR/calendar.json` -- textos de meses, dias da semana, tipos de evento e estado vazio

## Tasks & Acceptance

**Execution:**
- [ ] `crates/engine/src/views/calendar.rs` -- implementar projeção mensal `CalendarView` com suporte a escopo, jogos confirmados, condicionais ("se classificar"), datas FIFA e prazos de meta -- centralizar lógica de datas no motor
- [ ] `crates/engine/src/dto.rs` & `app/ui/src/bindings.ts` -- expor `CalendarScope` e `CalendarView` via `specta` -- manter contrato tipado entre Rust e React
- [ ] `app/ui/src/screens/calendario/CalendarioScreen.tsx` -- implementar grade Dom–Sáb, filtro "Meu clube / Todas as competições", legenda com texto, painel de detalhe do dia, "Próximos compromissos" e navegação por teclado entre meses e células -- cumprir UX-DR28 e acessibilidade AA
- [ ] `app/ui/src/__tests__/calendario.test.tsx` -- testar filtro, detalhe do dia, "se classificar", navegação por teclado e zero violações axe -- cobrir matriz I/O

**Acceptance Criteria:**
- Given a tela Calendário, when abre, then mostra grade mensal Dom–Sáb com filtro "Meu clube / Todas as competições", legenda por tipo com texto (competições, Data FIFA, prazos), detalhe do dia ao clicar e a lista "Próximos compromissos" (jogos, "se classificar", data FIFA, prazos de meta).
- Given o foco na grade ou controles de mês, when o usuário navega por teclado, then a troca de meses e seleção de dias funcionam integralmente sem ponteiro.

## Implementation Notes

## Spec Change Log

## Review Triage Log

### 2026-12-02 — Review pass
- verdicts: 10 achados (agrupados por causa raiz; 4 camadas) — high 0, medium 7, low 3, false 0, maybe-false 0
- findings:
  - `[medium]` `[patch]` Amistosos (`fase: None`) entram como "Jogo de competição", contra o `Never` da spec — 2 camadas. Excluir amistosos da projeção e testar.
  - `[medium]` `[patch]` Regras do motor sem teste: data garantida vs "se classificar", próximos compromissos (corte de 10, ordem, passados), ano seguinte/ano+2/mês passado, prazo da meta com N>1, placar de jogo disputado — Mutações passam.
  - `[medium]` `[patch]` Estado de erro é beco sem saída; navegação/clique sobre grade provisória; foco puxado de volta; mudança de mês por teclado separa foco de seleção — UI.
  - `[medium]` `[patch]` Hosts: `calendar_json` nunca executado em teste (web/Tauri/worker); `{}` padrão inválido no motor (`scope` sem `serde(default)`); calendário não verificado após avançar — Paridade.
  - `[low]` `[patch]` Pênaltis perdidos no placar; Dezembro/9999 erra; `GameClient.jogo.calendar` opcional sem motivo; import malformado em contract.test; estados sem jogo/Hoje/mês vazio sem teste — Correções pequenas.
  - `[medium]` `[defer]` Prazo da meta pode aparecer tarde quando há rodada sem sorteio antes — Exige prazo provisório no motor.
  - `[medium]` `[defer]` Técnico só de seleção é tratado como sem clube em "meu clube" — Escopo de seleção; story futura.
  - `[medium]` `[defer]` "Todas as competições" sem agrupamento; custo de montar `upcoming` do mundo inteiro; erros do calendário classificados como serialização no host — Forma da visão e desempenho com packs reais.
  - `[low]` `[defer]` Sem checagem em navegador real (1366×768, contraste, alvos); a11y da grade (Home/End, aria-live) — Cobrir em e2e (6.18).
  - `[low]` `[reject]` Reservas continentais fora da visão mensal; só o prazo da meta como "prazo da temporada"; cor de seleção igual à de foco — Sem dano demonstrado.

## Design Notes

A view recebe `(year, month, scope)` e devolve apenas IDs, datas `Date` e tipos enumerados para a UI formatar via `pt-BR/calendar.json`, preservando determinismo e paridade.

```rust
pub enum CalendarScope { MyClub, AllCompetitions }
pub enum CommitmentKind { Match, ConditionalMatch, FifaDate, BoardDeadline }
pub struct CalendarView {
    pub year: i32, pub month: u8, pub scope: CalendarScope,
    pub days: Vec<CalendarDayEntry>, pub upcoming: Vec<UpcomingCommitment>,
}
```

## Verification

**Commands:**
- `cargo test -p uaifoot-engine calendar` -- expected: testes de `CalendarView`, filtro e entradas condicionais passam sem warnings
- `pnpm --filter @uaifoot/ui test calendario` -- expected: testes Vitest de grade Dom–Sáb, teclado e acessibilidade axe passam

## Referência Visual do Protótipo (`Docs/prototipo-final-uaifoot.html`)
- Layout em duas colunas: grade mensal Dom–Sáb com indicação visual de dias livres, filtros (`Todos / Competições / Só Amistosos`), navegação entre meses + botão `Hoje` e legenda por tipo; coluna lateral com **Detalhe do Dia selecionado** (escudos, estádio, placar, ação direta para marcar amistoso no 0.2+) e lista **Próximos compromissos** sincronizada ao clique com a grade.

## Auto Run Result

Status: done
Review: 4 camadas em 2026-12-02; triagem no Review Triage Log.
Patches aplicados: amistosos fora da visão mensal; testes das regras do motor; erro com saída, navegação sobre dados provisórios, foco/seleção por teclado; testes de `calendar_json` nos hosts; pênaltis no placar e ajustes menores.
Deferidos: prazo provisório da meta, técnico só de seleção, agrupamento/desempenho de "Todas as competições", classificação de erros do calendário nos hosts, verificação em navegador real e a11y da grade.
Verification: clippy (lib/bins/tests/benches) -D warnings, cargo test --workspace --lib --bins --tests (605 ok), bindings --check, app/src-tauri (27 ok), eslint src, tsc e vitest (226 ok) sobre a árvore do commit isolada. Gates feitos com a story 6.18 em andamento no mesmo diretório; `crates/engine/examples/` (6.18) ficou fora.
Follow-up review recommended: false.
Residual risks: o prazo da meta conta amistosos (como o core) e pode cair em dia sem jogo visível; sem teste em navegador real.
