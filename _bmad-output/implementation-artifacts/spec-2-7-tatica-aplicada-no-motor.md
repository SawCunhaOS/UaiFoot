---
title: "Story 2.7: Tática aplicada no motor"
type: 'feature'
created: '2026-11-29'
status: 'done'
followup_review_recommended: true
baseline_revision: '8c272f07dc4e4fae9dc534729545b748550fc83c'
route: 'dispatch'
review_loop_iteration: 0
context:
  - '{project-root}/_bmad-output/implementation-artifacts/epic-2-context.md'
---

<frozen-after-approval reason="human-owned intent — do not modify unless human renegotiates">

## Intent

**Problem:** O motor minuto a minuto precisa traduzir escolhas táticas do técnico — formação, postura, estilo, funções, instruções individuais e posicionamento na grade — em modificadores reais de força efetiva sem exigir microgerenciamento de planilha.

**Approach:** Modelar a grade tática e a tabela de encaixe entre formações como dados em `uaifoot-rules`, validar escalações e numeração única em `crates/core/src/tactics.rs` via `UserCommand`, e injetar os bônus de encaixe, postura, estilo e atributo Tática do técnico no cálculo de disputa do `match_sim`.

## Boundaries & Constraints

**Always:** Determinismo estrito AD-3 com inteiros em pontos-base (`0..10_000`), sem float, `HashMap` ou I/O em `uaifoot-core`; escrita única AD-2 via `Command`/`apply` antes do `MatchDay`; validação de inelegíveis e numeração única no clube; exposição via DTOs em `uaifoot-engine`.

**Never:** Aplicar insatisfação por troca de número de camisa (`0.3`), simular física de bola 2D ou permitir pânico ao receber `UserCommand` com jogador suspenso, lesionado ou camisa repetida.


**Decision (Grade tática):** Definir no `RuleSet` grade tática de `5` faixas laterais × `6` níveis de profundidade para o posicionamento dos jogadores de linha.

## I/O & Edge-Case Matrix

| Scenario | Input / State | Expected Output / Behavior | Error Handling |
|----------|--------------|---------------------------|----------------|
| Escalação válida | `UserCommand::DefinirEscalacao` com 11 elegíveis, células da grade, postura, estilo, funções e cobradores | Mapeia células para posições reais (lateral avançado vira `ALA`, volante recuado vira `ZAG`), calcula encaixe × Tática do técnico e grava tática | N/A |
| Autoescalação e rodízio | Pedido de escalação automática com titulares abaixo de 70% de condição | Seleciona melhor XI disponível por condição atual e retorna lista de sugestão de rodízio para titulares `< 70%` | N/A |
| Jogador inelegível ou camisa duplicada | Escalação contendo suspenso/lesionado ou `UserCommand` com número já usado no elenco | Comando rejeitado mantendo estado anterior intacto | `CoreError::PlayerIneligible` / `CoreError::DuplicateShirtNumber` |

</frozen-after-approval>


## Code Map

- `crates/rules/src/player_rules.rs` -- dimensões da grade, matriz de encaixe formação × formação e pesos de postura/estilo
- `crates/core/src/tactics.rs` -- `Escalacao`, `Formation`, `Posture`, `PlayStyle`, mapeamento célula→posição, autoescalação e rodízio
- `crates/core/src/command.rs` -- variantes `UserCommand::DefinirEscalacao` e `UserCommand::DefinirNumeracao`
- `crates/core/src/apply.rs` -- validação de elegibilidade e numeração única na aplicação de comandos
- `crates/core/src/match_sim/minute.rs` -- consumo de encaixe, postura, estilo, funções, instruções e atributo Tática do técnico
- `crates/engine/src/views/tactics.rs` -- DTO `TacticsView` com grade, XI, sugestões de rodízio e numeração

## Tasks & Acceptance

**Execution:**
- [x] `crates/rules/src/player_rules.rs` -- definir dimensões da grade, formações do pack e matriz de encaixe em pontos-base -- manter balanceamento configurável em dados
- [x] `crates/core/src/tactics.rs` -- implementar `Escalacao`, resolução de posição pela grade, encaixe ponderado pelo atributo Tática do técnico, autoescalação e sugestão de rodízio (`< 70%`) -- centralizar regras táticas sem duplicação
- [x] `crates/core/src/command.rs` -- adicionar `DefinirEscalacao`, `DefinirNumeracao` e checagens em `apply.rs` -- garantir escrita única sem números repetidos nem inelegíveis
- [x] `crates/core/src/match_sim/minute.rs` -- integrar modificadores de postura, estilo, funções, instruções individuais e cobradores -- refletir tática diretamente nas chances do motor
- [x] `crates/engine/src/views/tactics.rs` -- projetar `TacticsView` para UI e CLI -- expor estado tático completo via DTO
- [x] `crates/core/src/tactics.rs` -- escrever testes unitários cobrindo matriz I/O, encaixe e rejeição de erros -- validar determinismo e casos de borda

