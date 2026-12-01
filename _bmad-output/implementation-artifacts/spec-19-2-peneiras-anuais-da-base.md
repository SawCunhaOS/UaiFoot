---
title: "Story 19.2: Peneiras anuais da base com jovens estrangeiros"
type: 'feature'
created: '2026-12-01'
status: 'ready-for-dev'
route: 'dispatch'
review_loop_iteration: 0
context:
  - '{project-root}/_bmad-output/implementation-artifacts/epic-19-context.md'
---

<frozen-after-approval reason="human-owned intent — do not modify unless human renegotiates">

## Intent

**Problem:** A geração automática de regens mantém os elencos vivos, mas o momento de avaliar jovens numa **peneira anual** — incluindo promessas estrangeiras (ex.: sul-americanas) com potencial estimado (CPE) — traz decisão estratégica direta para o técnico na base.

**Approach:** Implementar `crates/core/src/living_world/tryouts.rs`, disparado uma vez por temporada na data configurada em `TryoutRules`, gerando de 3 a 5 candidatos (16–20 anos) via `SeedTree` (com percentual de estrangeiros proporcional ao nível da base/CT e reputação) e entregando `InboxItem::Peneira` para o usuário escolher quem integrar à base sub-21.

## Boundaries & Constraints

**Always:** Usar `SeedTree::stream(seed, SystemTag::Peneira, ..)` para gerar nomes (pelo país do candidato), atributos iniciais e potencial oculto; exibir na UI apenas a faixa qualitativa de potencial (CPE), nunca o número oculto; respeitar o limite máximo de juniores da academia (padrão 18, configurável); aplicar política padrão automática se o prazo do `InboxItem` vencer.

**Never:** Revelar o potencial numérico oculto; estourar o teto da base sub-21; usar `HashMap` ou floats no core.

## I/O & Edge-Case Matrix

| Scenario | Input / State | Expected Output / Behavior | Error Handling |
|----------|--------------|---------------------------|----------------|
| Data da peneira anual | Clube com vagas na base sub-21 | Gera 3–5 candidatos (incluindo estrangeiros conforme estrutura) e envia `InboxItem::Peneira` | N/A |
| Usuário seleciona candidatos | `UserCommand::SelectTryoutCandidates { ids }` dentro do teto da academia | Candidatos escolhidos entram em `juniores` do clube; demais são dispensados | `CommandError::AcademyFull` se exceder teto |
| Prazo vence sem resposta | Dia fecha após prazo | Política padrão integra os melhores avaliados até o limite de vagas | Evento no feed |

</frozen-after-approval>

## Code Map

- `crates/rules/src/club_rules.rs` -- `TryoutRules` (data anual, qtd candidatos, teto da base, chance de estrangeiros por nível de base)
- `crates/core/src/living_world/tryouts.rs` -- geração determinística de candidatos e integração à base
- `crates/engine/src/views/youth.rs` e `app/ui/src/screens/base/` -- modal/painel de avaliação da peneira com CPE e seleção

## Tasks & Acceptance

**Execution:**
- [ ] `crates/rules/src/club_rules.rs` e `crates/core/src/living_world/tryouts.rs` -- implementar geração sazonal de peneiras (com jovens locais e estrangeiros) e integração por `UserCommand` + política padrão -- determinismo completo
- [ ] `crates/engine/src/views/youth.rs` e `app/ui/src/screens/base/` -- construir tela/modal de Peneira exibindo idade, posição, características, bandeira e CPE (faixa qualitativa) -- decisão rápida e clara
- [ ] `crates/core/tests/` -- testar geração determinística, limite da academia, proporção de estrangeiros por nível de base e política padrão no vencimento -- cobrir bordas

**Acceptance Criteria:**
- Given a data anual de peneira, when o dia roda, then o clube recebe 3–5 jovens candidatos (16–20 anos, com chance de estrangeiros conforme estrutura da base) exibindo apenas a faixa qualitativa de potencial (CPE), podendo integrá-los à base sub-21 até o teto configurado.

## Verification

**Commands:**
- `cargo test -p uaifoot-core -- living_world::tryouts` -- expected: geração, teto da base e política padrão passam
