---
title: "Story 8.2: Competições: tabelas, zonas e artilharia"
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

**Problem:** O jogador precisa consultar a classificação completa, os critérios de desempate, as zonas de acesso/rebaixamento/vagas, os artilheiros e os resultados recentes de todas as competições do Brasil em um único lugar.

**Approach:** Expor em `crates/engine/src/views/competitions.rs` uma View pura que devolve regulamento resumido, classificação com `ZoneBadge` pronta, artilharia e última rodada para Séries A–D, copas nacionais/regionais, Supercopa Rei e Estaduais, renderizada em `app/ui/src/screens/competicoes/`.

## Boundaries & Constraints

**Always:**
- Classificação, desempates e classificação de `Zona` (`Titulo`, `Libertadores`, `PreLibertadores`, `SulAmericana`, `Acesso`, `Playoff`, `Rebaixamento`) são calculados exclusivamente em `crates/engine/src/views/competitions.rs`.
- `ZoneBadge.tsx` exibe sempre texto + cor + ícone sem depender apenas de cor.
- Vagas continentais aparecem nas zonas da Série A e Copa do Brasil mesmo com datas vazias até o marco `0.5`.
- Todo nome de clube ou atleta na tabela, artilharia e última rodada é clicável (rota do clube ou `PlayerDrawer.tsx`).

**Never:**
- Calcular zonas ou critérios de desempate em TypeScript na UI.
- Exibir termos proibidos ("Prancheta", "sucessor") ou dados financeiros ocultos do `0.1`.
- Importar outras telas dentro de `screens/competicoes/`.

## I/O & Edge-Case Matrix

| Scenario | Input / State | Expected Output / Behavior | Error Handling |
|----------|--------------|---------------------------|----------------|
| Competição de pontos corridos | Aba `Série A` ou `Série B` selecionada | Exibe resumo do regulamento, tabela (`#`, Clube, `P`, `J`, `V`, `E`, `D`, `GP`, `SG`, `Zona`), artilharia e última rodada | N/A |
| Competição ainda sem jogos | Temporada recém-iniciada (0 rodadas) | Tabela ordenada alfabeticamente com zeros e estado explicativo para artilharia/última rodada | N/A |
| Vagas continentais no `0.1` | Zonas da Série A (G4/Pré/Sul-Americana) | `ZoneBadge` exibe texto, cor e ícone da vaga normalmente | N/A |
| `CompetitionId` inválido | Deep link com ID inexistente | View retorna erro tipado; tela exibe fallback amigável com retorno à Série A | `EngineError::NotFound` / chave `i18n` |

</frozen-after-approval>

## Code Map

- `crates/engine/src/views/competitions.rs` -- `CompetitionOverviewView`, cálculo de zonas via `ZoneDef`, artilharia e última rodada
- `crates/engine/src/dto.rs` -- `CompetitionTableRowDto`, `ZoneKind`, `TopScorerDto`, `RoundResultDto`
- `app/ui/src/bindings.ts` -- bindings gerados via `specta`
- `app/ui/src/api/useCompetitions.ts` -- hook TanStack Query para leitura das competições
- `app/ui/src/components/ZoneBadge.tsx` -- badge acessível (texto + cor + ícone) para cada zona
- `app/ui/src/components/ClubCrest.tsx` -- renderização de `Escudo::Pack | Gerado`
- `app/ui/src/components/PillTabs.tsx` -- abas para Séries A–D, copas e Estaduais
- `app/ui/src/screens/competicoes/` -- tela principal com classificação, resumo de regulamento, artilharia e última rodada

## Tasks & Acceptance

**Execution:**
- [ ] `crates/engine/src/views/competitions.rs`, `dto.rs`, `session.rs` -- implementar projeção de regulamento, classificação com `ZoneKind`, artilharia ordenada e última rodada e atualizar `bindings.ts` -- manter zero cálculo na UI
- [ ] `app/ui/src/components/ZoneBadge.tsx`, `app/ui/src/api/useCompetitions.ts` -- criar badge acessível com texto+ícone+cor e hook Query -- padronizar zonas em toda a UI
- [ ] `app/ui/src/screens/competicoes/` -- montar abas (Séries A–D, Copa do Brasil, Copa do Nordeste, Copa Sul-Sudeste, Copa Verde, Supercopa Rei, Estaduais), tabela, card de regulamento, artilharia e última rodada com links clicáveis -- atender FR-9 e UX-DR17/32
- [ ] `crates/engine/tests/`, `app/ui/src/__tests__/Competicoes.test.tsx` -- testar mapeamento de zonas, desempates, 0 rodadas e acessibilidade dos badges -- cobrir matriz I/O

**Acceptance Criteria:**
- Given a tela `Competições`, when abre, then apresenta abas `Série A`, `Série B`, `Série C`, `Série D`, `Copa do Brasil`, `Copa do Nordeste`, `Copa Sul-Sudeste`, `Copa Verde`, `Supercopa Rei` e `Estaduais`, com resumo do regulamento vindo dos dados.
- Given uma competição com tabela, when exibida, then mostra colunas `#`, `Clube`, `P`, `J`, `V`, `E`, `D`, `GP`, `SG` e `Zona` com `ZoneBadge` (título, Libertadores, Pré-Libertadores, Sul-Americana, acesso, playoff, rebaixamento) pronta da View, além de artilharia e última rodada com nomes clicáveis.

## Implementation Notes

## Spec Change Log

## Review Triage Log

## Design Notes

O mapeamento de posição para `ZoneKind` lê diretamente `CompetitionDef.zones` no `engine` para suportar regras distintas por divisão e temporada sem `if/else` fixos no frontend.

```rust
#[derive(Serialize, Deserialize, specta::Type)]
#[serde(rename_all = "camelCase")]
pub struct CompetitionTableRowDto {
    pub position: u16,
    pub club_id: String,
    pub club_name: String,
    pub crest: CrestDto,
    pub points: u16,
    pub played: u16,
    pub won: u16,
    pub drawn: u16,
    pub lost: u16,
    pub goals_for: u16,
    pub goal_diff: i16,
    pub zone: Option<ZoneBadgeDto>,
}
```

## Verification

**Commands:**
- `cargo test -p uaifoot-engine competitions` -- expected: projeção de tabelas, zonas e artilharia determinística para todas as divisões
- `cargo run -p uaifoot-cli -- bindings --check` -- expected: sem divergência em `app/ui/src/bindings.ts`
- `pnpm --dir app/ui test -- Competicoes` -- expected: abas, colunas, `ZoneBadge` acessível e estado sem jogos validados
