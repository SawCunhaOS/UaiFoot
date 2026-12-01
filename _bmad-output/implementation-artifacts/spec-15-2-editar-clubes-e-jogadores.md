---
title: "Story 15.2: Editar clubes e jogadores"
type: 'feature'
created: '2026-11-29'
status: 'ready-for-dev'
route: 'dispatch'
review_loop_iteration: 0
context:
  - '{project-root}/_bmad-output/implementation-artifacts/epic-15-context.md'
---

<frozen-after-approval reason="human-owned intent — do not modify unless human renegotiates">

## Intent

**Problem:** Abrir um pack apenas para leitura não permite personalizar ligas, escudos/uniformes, elencos ou atributos, nem garante que as alterações preservem referências e regras mínimas exigidas pela simulação.

**Approach:** Estender `PackEditorSession` com comandos atômicos de edição e criação de clubes e jogadores validados em tempo real por `crates/pack/src/validate.rs`, gerando slugs determinísticos para novas entidades e expondo formulários reativos em `screens/editor-pack/`.

## Boundaries & Constraints

**Always:** Validar em tempo real atributos (`1–99`), faixas etárias, até 2 de 10 `TraitId`, familiaridade de posições, referências válidas de clube/estádio e composição mínima por clube (23 profissionais com ≥ 3 `GOL`, 8 `DEF`, 7 `MEI`, 5 `ATA`, mais 7 juniores); preservar IDs textuais existentes; gerar slugs determinísticos para novas entidades nunca baseados em índice de lista; usar `BTreeMap`/`IndexMap` e erros com texto e ícone em `pt-BR`.

**Never:** Alterar IDs textuais existentes durante edição de nome; permitir exportação enquanto houver erro de validação bloqueante; usar floats, `HashMap` ou edição direta em saves `.uaifoot`.

## I/O & Edge-Case Matrix

| Scenario | Input / State | Expected Output / Behavior | Error Handling |
|----------|--------------|---------------------------|----------------|
| Editar clube existente | Nome, UF, cores hex, padrão de kit ou estádio válido | Atualiza dados preservando `slug` original e atualiza prévia `KitSvg.tsx` | Erro inline se UF/cor/estádio inválido |
| Editar jogador | Nome, idade, posições, atributos `1–99`, até 2 características, clube | Valida faixas e recalcula contagem posicional do clube origem/destino | `ValidationIssue` por campo + bloqueio de exportação |
| Violar elenco mínimo | Remover ou mover `GOL` deixando clube com `< 3` `GOL` ou `< 23` pros | Edição aplicada ou bloqueada conforme regra com alerta explícito no clube | Erro inline com ícone/texto (`minimo_goleiros`, etc.) |
| Criar nova entidade | Novo clube/jogador com nome (inclusive duplicado), com assistente opcional de elenco inicial mínimo e PNG padrão de escudo/camisa | Gera `slug` determinístico estável com sufixo determinístico se colidir; permite criar clubes e jogadores do zero igual ao Brasfoot (com cores, estádio, técnico, divisão e elenco base opcional) | Rejeita nome vazio com erro tipado |

</frozen-after-approval>

## Code Map

- `crates/pack/src/validate.rs` -- regras compartilhadas de faixas, referências e composição mínima de elenco
- `crates/rules/src/player_rules.rs` -- tabela de posições, familiaridade e `TraitId` (10 características)
- `crates/engine/src/pack_editor.rs` -- `PackEditCommand` (`UpdateClub`, `CreateClub`, `UpdatePlayer`, `CreatePlayer`), gerador de slug estável e relatório de erros
- `crates/engine/src/views/pack_editor.rs` -- Views de detalhe de clube/jogador, prévia de uniforme e lista de `ValidationIssue`
- `app/ui/src/screens/editor-pack/` -- formulários de clube e jogador usando `KitSvg.tsx`, `ClubCrest.tsx` e badges de erro inline

## Tasks & Acceptance

**Execution:**
- [ ] `crates/engine/src/pack_editor.rs` -- implementar edição/criação de clubes e jogadores, preservação de IDs e gerador determinístico de slugs -- impedir quebra de referências
- [ ] `crates/pack/src/validate.rs` -- expor validação incremental reutilizada pelo editor e por `pack validate` -- evitar duplicação de regras
- [ ] `app/ui/src/screens/editor-pack/` -- construir painéis de edição de clube (cores, padrão, estádio, UF) e jogador (posições, atributos `1–99`, características, transferência de clube) com `KitSvg.tsx` -- dar feedback imediato acessível
- [ ] `crates/pack/tests/` e `crates/engine/tests/` -- testar faixas `1–99`, limite de 2 traits, elenco mínimo (`3 GOL/8 DEF/7 MEI/5 ATA + 7 juniores`) e estabilidade de slugs -- garantir conformidade total

**Acceptance Criteria:**
- Given o editor aberto com um pack carregado, when o usuário edita um clube (nome, UF, cores, padrão de uniforme, estádio) ou jogador (nome, idade, posições, atributos `1–99`, até 2 características, clube), then cada alteração é validada em tempo real quanto a faixas, referências e elenco mínimo, e os IDs textuais existentes não mudam.
- Given a criação de um novo clube ou jogador, when o comando é processado, then o engine gera um slug determinístico estável independente da ordem em lista.

## Implementation Notes

## Spec Change Log

## Review Triage Log

## Design Notes

Slugs são derivados por normalização ASCII em minúsculas de `nome` (com desambiguação determinística por sufixo numérico sequencial em colisão no mapa ordenado), garantindo que renomear uma entidade existente jamais mude seu `id`.

```rust
pub enum PackEditCommand {
    UpdateClub { id: String, patch: ClubPatch },
    CreateClub { input: NewClubInput },
    UpdatePlayer { id: String, patch: PlayerPatch },
    CreatePlayer { input: NewPlayerInput },
}
```

## Verification

**Commands:**
- `cargo test -p uaifoot-pack -p uaifoot-engine` -- expected: validação de elenco mínimo, faixas, traits, preservação de ID e slug determinístico passam
- `pnpm --filter @uaifoot/ui typecheck && pnpm --filter @uaifoot/ui test` -- expected: bindings `specta` e componentes de edição passam sem erros
