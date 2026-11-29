---
title: "Story 11.6: Tela de Contratações e ações no Elenco"
type: 'feature'
created: '2026-11-29'
status: 'ready-for-dev'
route: 'dispatch'
review_loop_iteration: 0
context:
  - '{project-root}/_bmad-output/implementation-artifacts/epic-11-context.md'
---

<frozen-after-approval reason="human-owned intent — do not modify unless human renegotiates">

## Intent

**Problem:** Sem uma tela dedicada de Contratações e atalhos diretos no Elenco e na gaveta do atleta, o usuário precisa navegar por múltiplas telas para buscar alvos, acompanhar observados e enviar propostas ou renovações, violando a meta de ≤ 2 cliques no mercado.

**Approach:** Expor views paginadas e DTOs no engine (`market.rs`, `squad.rs`, `player.rs`), liberar o item de mercado em `AppShell.tsx`, implementar `screens/contratacoes/` com abas e filtros unificados e adicionar ações contextuais em `screens/elenco/` e `PlayerDrawer.tsx`.

## Boundaries & Constraints

**Always:** Consumir apenas DTOs tipados via `GameClient` e `app/ui/src/bindings.ts` (`specta`); manter `screens/contratacoes/` e `screens/elenco/` isoladas sem imports cruzados; usar tokens de `theme/tokens.ts` (contraste AA), fontes locais `Inter`/`Space Grotesk`, alvos ≥ 36 px (44 px primários), atalhos (`Esc`, `Ctrl+K`) e textos `pt-BR` sem regionalismos em `app/ui/src/i18n/pt-BR/`.

**Never:** Calcular elegibilidade, orçamento ou validação de janela no TypeScript; manter estado de mercado no Zustand fora de estado efêmero de filtros; usar floats ou acesso direto ao estado interno do core na UI.

## I/O & Edge-Case Matrix

| Scenario | Input / State | Expected Output / Behavior | Error Handling |
|----------|--------------|---------------------------|----------------|
| Abertura de Contratações | Janela aberta, `MarketFilter` padrão | Cabeçalho (prazo, orçamento, estrangeiros/jogo), abas `Busca`/`Observados`/`Propostas` e `DataTable` virtualizada | N/A |
| Filtragem e ação ≤ 2 cliques | Filtro `Livres` ou posição + clique em `Observar` ou `Propor` | Lista filtrada via engine; `UserCommand` enviado e `ConfirmDialog` exibe impacto em orçamento/folha | Erro tipado + `ToastBanner` se `transfer ban` |
| Ação no Elenco ou gaveta | Menu `Ações` no Elenco ou botão em `PlayerDrawer` | Dispara renovar, disponibilizar empréstimo, colocar à venda, vender agora, propor ou oferecer contrato | Botão desabilitado com motivo i18n se inelegível |

</frozen-after-approval>

## Code Map

- `crates/engine/src/views/market.rs` -- views paginadas (`Busca`, `Observados`, `Propostas`) e resumo de janela/estrangeiros
- `crates/engine/src/views/squad.rs` -- colunas de contrato e ações elegíveis por atleta no elenco
- `crates/engine/src/views/player.rs` -- dados de contrato e ações contextuais na gaveta do atleta
- `crates/engine/src/dto.rs` -- DTOs `MarketViewDto`, `MarketFilterDto`, `SquadActionDto` e regeneração de `app/ui/src/bindings.ts`
- `app/ui/src/layouts/AppShell.tsx` -- desbloqueio do item `Contratações` no grupo Mundo para o marco `0.3`
- `app/ui/src/screens/contratacoes/` -- tela com cabeçalho da janela, `PillTabs.tsx`, filtros e `DataTable.tsx`
- `app/ui/src/screens/elenco/` -- menu `Ações` por linha (`renovar`, `empréstimo`, `à venda`, `vender agora`)
- `app/ui/src/components/PlayerDrawer.tsx` -- botões `Fazer proposta` / `Oferecer contrato` com `ConfirmDialog.tsx`
- `app/ui/src/i18n/pt-BR/` -- chaves de rótulos, filtros, ações e mensagens de bloqueio

## Tasks & Acceptance

**Execution:**
- [ ] `crates/engine/src/views/market.rs` e `crates/engine/src/dto.rs` -- implementar paginação, filtros (modalidade, posição, idade, força, valor, divisão A–D, `Livres`) e flags de elegibilidade -- centralizar regras no engine
- [ ] `crates/engine/src/views/squad.rs` e `crates/engine/src/views/player.rs` -- expor ações de contrato/venda e bloqueios com motivos -- suportar menu do Elenco e gaveta
- [ ] `app/ui/src/layouts/AppShell.tsx` e `app/ui/src/screens/contratacoes/` -- liberar rota e montar cabeçalho, `PillTabs`, filtros e `DataTable` virtualizada com `Observar` e `Propor` -- entregar mercado a ≤ 2 cliques
- [ ] `app/ui/src/screens/elenco/` e `app/ui/src/components/PlayerDrawer.tsx` -- integrar menu `Ações`, botões contextuais e `ConfirmDialog` com impacto financeiro -- evitar cliques acidentais
- [ ] `app/ui/src/__tests__/` e `app/ui/e2e/` -- adicionar testes de componente/contrato e fluxo e2e da tela -- validar renderização, filtros e comandos

**Acceptance Criteria:**
- Given a tela `Contratações` liberada na sidebar, when o usuário a abre, then vê o cabeçalho com prazo da janela, orçamento disponível e limite de estrangeiros por jogo, as abas `Busca`, `Observados` e `Propostas`, os filtros de modalidade, posição, idade, força, valor, divisão e `Livres`, e a tabela com `Observar` e `Propor`.
- Given o Elenco e a gaveta do jogador abertos, when o usuário aciona um jogador, then o Elenco oferece o menu `Ações` (`renovar`, `disponibilizar para empréstimo`, `colocar à venda`, `vender agora`) e o `PlayerDrawer` exibe `Fazer proposta` ou `Oferecer contrato` em até 2 cliques com confirmação de impacto financeiro.

## Implementation Notes

## Spec Change Log

## Review Triage Log

## Design Notes

Toda filtragem, ordenação e checagem de elegibilidade (janela aberta, `transfer ban`, pré-contrato, orçamento) permanece no `uaifoot-engine`, mantendo a UI em `1366×768` HiDPI puramente reativa sobre DTOs e `useGameQuery`.

```rust
pub struct MarketFilterDto {
    pub tab: MarketTab,
    pub deal_kind: Option<DealKind>,
    pub position: Option<Position>,
    pub min_age: Option<u8>,
    pub max_age: Option<u8>,
    pub min_overall: Option<u8>,
    pub max_value: Option<Money>,
    pub division: Option<u8>,
    pub free_agents_only: bool,
    pub page: u32,
}
```

## Verification

**Commands:**
- `cargo run -p uaifoot-cli -- bindings --check` -- expected: `bindings.ts` sincronizado sem diff
- `cargo test -p uaifoot-engine` -- expected: testes de views e DTOs de mercado aprovados
- `pnpm --dir app/ui test` -- expected: suíte Vitest da tela de Contratações, Elenco e gaveta aprovada
