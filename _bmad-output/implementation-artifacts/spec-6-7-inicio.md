---
title: "Story 6.7: Início"
type: 'feature'
created: '2026-11-29'
status: 'done'
followup_review_recommended: false
baseline_revision: 'cb049842b69a7804d13fccc7868ff81a4e3bc39c'
route: 'dispatch'
review_loop_iteration: 0
context:
  - '{project-root}/_bmad-output/implementation-artifacts/epic-6-context.md'
---

<frozen-after-approval reason="human-owned intent — do not modify unless human renegotiates">

## Intent

**Problem:** Ao carregar um save ou encerrar um dia, o técnico precisa de uma tela central concisa que responda imediatamente quem enfrenta a seguir, como está sua confiança, sua posição na tabela e os acontecimentos recentes.

**Approach:** Criar a tela `app/ui/src/screens/inicio/` consumindo `HomeView` de `crates/engine/src/views/home.rs` via TanStack Query (`GameClient.jogo.view`), compondo `ClubCrest`, `MeterBar`, `ZoneBadge` e `FeedTicker` dentro do `AppShell`.

## Boundaries & Constraints

**Always:** Renderizar todos os dados exclusivamente a partir de `HomeView` em `bindings.ts`; exibir Próximo jogo (adversário com escudo, data, hora, estádio, competição/rodada), Confiança (diretoria e torcida com valor, rótulo textual e meta curta ativa), Sua posição, mini-tabela da competição principal com link "Ver todas" e Feed do mundo com tags; manter layout sem scroll horizontal em `1366×768` e contraste AA.

**Never:** Exibir no marco `0.1` caixa, folha salarial, salário de atletas, satisfação ou propostas de mercado; renderizar botões funcionais de "Ajustar tática" ou "Rodada ao vivo" antes das Stories 7.4 e 7.7; calcular classificação ou textos de notícia fora do motor/i18n.

## I/O & Edge-Case Matrix

| Scenario | Input / State | Expected Output / Behavior | Error Handling |
|----------|--------------|---------------------------|----------------|
| Save com próximo jogo | `HomeView` com `proximoJogo: Some(...)`, confiança, mini-tabela e feed | Cards visíveis com escudo, hora/estádio, barras de confiança, meta curta e tags do feed | N/A |
| Sem partida marcada | `proximoJogo: null` (ex.: pós-temporada ou pré-estreia) | Card Próximo jogo exibe estado vazio i18n sem quebrar o grid | N/A |
| Técnico desempregado | `clubeAtual: null` durante carreira ativa | Oculta card de confiança do clube e orienta para Caixa/Propostas | N/A |
| Erro ao consultar view | `GameClient.jogo.view('Home')` retorna `EngineError` | Exibe estado de erro recuperável sem tela branca | Banner i18n com opção de relatório |

</frozen-after-approval>

## Code Map

- `crates/engine/src/views/home.rs` -- struct `HomeView`, projeção de próximo jogo, confiança, mini-tabela e últimos eventos
- `app/ui/src/screens/inicio/InicioScreen.tsx` -- página principal do Início integrada ao `AppShell`
- `app/ui/src/screens/inicio/NextMatchCard.tsx` -- resumo do próximo jogo (escudo, data/hora, estádio, competição/rodada)
- `app/ui/src/screens/inicio/ConfidenceCard.tsx` -- barras de diretoria e torcida (`MeterBar`) mais meta curta ativa
- `app/ui/src/screens/inicio/MiniStandingsCard.tsx` -- recorte da tabela principal destacando o clube e ação "Ver todas"
- `app/ui/src/components/FeedTicker.tsx` -- lista de notícias do mundo com tags e texto composto via `src/i18n/textRng.ts`

## Tasks & Acceptance

**Execution:**
- [ ] `crates/engine/src/views/home.rs` -- garantir em `HomeView` todos os campos necessários (próximo jogo, confiança, meta ativa, linha/mini-tabela, eventos com IDs) sem expor finanças/mercado no `0.1` -- manter contrato único via `specta`
- [ ] `app/ui/src/screens/inicio/InicioScreen.tsx` -- montar grade responsiva com Próximo jogo, Confiança, Sua posição + mini-tabela ("Ver todas") e Feed do mundo -- cumprir UX-DR26 e `1366×768`
- [ ] `app/ui/src/api/useHomeView.ts` -- criar hook TanStack Query invalidado por dia após `advance`/`run_until` -- manter dados sempre sincronizados
- [ ] `app/ui/src/__tests__/inicio.test.tsx` -- testar presença de todos os blocos, ausência de caixa/folha/salário/satisfação/mercado e estado sem jogo marcado -- assegurar escopo `0.1`

**Acceptance Criteria:**
- Given um save em andamento, when o Início abre, then exibe Próximo jogo (adversário com escudo, data, hora, estádio, competição/rodada), Confiança (diretoria e torcida com valor, rótulo e meta curta ativa), Sua posição, mini-tabela da competição principal com "Ver todas" e Feed do mundo com tags.
- Given o escopo do marco `0.1`, when o Início é renderizado, then não exibe caixa, folha, salário, satisfação nem propostas de mercado, deixando os botões de tática e rodada ao vivo para as Stories 7.4 e 7.7.

## Implementation Notes

## Spec Change Log