**Acceptance Criteria:**
- Given uma `Escalacao` com formação (`4-4-2`, `4-3-3`, `4-2-3-1`, `3-5-2`, `5-3-2`, `4-5-1` e variações do pack), postura, estilo, capitão, cobradores, função e instruções individuais, when `UserCommand::DefinirEscalacao` é enviado, then a célula na grade define a posição real e escalar suspenso ou lesionado devolve erro.
- Given duas formações em confronto, when o motor calcula a força efetiva, then aplica o encaixe do `RuleSet` amplificado pelo atributo Tática do técnico.
- Given um pedido de autoescalação e definição de numeração, when executados, then o melhor XI por condição é montado com sugestão de rodízio para titulares `< 70%` e sem números repetidos no clube.

## Implementation Notes

- Os tipos de dados taticos (`Celula`, `Formation`, `Posture`, `PlayStyle`, `Funcao`, `RegrasTatica`) ficam em `uaifoot-rules`, em `RuleSet.tatica`; `core::tactics` os reexporta e concentra as regras.
- O encaixe depende do adversario: e calculado no apito inicial, nao ao gravar o comando. A Tatica do tecnico amplia so o bonus, nunca o onus.
- `Coach.tatica` e novo; no pack e opcional (padrao 10, faixa 1..=20).
- `DefinirEscalacao` vale se couber na grade e nas formacoes de algum `RuleSet`; no jogo, quem ficou inelegivel e trocado (AD-16) e, se a escalacao nao couber nas regras da partida, vale a automatica.
- Cobrador de falta e gravado, mas o motor ainda nao tem cobranca direta de falta.
- `FORMAT_VERSION` 11, com `tests/golden/save-v11.*`.

## Spec Change Log

## Review Triage Log

### 2026-11-30 — Review pass
- verdicts: 49 findings — high 0, medium 11, low 33, false 5, maybe-false 0
- findings:
  - `[low]` `[patch]` Custo de marcar é pago mesmo sem alvo em campo — o doc de `Instrucao::Marcar` passou a dizer isso.
  - `[medium]` `[patch]` Marcar o goleiro adversário reduzia a nota do gol — o corte nunca vale para `GOL`; teste.
  - `[low]` `[reject]` Encaixe usa o nome da formação, não as células — o spec separa formação e posição na grade e não pede coerência; explorar exige escolha deliberada e a correção pede regra nova.
  - `[medium]` `[patch]` Save carregado com tática ou numeração inválida era aceito — validação estrutural no carregamento.
  - `[medium]` `[patch]` Teste do dia de jogo passaria mesmo ignorando a tática — compara só o resultado de `run_day`.
  - `[low]` `[reject]` Com menos de 11 aptos não se salva tática — a matriz exige 11 elegíveis; caso raro.
  - `[low]` `[reject]` `TacticsView` mostra o XI gravado, não o que vai a campo — expõe `elegivel`; prévia seria superfície nova.
  - `[low]` `[reject]` Não há remover nem trocar camisas — fora do pedido; adiciona comandos.
  - `[low]` `[reject]` Substituto de inelegível perde função e instruções — comportamento deliberado (padrão).
  - `[low]` `[patch]` Fórmula de condição duplicada — função única `fator_condicao`.
  - `[low]` `[reject]` Técnicos do sample todos com Tática 10 — dado de balanceamento para a calibragem.
  - `[low]` `[reject]` IA sempre no 4-3-3 — tática da IA não é desta story.
  - `[low]` `[reject]` Matriz de encaixe assimétrica sem regra — valores provisórios (2.10).
  - `[medium]` `[patch]` `RuleSet.tatica` obrigatório sem subir o schema do pack — `SCHEMA_VERSION` 9.
  - `[low]` `[reject]` (intenção) Formação desacoplada das células — mesma razão acima.
  - `[low]` `[reject]` (intenção) Rodízio da view cobre o XI salvo, não o automático — é o caso de uso do rodízio; o core devolve os dois.
  - `[low]` `[reject]` (intenção) XI automático incompleto não é salvável — mesma razão dos 11.
  - `[false]` `[reject]` (intenção) Clubes sem tática ganham capitão e escolha por condição — é o que a matriz pede.
  - `[low]` `[reject]` (intenção) Goleiro sem fator tático, substitutos neutros, encaixe no apito — desenho.
  - `[false]` `[reject]` (intenção) Onus de encaixe não escala com Tática — a Tática "aumenta o bônus".
  - `[low]` `[reject]` (intenção) Tática do técnico não varia no sample — mesma razão acima.
  - `[false]` `[reject]` (intenção) Ajuste de inelegíveis e limite 1..=99 além da intenção — exigidos pela AD-16 e pela numeração.
  - `[low]` `[patch]` (intenção) Peso de condição fixo no core e 5×6 não imposto — peso unificado; as dimensões são dado do `RuleSet`.
  - `[false]` `[reject]` (intenção) Multiplicadores fora de `0..10_000` — são pontos-base em torno de 10000.
  - `[low]` `[reject]` (intenção) Rejeição só testada via fila — a mesma função valida a aplicação.
  - `[medium]` `[patch]` (intenção) Ligação do dia de jogo não isolada — mesmo patch do teste.
  - `[low]` `[patch]` (intenção) Um único teste no engine — view ampliada.
  - `[low]` `[reject]` (intenção) Valores do sample não asseridos — dados provisórios; validação cobre o formato.
  - `[false]` `[reject]` (intenção) CLI/web não consomem — a intenção pede DTOs no engine.
  - `[medium]` `[patch]` Marcação no goleiro adversário — mesmo patch.
  - `[medium]` `[patch]` Um jogador com várias marcações enfraquecia o time todo — no máximo uma por vaga.
  - `[medium]` `[patch]` Estado tático gravado não validado no carregamento — mesmo patch.
  - `[low]` `[reject]` Células diferentes da formação declarada — mesma razão acima.
  - `[low]` `[reject]` Clube desfalcado não salva tática — mesma razão dos 11.
  - `[low]` `[reject]` Autoescalação gulosa não é ótima — limite anotado com `ponytail:`.
  - `[medium]` `[patch]` Dia de jogo com a tática salva não fixado — teste corrigido.
  - `[medium]` `[patch]` `simulate_match` com tática salva sem teste — `single_matches_follow_the_saved_lineup`.
  - `[low]` `[patch]` Comandos inválidos na fila de um save sem teste — casos em `check_options`.
  - `[low]` `[patch]` Queda para a automática em outra grade sem teste — caso com segundo conjunto.
  - `[low]` `[patch]` Menos de 11 em campo com tática salva sem teste — caso com 9.
  - `[low]` `[patch]` Efeito de capitão e marcador ao sair sem teste — asserções diretas.
  - `[low]` `[patch]` Ordem dos cobradores sem teste — disputa e pênalti em jogo.
  - `[low]` `[patch]` Tática do técnico do pack sem verificação — técnico 17 conferido no mundo.
  - `[low]` `[patch]` Regras de rejeição de escalação sem teste — casos novos.
  - `[low]` `[patch]` Limites da validação tática do pack sem teste — linhas novas.
  - `[low]` `[patch]` Formação, rodízio e elegibilidade da view sem teste — view ampliada.
  - `[low]` `[reject]` Formação desacoplada (revisor de lacunas) — mesma razão acima.
  - `[low]` `[reject]` Formação desconhecida nas regras da partida joga com encaixe neutro — comportamento razoável.
  - `[medium]` `[patch]` Escalação e numeração gravadas sem validação — mesmo patch do carregamento.

