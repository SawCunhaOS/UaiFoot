---
title: "Story 6.7: Início"
type: 'feature'
created: '2026-11-29'
status: 'ready-for-dev'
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
