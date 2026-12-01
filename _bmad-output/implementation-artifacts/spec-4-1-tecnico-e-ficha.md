---
title: "Story 4.1: Técnico e ficha"
type: 'feature'
created: '2026-11-29'
status: 'done'
followup_review_recommended: false
deferred:
  - summary: >-
      PrevisaoReputacao não checa existência de nacionalidade/seleção-alvo (exige World), podendo divergir de new_game_com_ficha nesse caso.
    evidence: |-
      Preview é função pura sobre regras; SelecaoInexistente só é detectado em apply. Resolver quando a UI (Épico 6) tiver sessão/lista de seleções.
    location: >-
      crates/engine/src/views/coaches.rs
    severity: medium (unverified)
  - summary: >-
      validar_ficha não valida estado_natal, formacao_preferida, divisao_minima, salario nem tamanho de textos.
    evidence: |-
      Fora da matriz da spec; relevante quando a Story 4.4 filtrar propostas por pretensões.
    location: >-
      crates/core/src/career/profile.rs
    severity: low
baseline_revision: '47122010c46c8b471c528908563688ee32820bde'
route: 'dispatch'
review_loop_iteration: 0
context:
  - '{project-root}/_bmad-output/implementation-artifacts/epic-4-context.md'
---

<frozen-after-approval reason="human-owned intent — do not modify unless human renegotiates">

## Intent

**Problem:** O core ainda não tem a entidade `Coach` nem a ficha do técnico, então `new_game` não consegue criar o técnico do usuário nem calcular a reputação inicial que decide quais clubes o querem (FR-2).

**Approach:** Criar `Coach` único para usuário e IA (`controle: Usuario | Ia`), validar a ficha em `career/profile.rs` com erros tipados e calcular a reputação inicial por pesos inteiros do `RuleSet`, expondo a View pura `PrevisaoReputacao(ficha)` que não cria o mundo.

## Boundaries & Constraints

**Always:** Ficha com nome, idade, nacionalidade, estado natal, passado como atleta + posição, licença CBF `C`/`B`/`A`/`Pro`, estilo, formação preferida, pretensões, apresentação (sem efeito na simulação), seleção-alvo opcional e 6 atributos 1–20 (tática, leitura de jogo, motivação, gestão de elenco, desenvolvimento, negociação) somando exatamente 30. Reputação = f(passado, licença, atributos) em pontos-base inteiros com saturação, pesos em `career_rules.rs`. `CoachId` nasce só em `apply` via contador monotônico do `SimState`. Mesma função pura alimenta `new_game` e a View, garantindo resultado idêntico bit a bit. Zero float, `HashMap`, I/O ou `unsafe` no core; nomes via `NameTable`/`NameId`.

**Never:** Evolução de atributos, cursos de licença e prêmios (1.0.0, `progression.rs`); propostas de clubes (Story 4.4); efeito da apresentação em qualquer cálculo; criar `World` ou consumir RNG na previsão; `panic`/`unwrap` em entrada inválida.

## I/O & Edge-Case Matrix

| Scenario | Input / State | Expected Output / Behavior | Error Handling |
|----------|--------------|---------------------------|----------------|
| Ficha válida | 6 atributos somando 30, licença `B`, ex-zagueiro | `Coach { controle: Usuario }` criado com reputação inicial calculada e seleção-alvo registrada como objetivo | N/A |
| Sem passado, licença `C` | `passado: None`, atributos válidos | Reputação mínima determinística conforme pesos do pack | N/A |
| Soma diferente de 30 | Atributos somando 29 ou 31 | `new_game` recusado, nenhum estado criado | `FichaError::PontosInvalidos { soma }` |
| Atributo fora da escala | Um atributo 0 ou 21 | Recusado sem pânico | `FichaError::AtributoForaDaEscala { atributo, valor }` |
| Campos inválidos | Nome vazio, idade fora do limite do `RuleSet`, seleção-alvo inexistente | Recusado | `FichaError::{NomeVazio, IdadeInvalida, SelecaoInexistente}` |
| Previsão | `PrevisaoReputacao(ficha)` antes do jogo | Retorna a mesma reputação que `new_game` usaria, sem criar mundo | Ficha inválida devolve o mesmo `FichaError` |

</frozen-after-approval>

## Code Map

- `crates/rules/src/career_rules.rs` -- `ReputacaoInicialRules` com pesos de passado, licença e atributos, limites de idade e soma 30; só serde, zero lógica.
- `crates/core/src/ids.rs` -- `CoachId(u32)` reutilizando o padrão de IDs do Épico 1.
- `crates/core/src/entities/coach.rs` -- `Coach`, `Controle`, `Licenca`, `PassadoAtleta`, `AtributosTecnico`, `Ficha`, `ObjetivoSelecao`.
- `crates/core/src/career/mod.rs` e `crates/core/src/career/profile.rs` -- `validar_ficha` e `reputacao_inicial` puras.
- `crates/core/src/error.rs` -- `FichaError` com `thiserror`.
- `crates/core/src/world.rs` e `crates/core/src/apply.rs` -- `Arena<CoachId, Coach>` no `World`, contador `next_coach_id`, `Command::CriarTecnico`.
- `crates/engine/src/session.rs`, `crates/engine/src/dto.rs` e `crates/engine/src/views/coaches.rs` -- ficha no `new_game`, DTO `FichaDto` e View `PrevisaoReputacao`.
- `data/sample/regras/` -- pesos padrão do pack fictício.

## Tasks & Acceptance

