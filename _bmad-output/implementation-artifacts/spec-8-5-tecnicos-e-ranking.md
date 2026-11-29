---
title: "Story 8.5: Técnicos e ranking"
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

**Problem:** O usuário precisa acompanhar o ranking nacional de técnicos, comparar sua própria trajetória com técnicos rivais e inspecionar estilo, reputação e histórico de qualquer treinador do mundo.

**Approach:** Expor o cálculo mensal de ranking (`MonthStart` em `crates/core/src/career/ranking.rs`) pela View pura `crates/engine/src/views/coaches.rs`, renderizando a listagem paginada e a ficha do técnico via deep link em `app/ui/src/screens/tecnicos/`.

## Boundaries & Constraints

**Always:**
- O ranking mensal nacional é recalculado no `core` exclusivamente na etapa `MonthStart` (dia 1º de cada mês) usando vitórias ponderadas, títulos e acessos com peso nas 2 últimas temporadas em aritmética inteira.
- Listagem e ficha usam `DataTable.tsx`, paginação no `engine` e deep link (`/tecnicos/$coachId`) em `router.tsx`.
- Técnico humano do jogador também aparece no ranking com destaque visual + texto/ícone acessível.
- Todo texto respeita `pt-BR` coloquial sem regionalismos nem termos proibidos ("Prancheta", "sucessor").

**Never:**
- Recalcular ou reordenar pontuação do ranking na UI em TypeScript.
- Usar floats, `HashMap` ou `HashSet` no cálculo ou armazenamento do ranking em `crates/core/src/career/ranking.rs`.
- Exibir salário de técnicos ou cláusulas privadas de técnicos IA bloqueadas no `0.1`.

## I/O & Edge-Case Matrix

| Scenario | Input / State | Expected Output / Behavior | Error Handling |
|----------|--------------|---------------------------|----------------|
| Ranking mensal calculado | Avanço cruza dia 1º do mês (`MonthStart`) | Lista exibe `#`, `Técnico`, `Clube`, `Idade`, `Estilo`, `Nota` e `Pontos` atualizados | N/A |
| Técnico desempregado | Técnico sem clube no momento | Coluna `Clube` e ficha exibem `"Livre no mercado"` | N/A |
| Ficha do técnico | Deep link `/tecnicos/$coachId` | Exibe idade, estilo, posição no ranking, nota, títulos, reputação e histórico de clubes | N/A |
| Início de save (mês 1) | Nenhum `MonthStart` ocorrido ainda | Ranking inicial derivado determinística e ordenadamente pelo `engine` | N/A |
| `CoachId` inválido | ID inexistente na URL | View retorna erro tipado; UI exibe mensagem explicativa e retorno ao ranking | `EngineError::NotFound` / chave `i18n` |

</frozen-after-approval>

## Code Map

- `crates/core/src/career/ranking.rs` -- cálculo mensal determinístico (vitórias ponderadas, títulos, acessos, janela de 2 temporadas)
- `crates/core/src/entities/coach.rs` -- estilo, reputação, títulos e histórico de passagens por clube
- `crates/engine/src/views/coaches.rs` -- `CoachesListRequest`, `CoachRowDto` e `CoachDetailDto`
- `crates/engine/src/dto.rs` -- DTOs `camelCase` exportados para `app/ui/src/bindings.ts`
- `app/ui/src/router.tsx` -- rotas `/tecnicos` e `/tecnicos/$coachId`
- `app/ui/src/api/useCoaches.ts` -- hooks TanStack Query para ranking e ficha
- `app/ui/src/screens/tecnicos/` -- listagem com `DataTable.tsx`, busca e ficha completa do técnico

## Tasks & Acceptance

**Execution:**
- [ ] `crates/core/src/career/ranking.rs`, `crates/engine/src/views/coaches.rs`, `dto.rs` -- garantir leitura do ranking recalculado em `MonthStart` e expor listagem paginada e ficha detalhada em `bindings.ts` -- manter ranking determinístico e sem float
- [ ] `app/ui/src/router.tsx`, `app/ui/src/api/useCoaches.ts`, `app/ui/src/screens/tecnicos/` -- construir tabela do ranking (`#`, `Técnico`, `Clube`, `Idade`, `Estilo`, `Nota`, `Pontos`) e ficha com histórico clicável de clubes -- cumprir FR-5 e UX-DR34
- [ ] `crates/core/tests/`, `crates/engine/tests/`, `app/ui/src/__tests__/Tecnicos.test.tsx` -- testar recálculo no dia 1º, técnico livre, empate de pontos e deep link -- validar matriz I/O

**Acceptance Criteria:**
- Given a tela `Técnicos`, when abre, then lista `#`, `Técnico`, `Clube`, `Idade`, `Estilo`, `Nota` e `Pontos` do ranking mensal com ordenação e busca paginada no `engine`.
- Given a ficha de qualquer técnico (inclusive o usuário), when aberta, then exibe idade, estilo, ranking, nota, títulos, reputação e histórico de clubes com links navegáveis.

## Implementation Notes

## Spec Change Log

## Review Triage Log

## Design Notes

Em caso de empate exato nos pontos do ranking mensal, a ordenação usa reputação atual e `CoachId` crescente como desempate determinístico em `crates/core/src/career/ranking.rs`.

```rust
#[derive(Serialize, Deserialize, specta::Type)]
#[serde(rename_all = "camelCase")]
pub struct CoachDetailDto {
    pub coach_id: String,
    pub name: String,
    pub is_human: bool,
    pub age: u8,
    pub style_label: String,
    pub current_club: Option<ClubRefDto>,
    pub ranking_position: u32,
    pub ranking_points: u32,
    pub season_rating_tenths: u16,
    pub reputation: u16,
    pub titles: Vec<CoachTitleDto>,
    pub club_history: Vec<CoachStintDto>,
}
```

## Verification

**Commands:**
- `cargo test -p uaifoot-core ranking` -- expected: recálculo mensal em `MonthStart` determinístico sem floats
- `cargo test -p uaifoot-engine coaches` -- expected: paginação, busca e ficha de técnicos passam
- `pnpm --dir app/ui test -- Tecnicos` -- expected: colunas do ranking, ficha e estado livre no mercado validados
