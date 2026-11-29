---
title: "Story 7.1: Elenco"
type: 'feature'
created: '2026-11-29'
status: 'ready-for-dev'
route: 'dispatch'
review_loop_iteration: 0
context:
  - '{project-root}/_bmad-output/implementation-artifacts/epic-7-context.md'
---

<frozen-after-approval reason="human-owned intent — do not modify unless human renegotiates">

## Intent

**Problem:** O usuário precisa inspecionar o grupo profissional e os juniores do clube em uma única visão confiável para comparar condição, moral, força e impedimentos disciplinares ou médicos antes de escalar ou ajustar a numeração.

**Approach:** Expor uma `SquadView` dedicada em `crates/engine/src/views/squad.rs` sobre `GameClient` e renderizá-la na tela `app/ui/src/screens/elenco/` dentro de `AppShell.tsx`, aplicando trocas de camisa via `UserCommand` determinístico em `crates/core/src/{command.rs, apply.rs, tactics.rs}`.

## Boundaries & Constraints

**Always:** Manter cálculos de força, média de estrelas e situação exclusivamente no engine/core em pontos-base inteiros (AD-3); mutar numeração somente via `engine.send(UserCommand)` por etapa-barreira (AD-2); sincronizar DTOs `camelCase` em `app/ui/src/bindings.ts` via `specta` (AD-5); garantir layout `1366×768` sem scroll horizontal, contraste AA, alvos `≥ 36 px` e todos os textos em `app/ui/src/i18n/pt-BR/*.json`.

**Never:** Calcular médias ou potenciais no TypeScript; exibir colunas de contrato, salário, valor de mercado, satisfação ou ações de mercado no marco 0.1; gerar insatisfação por troca de camisa; importar outras telas a partir de `screens/elenco/`.

## I/O & Edge-Case Matrix

| Scenario | Input / State | Expected Output / Behavior | Error Handling |
|----------|--------------|---------------------------|----------------|
| Abertura da tela Elenco | Clube do usuário com profissionais e juniores | Abas Profissionais/Juniores, filtro `Todos/GOL/DEF/MEI/ATA`, ordenação `Nº/Força/Idade/Condição` e todas as colunas | N/A |
| Atleta júnior | Aba Juniores selecionada | Exibe faixa qualitativa de potencial via chave i18n em vez de valor exato | N/A |
| Troca de camisa livre | `DefinirNumero { player_id, numero: 10 }` com 10 vago | Atualiza camisa do atleta e invalida query da tela | N/A |
| Permuta de camisa ocupada | `DefinirNumero` para número já usado por colega | Permuta automaticamente os números entre os dois atletas do elenco | N/A |
| Dados inválidos na troca | Número fora de `1..=99` ou atleta de outro clube | Rejeita comando sem mutar estado e mantém número anterior | `CoreError` mapeado para toast i18n |

</frozen-after-approval>

## Code Map

- `crates/core/src/command.rs` -- variante `UserCommand::DefinirNumero` e `OrderKey` estável
- `crates/core/src/apply.rs` -- validação de dono e aplicação determinística da numeração
- `crates/core/src/tactics.rs` -- permuta automática de números em uso no elenco
- `crates/engine/src/views/squad.rs` -- montagem de `SquadView`, profissionais/juniores e situação textual
- `crates/engine/src/dto.rs` -- DTOs `SquadView` e `SquadPlayerRow` com derivação `specta`
- `app/ui/src/api/useSquad.ts` -- hooks de leitura e mutação de numeração via `GameClient`
- `app/ui/src/screens/elenco/ElencoScreen.tsx` -- abas `PillTabs`, `DataTable`, `MeterBar`, `StarRating` e editor de `Nº`
- `app/ui/src/i18n/pt-BR/squad.json` -- chaves de situação, características e faixas de potencial

## Tasks & Acceptance

**Execution:**
- [ ] `crates/core/src/{command.rs, apply.rs, tactics.rs}` -- implementar `DefinirNumero` com faixa `1..=99` e permuta automática -- garantir escrita única determinística
- [ ] `crates/engine/src/views/squad.rs` -- projetar profissionais, juniores (faixa qualitativa), força, média ★, condição, moral, `C`, até 2 características e situação -- evitar lógica no frontend
- [ ] `app/ui/src/screens/elenco/ElencoScreen.tsx` -- implementar abas, filtros por posição, ordenação, cliques no nome para `PlayerDrawer` e edição inline de `Nº` -- atender UX-DR29 e acessibilidade
- [ ] `crates/core/src/tactics.rs` e `app/ui/src/__tests__/ElencoScreen.test.tsx` -- testar permuta, rejeição de camisa inválida, filtros, ordenação e ausência de colunas de contrato/mercado -- validar matriz I/O

**Acceptance Criteria:**
- Given a tela Elenco aberta, when o usuário alterna Profissionais/Juniores, filtra por `Todos/GOL/DEF/MEI/ATA` e ordena por `Nº/Força/Idade/Condição`, then vê Nº, Pos, Jogador (`C` e traços), Caract., Idade, Força, Média ★, Condição (número + barra), Moral e Situação textual sem colunas de contrato, salário, satisfação ou mercado.
- Given a aba Juniores, when renderizada, then cada atleta exibe faixa qualitativa de potencial em `pt-BR`.
- Given a coluna `Nº`, when o usuário altera a camisa para um número em uso, then `UserCommand` permuta os dois números deterministicamente no core.

## Implementation Notes

## Spec Change Log

## Review Triage Log

## Design Notes

`SquadView` separa duas coleções ordenadas deterministicamente (`professionals` e `youth`) e envia apenas chaves de situação e potencial para o i18n, preservando a separação estrita do marco 0.1 sem campos financeiros.

```rust
pub struct SquadPlayerDto {
    pub id: PlayerId,
    pub shirt_number: Option<u8>,
    pub pos: PositionCode,
    pub name: String,
    pub is_captain: bool,
    pub traits: Vec<TraitId>,
    pub age: u8,
    pub overall: u8,
    pub avg_rating_tenths: Option<u16>,
    pub condition: u8,
    pub morale: u8,
    pub status_tag: SquadStatusDto,
    pub potential_band: Option<PotentialBandDto>,
}
```

## Verification

**Commands:**
- `cargo test -p uaifoot-core -p uaifoot-engine squad` -- expected: testes de permuta de camisa e `SquadView` passam
- `pnpm --filter @uaifoot/ui test ElencoScreen` -- expected: suíte Vitest passa sem warnings de i18n ou acessibilidade