## Review Triage Log

### 2026-12-02 — Review pass
- verdicts: 15 achados (agrupados por causa raiz; 4 camadas) — high 0, medium 9, low 2, false 3, maybe-false 1
- findings:
  - `[medium]` `[patch]` Worker web (`worker.ts:219`) ainda devolve o `HomeView` antigo; `feed` indefinido derruba o Início no navegador — Confirmado no código. Corrigir o stub para o contrato novo e tornar a tela tolerante a `feed` ausente.
  - `[medium]` `[patch]` Feed: texto malformado com `subjects` vazio ("Gol do !") e clube tomado de `subjects[0]` mesmo sem lance — 3 camadas concordam. Corrigir: usar variante `default` quando faltarem os placeholders.
  - `[medium]` `[patch]` Plural em pt-BR ("1 pontos em 1 jogos") — Usar chaves de plural do i18next (`_one`/`_other`).
  - `[medium]` `[patch]` Sem jogo carregado (`currentDate` e `confidence` nulos) a tela fica em branco no meio — Falta estado "abra ou crie um save" + teste.
  - `[medium]` `[patch]` Testes Rust frouxos: próxima partida/rodada/data exatas, janela da mini-tabela no topo/fundo, ramo `Ultimatum` — Mutações em `min_by_key`, `rodada` e na janela não quebram testes.
  - `[low]` `[patch]` `navigator.clipboard.writeText` sem `catch` (rejeição não tratada) — Correção de uma linha.
  - `[medium]` `[defer]` `HOME_VIEW_KEY` não é invalidado após avançar o dia (comentário cita `useAdvance`) — O hook `useAdvance` é da story 6.10; invalidar lá. Ajustar o comentário agora.
  - `[medium]` `[defer]` Card da próxima partida sem horário (critério "data, hora") — Confirmado: `Fixture` só tem data; exige modelar horário no motor.
  - `[medium]` `[defer]` `next_match` com jogo adiado/cancelado, `rodada` em mata-mata/grupos, competição "principal" = 1ª liga por ordem de `FaseId` — Regras de seleção dependem de packs com várias competições; tratar com o calendário (6.11) e dados reais.
  - `[medium]` `[defer]` Sem teste que cruze toda `EventKind` com `feed.items.*`/`feed.tags.*` — Follow-up barato; variante genérica cobre a falta hoje.
  - `[maybe-false]` `[defer]` Modo livre ou clube+seleção simultâneos podem mostrar "desempregado"/clube errado — Verificar se saves em modo livre têm contrato de clube e a escolha com 2 contratos.
  - `[false]` `[reject]` Classes CSS (`uaifoot-badge-zone-*`, `hero-match`, `dl`, `grid`, `row-wrap`) inexistentes — Todas definidas em `theme/global.css` (grep).
  - `[false]` `[reject]` Faltam testes de técnico desempregado e de erro — `inicio.test.tsx` tem os dois (linhas 101 e 107); o diff truncado ocultava isso.
  - `[false]` `[reject]` Remoção dos campos antigos de `HomeView` quebra consumidores — `tsc`/`clippy` passam; único consumidor restante era o stub do worker (já no 1º item).
  - `[low]` `[reject]` `club` não usado na UI, datas em ISO, limiares 70/45/25 duplicados, a11y de loading/erro, `lower_first` morto, chave i18n sem uso, `EMPTY_HOME` duplicado, `textRng` com lista vazia, `escudo` com cor vazia no `Err` — Cosmético ou sem dano demonstrado.

## Design Notes

`HomeView` trafega apenas dados puros do motor; frases do feed são montadas na UI com `textRng` usando a seed do evento para evitar textos fixos no núcleo Rust:

```rust
#[derive(Serialize, specta::Type)]
#[serde(rename_all = "camelCase")]
pub struct HomeView {
    pub next_match: Option<NextMatchSummary>,
    pub confidence: Option<ConfidenceSummary>,
    pub main_standings: Option<MiniStandingsView>,
    pub feed: Vec<FeedItemDto>,
}
```

## Verification

**Commands:**
- `cargo test -p uaifoot-engine views::home` -- expected: serialização `HomeView` e projeção de confiança/mini-tabela passam
- `pnpm --filter @uaifoot/ui test inicio` -- expected: testes Vitest passam validando blocos obrigatórios e ausência de dados pós-0.1

## Auto Run Result

Status: done
Review: 4 camadas em 2026-12-02 (o 1º Blind Hunter leu diff truncado e foi reexecutado com o diff completo); triagem no Review Triage Log.
Patches aplicados: stub do worker web, feed com `subjects` vazios, plural pt-BR, estado sem jogo, testes Rust exatos (próxima partida, janela da mini-tabela, Ultimatum), `catch` no clipboard, comentário do `HOME_VIEW_KEY`.
Deferidos: horário da partida (motor sem hora), invalidação ao avançar (6.10), regras de jogo adiado/rodada/competição principal, teste EventKind↔i18n, modo livre/2 contratos (não verificado).
Verification: cargo fmt/clippy -D warnings, cargo test --workspace (568 ok), bindings --check, tsc, eslint, vitest (145 ok).
Follow-up review recommended: false.
Residual risks: critério "hora" do card da próxima partida não atendido até o motor modelar horário.
