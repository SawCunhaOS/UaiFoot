---
title: "Story 8.4: Clubes e ficha do clube"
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

**Problem:** O usuário precisa consultar todos os clubes do mundo simulado por divisão ou busca e inspecionar a ficha detalhada de qualquer adversário (comissão, estádio, campanha, últimos jogos e elenco) para estudar o campeonato e observar atletas.

**Approach:** Criar a View pura `crates/engine/src/views/clubs.rs` para listagem paginada/filtrada e ficha completa do clube, conectando `app/ui/src/screens/clubes/` via deep link no `router.tsx`, reutilizando `DataTable.tsx` (Story 8.1) e `PlayerDrawer.tsx`.

## Boundaries & Constraints

**Always:**
- Listagem de clubes filtra por divisão (`Série A..D`, `Sem divisão` e `Todas`) e busca textual no `engine`, reutilizando `DataTable.tsx`.
- Ficha do clube possui deep link (`/clubes/$clubId`) acessível por clique em qualquer tela (tabelas, feed, busca ou partidas).
- Elenco do clube oferece a ação `Observar` (`UserCommand::AlternarObservado`) e abre `PlayerDrawer.tsx` ao clicar no atleta.
- Escudos usam `ClubCrest.tsx` (`Escudo::Pack | Gerado`) e textos seguem 100% `pt-BR` coloquial.

**Never:**
- Exibir caixa, folha salarial, orçamento, salário/valor/satisfação de atleta, propostas de mercado ou treinos na ficha do clube (limites do `0.1`).
- Calcular força média ou reputação na UI; ambos vêm prontos do `engine`.

## I/O & Edge-Case Matrix

| Scenario | Input / State | Expected Output / Behavior | Error Handling |
|----------|--------------|---------------------------|----------------|
| Listagem por divisão + Todas | Aba `Série B` ou `Todas` + busca `"Atlético"` | `DataTable.tsx` exibe `Clube`, `Divisão`, `UF`, `Técnico`, `Estádio`, `Força média` e `Reputação` | N/A |
| Clube sem técnico | Cargo vago temporário durante dança das cadeiras | Coluna `Técnico` e card da ficha exibem `"Sem técnico"` com rótulo claro | N/A |
| Ficha via deep link | Navegação direta para `/clubes/$clubId` | Exibe fatos (`Técnico`, `Estádio`/capacidade, `Posição`), últimos jogos e elenco com `Observar` | N/A |
| `ClubId` inexistente | Deep link inválido ou adulterado | View retorna erro tipado; tela exibe aviso explicativo e botão voltar à lista | `EngineError::NotFound` / chave `i18n` |

</frozen-after-approval>

## Code Map

- `crates/engine/src/views/clubs.rs` -- `ClubsListRequest`, `ClubRowDto`, `ClubDetailView` (fatos, últimos jogos, elenco)
- `crates/engine/src/dto.rs` -- DTOs de clube e partidas recentes sem campos bloqueados do `0.1`
- `app/ui/src/bindings.ts` -- bindings atualizados via `specta`
- `app/ui/src/router.tsx` -- rotas `/clubes` e `/clubes/$clubId` com suporte a histórico e deep link
- `app/ui/src/api/useClubs.ts` -- hooks TanStack Query para lista e ficha do clube
- `app/ui/src/screens/clubes/` -- abas de divisão + `Todas`, busca, `DataTable.tsx` e ficha do clube com elenco e últimos jogos

## Tasks & Acceptance

**Execution:**
- [ ] `crates/engine/src/views/clubs.rs`, `dto.rs`, `session.rs` -- implementar listagem paginada por divisão/busca (incluindo força média e reputação) e ficha com técnico, estádio/capacidade, posição, últimos jogos e elenco -- garantir fonte única no `engine`
- [ ] `app/ui/src/router.tsx`, `app/ui/src/api/useClubs.ts`, `app/ui/src/screens/clubes/` -- construir abas, tabela reutilizando `DataTable.tsx` e página de ficha com ação `Observar` e `PlayerDrawer` -- cumprir UX-DR33
- [ ] `crates/engine/tests/`, `app/ui/src/__tests__/Clubes.test.tsx` -- validar filtro por divisão, clube sem técnico, deep link inválido e ocultamento de dados `0.1` -- cobrir matriz I/O

**Acceptance Criteria:**
- Given a tela `Clubes`, when abre, then exibe abas por divisão + `Todas`, busca e colunas `Clube`, `Divisão`, `UF`, `Técnico`, `Estádio`, `Força média` e `Reputação`.
- Given a ficha do clube acessada por deep link, when carrega, then mostra fatos (técnico clicável, estádio e capacidade, posição atual), últimos jogos e elenco com ação `Observar` e `PlayerDrawer.tsx`, sem expor finanças ou dados bloqueados do `0.1`.

## Implementation Notes

## Spec Change Log

## Review Triage Log

## Design Notes

O campo `Força média` é calculado no `engine` com aritmética inteira sobre o elenco principal do clube, devolvido como inteiro ou escala já formatada para exibição sem float no `core`.

```rust
#[derive(Serialize, Deserialize, specta::Type)]
#[serde(rename_all = "camelCase")]
pub struct ClubDetailDto {
    pub club_id: String,
    pub name: String,
    pub uf: String,
    pub division_label: String,
    pub coach: Option<CoachRefDto>,
    pub stadium_name: String,
    pub stadium_capacity: u32,
    pub league_position: Option<u16>,
    pub recent_matches: Vec<ClubRecentMatchDto>,
    pub squad: Vec<PlayerTableRowDto>,
}
```

## Verification

**Commands:**
- `cargo test -p uaifoot-engine clubs` -- expected: listagem por divisão, busca, ficha e ausência de campos `0.1` validados
- `pnpm --dir app/ui test -- Clubes` -- expected: abas, deep link `/clubes/$clubId`, estado sem técnico e ação `Observar` passam
