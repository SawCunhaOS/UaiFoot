---
title: "Story 8.8: Busca global"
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

**Problem:** Navegar por centenas de clubes, milhares de atletas, técnicos e competições via menus leva tempo demais quando o usuário já sabe o nome que procura.

**Approach:** Implementar busca paginada e normalizada em `crates/engine/src/views/search.rs` exposta via `GlobalSearchDialog.tsx`, ativada pelo botão na barra superior ou por `Ctrl+K` em `shortcuts.ts` com navegação completa por teclado e retorno de foco.

## Boundaries & Constraints

**Always:** Executar filtragem, normalização de acentos e ordenação determinística no Rust (`BTreeMap`/`Vec`, sem `HashMap` nem float); usar registro único `app/ui/src/shortcuts.ts` para `Ctrl+K`; devolver o foco ao elemento anterior ao fechar com `Esc`; abrir fichas via `router.tsx` ou `PlayerDrawer` sem fechar em estado quebrado; textos `pt-BR` e contraste AA.

**Never:** Indexar ou filtrar todas as entidades do mundo na UI; duplicar listeners globais de teclado fora de `shortcuts.ts`; exibir métricas ocultas do `0.1` (valor, salário, satisfação) nos subtítulos; bloquear a thread da UI ao digitar rápido.

## I/O & Edge-Case Matrix

| Scenario | Input / State | Expected Output / Behavior | Error Handling |
|----------|--------------|---------------------------|----------------|
| Busca com acento ou caixa mista | Usuário digita `sao paulo` ou `Gabi` | Engine normaliza acentos/caixa e retorna grupos ordenados (Atletas, Clubes, Técnicos, Competições) com subtítulo | N/A |
| Navegação por teclado | Setas `↑/↓`, `Enter` e `Esc` no diálogo | Move seleção entre grupos, abre rota ou `PlayerDrawer` no `Enter` e fecha devolvendo foco no `Esc` | N/A |
| Consulta vazia ou < 2 chars | Campo aberto sem termo suficiente | Exibe estado orientativo sem consultar todo o `World` nem quebrar layout | N/A |
| Sem correspondências | Termo inexistente (`zzzzzz`) | Retorna grupos vazios e UI mostra mensagem explicativa `search.empty_results` | N/A |

</frozen-after-approval>

## Code Map

- `crates/engine/src/views/search.rs` -- `build_search_view(&World, &SearchRequest)` com normalização ASCII/diacrítica, ordenação estável e paginação por grupo
- `crates/engine/src/{session.rs, dto.rs}` -- `SearchRequest` e `GlobalSearchResultDto` exportados em `app/ui/src/bindings.ts`
- `app/ui/src/shortcuts.ts` -- registro central de `Ctrl+K` abrindo o overlay e respeitando captura quando modal já aberto
- `app/ui/src/components/GlobalSearchDialog.tsx` -- modal acessível (`role="combobox"`/`listbox`), busca com debounce leve, grupos com subtítulo, setas/`Enter`/`Esc` e paginação
- `app/ui/src/layouts/AppShell.tsx` -- campo/botão disparador na barra superior ligado ao estado efêmero de `uiStore.ts`
- `app/ui/src/api/useGlobalSearch.ts` -- hook TanStack Query chamando `GameClient.view('Search', req)`

## Tasks & Acceptance

**Execution:**
- [ ] `crates/engine/src/views/search.rs` e `crates/engine/src/dto.rs` -- implementar busca determinística por prefixo/subcadeia sem acentos para atletas, clubes, técnicos e competições com `limit`/`offset` -- evitar custo O(N) na UI
- [ ] `app/ui/src/shortcuts.ts` e `app/ui/src/layouts/AppShell.tsx` -- registrar `Ctrl+K` e ligar ao gatilho da barra superior salvando referência do foco anterior -- garantir retorno de foco e atalho único
- [ ] `app/ui/src/components/GlobalSearchDialog.tsx` -- renderizar resultados agrupados por tipo com subtítulo (`ClubCrest`/`CountryFlag`), paginação incremental e atalhos `↑/↓/Enter/Esc` abrindo rota ou `PlayerDrawer` -- cumprir `UX-DR9`
- [ ] `crates/engine` e `app/ui/src/__tests__/globalSearch.test.tsx` -- testar normalização, agrupamento, paginação, teclado e devolução de foco -- validar matriz I/O

**Acceptance Criteria:**
- Given o usuário em qualquer tela do `AppShell`, when pressiona `Ctrl+K` ou clica no campo de busca da barra superior e digita um termo, then recebe resultados paginados do engine agrupados por tipo (jogador, clube, técnico, competição) com subtítulo contextual.
- Given resultados exibidos no `GlobalSearchDialog`, when navega com setas e pressiona `Enter`, then abre a ficha correspondente (rota ou `PlayerDrawer`); when pressiona `Esc`, then o diálogo fecha e devolve o foco ao elemento original.

## Implementation Notes

## Spec Change Log

## Review Triage Log

## Design Notes

A normalização no engine remove diacríticos sobre `NameTable` e strings UTF-8 sem alocação excessiva e ranqueia match exato > prefixo > substring, desempatando por reputação/força e ID para manter determinismo. O subtítulo de atleta traz posição e clube atual, sem dados financeiros ocultos no `0.1`.

```rust
pub struct SearchRequest {
    pub query: String,
    pub offset: u32,
    pub limit_per_group: u32,
}

pub struct GlobalSearchResultDto {
    pub players: SearchGroupDto,
    pub clubs: SearchGroupDto,
    pub coaches: SearchGroupDto,
    pub competitions: SearchGroupDto,
}
```

## Verification

**Commands:**
- `cargo test -p uaifoot-engine search` -- expected: testes de normalização, paginação e ordem determinística passam
- `pnpm --filter @uaifoot/ui test globalSearch` -- expected: testes Vitest de `Ctrl+K`, navegação por setas/`Enter`, fechamento com `Esc` e restauração de foco passam
