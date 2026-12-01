---
title: "Story 20.3: Presets de dificuldade / Modo Overhaul no Novo Jogo"
type: 'feature'
created: '2026-12-01'
status: 'ready-for-dev'
route: 'dispatch'
review_loop_iteration: 0
context:
  - '{project-root}/_bmad-output/implementation-artifacts/epic-20-context.md'
---

<frozen-after-approval reason="human-owned intent — do not modify unless human renegotiates">

## Intent

**Problem:** Jogadores veteranos (como fãs do mod Brasfoot Overhaul) buscam carreiras mais difíceis — maior desgaste físico, lesões mais severas, IA de mercado mais agressiva e diretoria mais exigente — sem precisar editar manualmente arquivos `.ron`.

**Approach:** Adicionar `DifficultyPreset` (`Classico`, `Desafiador`, `Personalizado`) nas opções de `new_game`, aplicando multiplicadores inteiros em pontos-base sobre o `RuleSet` embutido no save (fadiga, lesões, agressividade de mercado da IA e rigor de diretoria/reputação).

## Boundaries & Constraints

**Always:** Usar exclusivamente aritmética inteira em pontos-base (`5_000..=20_000`, onde `10_000` = 1,0× padrão); salvar os multiplicadores aplicados em `FixedSaveOptions` para manter determinismo total e exibição clara na tela Configurações (somente leitura); garantir que `Classico` mantenha 100% dos números calibrados da `1.0.0`.

**Never:** Introduzir compensação artificial ("rubber-banding") nos placares; usar floats; alterar a dificuldade após criar o save se ela modificar a calibragem estrutural.

## I/O & Edge-Case Matrix

| Scenario | Input / State | Expected Output / Behavior | Error Handling |
|----------|--------------|---------------------------|----------------|
| Preset `Classico` | Multiplicadores `10_000` (1,0×) | Comportamento idêntico à `1.0.0` | N/A |
| Preset `Desafiador (Overhaul)` | Fadiga `12_500`, lesões `13_000`, mercado IA `13_000`, rigor diretoria `12_000` | Elencos cansam mais rápido, IA disputa reforços com mais firmeza e diretoria cobra metas mais cedo | N/A |
| Preset `Personalizado` | Sliders dentro de `5_000..=20_000` | Valida faixas antes de `new_game` | `CoreError::InvalidRange` fora da faixa |

</frozen-after-approval>

## Code Map

- `crates/rules/src/career_rules.rs` -- `DifficultyModifiers` e presets nomeados
- `crates/core/src/world.rs` -- persistência em `FixedSaveOptions` e aplicação nos sistemas de fadiga, lesão, mercado e confiança
- `app/ui/src/screens/novo-jogo/` -- seletor visual **Clássico / Desafiador (Overhaul) / Personalizado** com resumo claro dos efeitos

## Tasks & Acceptance

**Execution:**
- [ ] `crates/rules/src/` e `crates/core/src/` -- adicionar `DifficultyModifiers` inteiros e aplicar em recuperação/lesões, mercado IA e confiança da diretoria -- zero impacto no preset `Classico`
- [ ] `app/ui/src/screens/novo-jogo/` e `screens/configuracoes/` -- adicionar seletor de preset no Novo Jogo e exibição somente leitura em Configurações -- clareza ao usuário
- [ ] `crates/core/tests/` -- testar que `Classico` preserva o hash `1.0.0` e que `Desafiador` aumenta fadiga/exigência de forma determinística -- validar calibragem

**Acceptance Criteria:**
- Given o assistente de Novo Jogo, when o usuário escolhe **Desafiador (Overhaul)** ou **Personalizado**, then os multiplicadores inteiros são aplicados de forma determinística no `World` e ficam visíveis nas opções fixas do save.

## Verification

**Commands:**
- `cargo test -p uaifoot-core -- difficulty_presets` -- expected: `Classico` preserva regressão e `Desafiador` aplica multiplicadores sem erro