## Auto Run Result

Status: done

**Resumo:** tática como dados no `RuleSet` (grade 5×6, formações, matriz de encaixe, pesos), `core/tactics.rs` com validação, autoescalação, rodízio e numeração, comandos `DefinirEscalacao`/`DefinirNumeracao`, efeito no motor e `TacticsView` no engine.

**Arquivos alterados:**
- `crates/rules/` — dados da tática.
- `crates/core/src/{tactics.rs,tactics/tests.rs}` — novos.
- `crates/core/src/{apply,command,cycle,error,world,inbox}.rs`, `entities/`, `match_sim/` — comandos, estado e efeitos.
- `crates/pack/`, `data/sample/` — `tatica` do técnico, validação, schema 9.
- `crates/save/src/format.rs`, `tests/golden/save-v11.*` — formato 11.
- `crates/engine/` — `views/tactics.rs` e uso da tática salva.
- `tests/determinism.rs` — cobertura.

**Review:** 17 patches (medium 6, low 11), nada adiado, rejeitados com motivo no log acima.

**Revisão de acompanhamento recomendada:** sim (6 patches medium). Risco não verificado: a validação nova no carregamento recusa camisa de quem saiu do clube; o futuro mercado de transferências precisa removê-la, e os patches não passaram por revisão independente.

**Verificação (após os patches):** `cargo fmt --check` ok; `cargo clippy --workspace --all-targets -- -D warnings` sem avisos; `cargo test -p uaifoot-rules -p uaifoot-core tactics` 14 passaram; `cargo test --workspace` 230 passaram; `pack validate data/sample` ok; `cargo deny check` ok.

**Riscos residuais:** o encaixe usa o nome da formação declarada, mesmo que as células formem outro desenho; cobrador de falta é gravado sem efeito; pesos e matriz são provisórios (2.10); sem comando de CLI para tática; saves v10 e packs com schema 8 são recusados.

## Design Notes

A célula da grade (`col: 0..5`, `row: 0..6`) resolve a posição efetiva do atleta via tabela determinística do `RuleSet` antes de consultar a familiaridade da Story 2.1, enquanto a matriz de encaixe retorna um multiplicador em pontos-base escalado linearmente pelo atributo Tática (`1..20`) do `Coach`.

```rust
pub struct Escalacao {
    pub formation: FormationId,
    pub posture: Posture,
    pub styles: Vec<PlayStyle>,
    pub starters: Vec<GridSlotAssignment>,
    pub captain: PlayerId,
    pub takers: SetPieceTakers,
}
```

## Verification

**Commands:**
- `cargo test -p uaifoot-rules -p uaifoot-core tactics` -- expected: todos os testes de grade, encaixe, autoescalação, rodízio e validação de erros passam
- `cargo clippy --workspace --all-targets -- -D warnings` -- expected: zero warnings ou violações de lint
