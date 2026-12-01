---
title: "Story 10.5: Base sub-21"
type: 'feature'
created: '2026-11-29'
status: 'ready-for-dev'
route: 'dispatch'
review_loop_iteration: 0
context:
  - '{project-root}/_bmad-output/implementation-artifacts/epic-10-context.md'
---

<frozen-after-approval reason="human-owned intent — do not modify unless human renegotiates">

## Intent

**Problem:** Sem gestão dedicada da categoria sub-21, os regens e jovens da base ficam invisíveis para o técnico e não podem ser integrados estrategicamente ao time principal nem testados em amistosos.

**Approach:** Implementar o módulo `youth.rs` para gerenciar atletas sub-21 e sua promoção imediata via `UserCommand::PromoteYouthPlayer`, expondo DTOs com faixa de potencial qualitativa e a tela isolada `app/ui/src/screens/base/` com `DataTable.tsx` virtualizada e `ConfirmDialog.tsx`.

## Boundaries & Constraints

**Always:** Manter separação entre elenco profissional e sub-21 até a promoção; exibir faixa de potencial apenas em forma qualitativa (estrelas/rótulo, nunca número oculto); permitir escalação de sub-21 exclusivamente em amistosos antes da promoção (em competições oficiais apenas se promovido); usar `DataTable.tsx`, `ConfirmDialog.tsx` se ação irreversível, `GameClient` e `i18n/pt-BR/`; atualização atômica de `World` via `apply.rs`.

**Never:** Expor o potencial numérico oculto do jogador; permitir escalação de júnior não promovido em campeonato oficial; duplicar lógica de filtro/ordenação da tabela fora dos helpers/DTOs; implementar negociação de contrato de base nesta story.

## I/O & Edge-Case Matrix

| Scenario | Input / State | Expected Output / Behavior | Error Handling |
|----------|--------------|---------------------------|----------------|
| Abertura da tela Base | Clube com elenco sub-21 populado na criação ou por regens | `BaseView` lista juniores com posição, características (`TraitId`), idade, força, faixa de potencial qualitativa e selo **Craque** (`is_craque`) quando o júnior já nasceu com o título | Estado vazio amigável se sem juniores |
| Promover júnior | `UserCommand::PromoteYouthPlayer(PlayerId)` para atleta sub-21 do clube | Move jogador imediatamente para o elenco profissional, atualiza `SquadView` e `BaseView` e dispara evento | N/A |
| Amistoso com sub-21 | Escalação tática para partida de tipo amistoso incluindo atleta sub-21 | Validador tático aceita júnior na relação do amistoso mantendo status sub-21 | Bloqueado em jogos oficiais com erro tipado |
| Promoção inválida | `PlayerId` já profissional, de outro clube ou elenco cheio acima de limite | Comando rejeitado sem mutação no `World` | `CommandError::InvalidYouthPromotion` + i18n |

</frozen-after-approval>

## Code Map

- `crates/core/src/entities/player.rs` -- indicador `SquadTier::{Senior, YouthU21}` e mapeamento qualitativo de potencial
- `crates/core/src/living_world/youth.rs` -- regras de elegibilidade sub-21, promoção imediata e permissão em amistosos
- `crates/core/src/tactics.rs` -- validação permitindo `YouthU21` em escalações de amistosos e restringindo jogos oficiais a `Senior`
- `crates/engine/src/views/squad.rs` e `app/ui/src/bindings.ts` -- `YouthSquadView` / `YouthPlayerDto` com posição, `TraitId`, idade, força e faixa qualitativa
- `app/ui/src/screens/base/` -- rota isolada com `DataTable.tsx`, `StarRating.tsx` e `ConfirmDialog.tsx` para ação `Promover`

## Tasks & Acceptance

**Execution:**
- [ ] `crates/core/src/entities/player.rs` e `crates/core/src/living_world/youth.rs` -- adicionar `SquadTier::YouthU21`, promoção instantânea e conversão qualitativa de potencial -- separar base e profissional sem expor número oculto
- [ ] `crates/core/src/tactics.rs`, `crates/core/src/command.rs` e `crates/core/src/apply.rs` -- implementar `UserCommand::PromoteYouthPlayer` e liberar sub-21 na escalação de amistosos -- garantir efeito imediato e guarda em oficiais
- [ ] `crates/engine/src/views/squad.rs` e `app/ui/src/screens/base/` -- expor `YouthSquadView` via `specta` e implementar tela `Base` com `DataTable.tsx` e `ConfirmDialog.tsx` -- cumprir UX-DR45
- [ ] `crates/core/tests/youth_tests.rs` e `app/ui/src/__tests__/base.test.tsx` -- testar listagem, faixa qualitativa, promoção imediata e escalação em amistosos vs oficiais -- assegurar conformidade integral

**Acceptance Criteria:**
- Given a tela Base aberta, when carrega os dados via `GameClient`, then lista os juniores sub-21 com posição, características, idade, força e faixa qualitativa de potencial e o botão `Promover`.
- Given um júnior sub-21 listado, when o usuário confirma `Promover`, then o atleta passa imediatamente a integrar o elenco profissional no `World` e nas views de elenco/tática.
- Given um amistoso agendado, when o usuário escala um júnior sub-21, then a escalação é aceita sem exigir promoção definitiva, enquanto competições oficiais continuam exigindo promoção prévia.

## Implementation Notes

## Spec Change Log

- **2026-12-01 (renegociação aprovada pelo usuário):** Incluído o selo visual **Craque** (`is_craque: bool`) no `YouthPlayerDto` e na `BaseView` para destacar juniores/regens que já nasceram com o título permanente de Craque.

## Review Triage Log

## Design Notes

O campo `SquadTier` no próprio `Player` evita mover structs entre arenas distintas e preserva histórico e `PlayerId` intactos na promoção; a faixa de potencial mapeia `potential` para 5 níveis qualitativos (`PotentialTier`) antes da serialização no DTO.

```rust
pub enum SquadTier { Senior, YouthU21 }
pub enum PotentialTier { Modest, Useful, Promising, High, Generational }
pub struct YouthPlayerDto {
    pub id: PlayerId, pub name: String, pub position: Position,
    pub traits: Vec<TraitId>, pub age: u8, pub overall: u8,
    pub potential_tier: PotentialTier, pub is_craque: bool,
}
```

## Verification

**Commands:**
- `cargo test -p uaifoot-core youth` -- expected: promoção imediata, restrição em jogo oficial e liberação em amistoso passam
- `pnpm --filter uaifoot-ui test base` -- expected: tabela de juniores, faixa qualitativa e diálogo de promoção passam
