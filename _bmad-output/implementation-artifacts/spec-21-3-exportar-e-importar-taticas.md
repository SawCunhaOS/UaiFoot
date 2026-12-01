---
title: "Story 21.3: Exportar e importar táticas"
type: 'feature'
created: '2026-12-01'
status: 'ready-for-dev'
route: 'dispatch'
review_loop_iteration: 0
context:
  - '{project-root}/_bmad-output/implementation-artifacts/epic-21-context.md'
---

<frozen-after-approval reason="human-owned intent — do not modify unless human renegotiates">

## Intent

**Problem:** Jogadores que montam uma formação customizada com funções e instruções detalhadas precisam recriá-la manualmente em cada novo save ou ao trocar de clube.

**Approach:** Criar o formato leve `TacticPreset` (JSON versionado contendo formação, postura, estilo, marcação, concentração de ataques e funções/instruções por célula da grade, sem IDs de jogadores) com botões **Exportar tática** e **Importar tática** na tela de Tática.

## Boundaries & Constraints

**Always:** Validar todo JSON importado como entrada não confiável (schema estrito `deny_unknown_fields`, células dentro da grade do `RuleSet` ativo, sem `unwrap`/`panic`); manter o arquivo independente de `PlayerId` para funcionar em qualquer clube/save; aplicar a tática importada via `UserCommand` normal entrando no log de replay (determinismo preservado).

**Never:** Incluir IDs específicos de jogadores ou clubes no arquivo de tática; aceitar coordenadas fora da grade do `RuleSet` vigente.

## I/O & Edge-Case Matrix

| Scenario | Input / State | Expected Output / Behavior | Error Handling |
|----------|--------------|---------------------------|----------------|
| Exportar tática atual | Escalação tática configurada | Grava/baixa `<nome>.uaitactic.json` contendo formação, estilo, postura, marcação, foco e funções por célula | N/A |
| Importar tática válida | `.uaitactic.json` compatível com a grade | Aplica formação/instruções via `UserCommand` e escala automaticamente os melhores jogadores disponíveis para cada célula | `ToastBanner` de confirmação |
| Arquivo inválido ou grade incompatível | JSON malformado ou célula fora da grade | Rejeita sem alterar a tática atual | Erro claro em `pt-BR`/`en`/`es` |

</frozen-after-approval>

## Code Map

- `crates/engine/src/dto.rs` e `crates/engine/src/session.rs` -- `TacticPreset` e validação contra `RegrasTatica`
- `app/ui/src/screens/tatica/` -- botões "Exportar tática" e "Importar tática" via `GameClient`

## Tasks & Acceptance

**Execution:**
- [ ] `crates/engine/src/` -- definir `TacticPreset` (`#[serde(deny_unknown_fields)]`), serialização e validação contra a grade do `RuleSet` -- segurança contra entrada não confiável
- [ ] `app/ui/src/screens/tatica/` -- adicionar exportação/importação de `.uaitactic.json` (download/upload no navegador e diálogo nativo no Tauri) -- reuso entre saves
- [ ] `crates/engine/tests/` -- testar round-trip export → import em outro clube e rejeição de arquivo malformado -- garantir determinismo no replay

**Acceptance Criteria:**
- Given uma tática configurada na tela de Tática, when o usuário exporta e importa em outro clube ou outro save, then formação, estilo, postura, marcação, foco e funções por célula são aplicados corretamente via `UserCommand` registrado no replay.

## Verification

**Commands:**
- `cargo test -p uaifoot-engine -- tactic_preset` -- expected: round-trip e rejeição de JSON inválido passam