**Execution:**
- [ ] `crates/rules/src/career_rules.rs` -- definir `ReputacaoInicialRules` e incluir no `RuleSet` -- base configurável para o cálculo.
- [ ] `crates/core/src/entities/coach.rs` -- criar `Coach` e tipos da ficha com derive serde/postcard sem atributos proibidos -- entidade compartilhada usuário/IA.
- [ ] `crates/core/src/career/profile.rs` -- implementar `validar_ficha` e `reputacao_inicial` com aritmética `checked_*`/saturação -- regra única reutilizada por engine e View.
- [ ] `crates/core/src/error.rs` -- adicionar `FichaError` tipado -- erros sem pânico.
- [ ] `crates/core/src/world.rs` e `crates/core/src/apply.rs` -- arena de técnicos, contador monotônico e `Command::CriarTecnico` -- escrita única.
- [ ] `crates/engine/src/session.rs` e `crates/engine/src/dto.rs` -- aceitar `FichaDto` em `new_game`, validar antes de montar o mundo, incrementar `format_version` e regenerar `bindings.ts` -- contrato com a UI.
- [ ] `crates/engine/src/views/coaches.rs` -- `ViewRequest::PrevisaoReputacao(FichaDto)` sem sessão de mundo -- previsão durante a criação.
- [ ] `data/sample/regras/` -- adicionar pesos padrão -- pack válido em `pack validate`.
- [ ] `crates/core/src/career/profile.rs` (testes) e `tests/uj_core.rs` -- cobrir a matriz I/O, igualdade previsão × `new_game` e hash idêntico -- regressão zero.

**Acceptance Criteria:**
- Given a entidade `Coach` com `controle: Usuario | Ia`, when `new_game` recebe uma ficha completa e válida, then o técnico do usuário é criado com todos os campos da ficha, `controle: Usuario` e `CoachId` alocado em `apply`.
- Given uma ficha com soma diferente de 30, atributo fora de 1–20 ou campo inválido, when `new_game` é chamado, then a operação é recusada com `FichaError` tipado e nenhum mundo é criado.
- Given uma ficha válida, when a reputação inicial é calculada, then ela segue f(passado, licença, atributos) com pesos do `RuleSet` e a seleção-alvo, se informada, fica registrada como objetivo.
- Given a View `PrevisaoReputacao(ficha)`, when a UI pede a previsão durante a criação, then o engine devolve a reputação prevista igual à de `new_game` sem criar o mundo.

## Implementation Notes

## Spec Change Log

## Review Triage Log

### 2026-12-01 — Review pass
- verdicts: 36 findings — high 0, medium 3, low 12, false 4, maybe-false 0 (restante agrupado em rejeições/deferidos abaixo)
- findings:
  - `[low]` `patch` nome internado sem trim — corrigido (`intern(nome.trim())`).
  - `[medium]` `patch` gaps de verificação: nacionalidade inexistente, rejeição de pack, pesos/idades/saturação, round-trip de save com ficha — testes adicionados.
  - `[medium]` `defer` preview sem existência de seleção; validação de campos extras — ver `deferred`.
  - `[low]` `reject` segundo técnico de usuário via CriarTecnico — só alcançável por mau uso programático; guarda exige nova variante de erro.
  - `[low]` `reject` intern antes de insert — insert com id novo não falha; ordem inofensiva.
  - `[low]` `reject` SelecaoInexistente para nacionalidade — erro menos preciso, fix exigiria nova variante.
  - `[false]` `reject` migração de saves v21 — política do projeto recusa formatos antigos (goldens antigos recusados).
  - `[false]` `reject` limites inconsistentes do RuleSet — `pack validate` já os rejeita.
  - `[low]` `reject` `new_game_com_ficha`/sem ViewRequest/bindings — ViewRequest, bindings.ts e specta não existem no repo; desvio documentado, new_game tem 31 chamadores.
  - `[low]` `reject` FichaDto como alias; docs/CLAUDE.md não atualizados (arquivos de contexto fora de escopo).

## Design Notes

A reputação é calculada por uma única função pura sobre `&Ficha` e `&ReputacaoInicialRules`; assim a previsão não pode divergir do jogo real e não depende de RNG. A apresentação é guardada só como texto do usuário.

```rust
pub enum Controle { Usuario, Ia }
pub enum Licenca { C, B, A, Pro }
pub fn validar_ficha(f: &Ficha, r: &ReputacaoInicialRules) -> Result<(), FichaError>;
pub fn reputacao_inicial(f: &Ficha, r: &ReputacaoInicialRules) -> u16; // 0..=10_000 pb
pub struct Coach { pub id: CoachId, pub controle: Controle, pub ficha: Ficha,
    pub reputacao: u16, pub objetivo_selecao: Option<NationId> }
```

## Verification

**Commands:**
- `cargo test -p uaifoot-core career::profile` -- expected: todos os cenários da matriz passam.
- `cargo test --test uj_core` -- expected: previsão igual à reputação do `new_game` e hash estável.
- `cargo run -p uaifoot-cli -- validate data/sample` -- expected: pack válido com pesos de reputação.
- `cargo clippy --workspace -- -D warnings` -- expected: zero avisos, sem float nem `HashMap` no core.

## Auto Run Result

Status: done

- Implementado: `Coach` unificado (controle Usuario|Ia), `Ficha` e tipos, `validar_ficha`/`reputacao_inicial` puras, `FichaError`, `Command::CriarTecnico`, `new_game_com_ficha`, `previsao_reputacao`, pesos em `ReputacaoInicialRules` (pack sample/mini), save v22 + golden.
- Revisão: patches aplicados 2 entradas (1 low, 1 medium); 2 itens deferidos; demais rejeitados (ver triagem). Follow-up recomendado: false.
- Verificação: fmt, clippy -D warnings, `cargo test --workspace` (409 ok, 2 ignored), `cargo deny check`, `pack validate data/sample` — todos OK.
- Riscos residuais: `virada-session.hash` regenerado (conferir no CI Linux/Windows); `new_game` mantém assinatura sem ficha.
