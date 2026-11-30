---
title: "Story 2.2: Árbitros e Leis do Jogo como dados"
type: 'feature'
created: '2026-11-29'
status: 'done'
baseline_revision: '0cc2dbfacaa9602166104f5cc0f373646df3ec60'
route: 'dispatch'
review_loop_iteration: 0
followup_review_recommended: false
deferred:
  - summary: >-
      As Leis não expressam o vermelho por segundo amarelo nem a suspensão por vermelho como dados.
    evidence: |-
      O contexto do Épico 2 cita as duas regras; a matriz desta story só pede o limite de 3 amarelos. A Story 2.4 (cartões) precisa delas e o código não deve fixá-las como constantes.
    location: >-
      crates/rules/src/laws.rs
    severity: low
context:
  - '{project-root}/_bmad-output/implementation-artifacts/epic-2-context.md'
---

<frozen-after-approval reason="human-owned intent — do not modify unless human renegotiates">

## Intent

**Problem:** As regras disciplinares, limites de substituição, contagens de tempo da IFAB 2026/27, o protocolo do VAR e o quadro de arbitragem ainda não existem como dados e entidades no `RuleSet` e no `World`, impedindo que packs atualizem regulamentos sem recompilar (FR-12, AD-7).

**Approach:** Modelar `LawsDef` e `VarConfig` em `uaifoot-rules`, criar a entidade `Referee` com escalação determinística e resolução efetiva de VAR por competição em `uaifoot-core`, e validar os arquivos `.ron`/`.json` correspondentes em `uaifoot-pack` e `data/sample/`.

## Boundaries & Constraints

**Always:** Carregar todas as Leis IFAB 2026/27 e configurações de VAR a partir do pack para dentro do `World` em `new_game`, mantendo o mundo autossuficiente. Escalar árbitros exclusivamente via `SeedTree::stream` com `SystemTag::Partida` e `BTreeMap`/fatias ordenadas. Calcular o VAR efetivo como `opcao_do_save.unwrap_or(padrao_do_pack)` somente quando `var_disponivel == true` na competição, rejeitando ativação onde indisponível.

**Never:** Codificar constantes fixas de substituições, cartões ou segundos no motor de partida, permitir floats ou `HashMap` em `core`/`pack`/`engine`, ou implementar nesta story o sorteio de erros de arbitragem minuto a minuto e revisão de lances no monitor (escopo das Stories 2.4 e 2.5).

## I/O & Edge-Case Matrix

| Scenario | Input / State | Expected Output / Behavior | Error Handling |
|----------|--------------|---------------------------|----------------|
| Leitura nominal das Leis 2026/27 | `data/sample/regras/leis.ron` com 5 trocas em 3 paradas (+1/+1 prorrogação, intervalo isento), 8/11 em amistosos de seleção, 3 amarelos, W.O. `< 7`, 5s/8s/10s, 1 min fora e `VarConfig` | `LawsDef` validado e embutido no `World` sem perda | N/A |
| Resolução de VAR efetivo e opção do save | Competição com `var_disponivel: true, var_padrao_ativo: true` vs competição estadual/divisão inferior com `var_disponivel: false` | Onde disponível, respeita `opcao_do_save.unwrap_or(pack)`; onde indisponível, retorna `Desligado` e bloqueia ativação via `DefinirOpcao` | `CoreError::VarUnavailableForCompetition` |
| Escalação determinística de árbitro | Mundo criado com árbitros fictícios, `(seed, CompetitionId, Date, MatchId)` | Retorna sempre o mesmo `RefereeId` elegível em 1 ou N threads e entre plataformas | `CoreError::NoEligibleReferee` se quadro vazio |
| Rejeição em `pack validate` | `.ron`/`.json` com `minimo_em_campo_wo < 7`, `max_paradas > max_trocas`, atributo de árbitro `0` ou `> 99`, ou `var_padrao_ativo: true` com `var_disponivel: false` | Validação falha sem pânico listando arquivo, campo e faixa esperada | `PackError::InvalidLaws` / `PackError::InvalidReferee` |

</frozen-after-approval>

## Code Map

- `crates/rules/src/laws.rs` -- define `LawsDef`, `SubstitutionRules`, `TimeCountRules`, `ReviewablePlay` (gol, pênalti, vermelho direto, 2º amarelo errado, identidade errada, escanteio opcional) e `VarConfig`
- `crates/rules/src/competition.rs` -- adiciona flags por competição (`var_disponivel`, `var_padrao_ativo`, `impedimento_semiautomatico`, `var_revisa_escanteio`)
- `crates/core/src/entities/referee.rs` -- define `Referee` (`precisao`, `rigor_cartoes`, `condicionamento` em `1..=99`), escalação determinística por competição e consulta `var_efetivo`
- `crates/core/src/{types.rs, command.rs, apply.rs, world.rs}` -- armazena `Arena<RefereeId, Referee>`, `LawsDef` e valida `UserCommand::DefinirOpcao` para overrides de VAR por `CompetitionId`
- `crates/pack/src/{schema.rs, validate.rs, loader.rs}` -- desserializa e valida `regras/leis.ron`, `arbitros.json` e flags de VAR nas competições
- `data/sample/{regras/leis.ron, arbitros.json, competicoes/}` -- declara as Leis 2026/27 e o quadro fictício de árbitros

## Tasks & Acceptance

**Execution:**
- [x] `crates/rules/src/laws.rs` -- criar `LawsDef` e `VarConfig` cobrindo substituições (oficiais, prorrogação e amistosos 8/11), cartões, W.O., contagens 5s/8s/10s, 1 min fora e lances revisáveis 2026/27, expondo também flags em `competition.rs` e `lib.rs` -- separa o contrato declarativo de regras da simulação
- [x] `crates/core/src/entities/referee.rs` -- implementar `Referee`, `escalar_arbitro` via `SeedTree::stream` e `var_efetivo(&World, CompetitionId)` combinando `SaveOptions` e `CompetitionDef` -- entrega arbitragem e protocolo prontos para as Stories 2.3 a 2.5
- [x] `crates/core/src/apply.rs` -- integrar `Arena<RefereeId, Referee>` e `LawsDef` em `world.rs` e restringir `UserCommand::DefinirOpcao` para recusar ativação de VAR onde `var_disponivel == false` -- preserva a invariante de escrita única e validade de opções
- [x] `crates/pack/src/{schema.rs, validate.rs, loader.rs}` -- validar faixas estritas de `LawsDef`, coerência de VAR por competição e atributos `1..=99` de `arbitros.json`, populando o `World` em ordem lexicográfica de `id` -- protege contra packs inconsistentes
- [x] `data/sample/regras/leis.ron` -- gravar as Leis IFAB 2026/27 padrão, criar `data/sample/arbitros.json` com árbitros fictícios variados e atualizar competições de exemplo -- habilita execução imediata pela CLI
- [x] `tests/determinism.rs` -- testar `pack validate` com entradas fora de faixa, determinismo de `escalar_arbitro` e precedência/bloqueio de `var_efetivo` -- assegura cobertura integral dos critérios

**Acceptance Criteria:**
- Given o `RuleSet` em `.ron` no pack, when o pack é lido e validado, then ele declara substituições (`5` em `3` paradas, `+1/+1` na prorrogação, intervalo não conta), limite em amistosos de seleção (`8`, ou `11` com acordo), acúmulo de amarelos para suspensão (`3`), W.O. com menos de `7` em campo, contagens de `5 s`/`8 s` (e `10 s` na saída), `1` minuto fora após atendimento, lances revisáveis pelo VAR (incluindo novidades 2026/27 e escanteio como opção da competição) e disponibilidade de VAR por competição, e `pack validate` rejeita qualquer valor fora de faixa.
- Given árbitros fictícios declarados no pack, when o mundo é criado via `new_game`, then cada árbitro possui `precisao`, `rigor_cartoes` e `condicionamento` (`1..=99`) e é escalado por competição com sorteio determinístico derivado da seed.
- Given uma competição no save ativo, when o VAR efetivo da competição é consultado ou alterado nas opções ajustáveis, then seu estado resolve `opcao_do_save.unwrap_or(pack)` e a opção só pode ser ligada onde o `RuleSet` declara o VAR disponível.

## Implementation Notes

> **Superado:** as Leis globais (`regras/leis.ron`, `World.leis`) descritas aqui foram movidas para o `RuleSet`; ver `spec-2-2-leis-por-ruleset.md`.

- `Leis` (dentro de `RuleSet`) foi substituida por `LawsDef` em `regras/leis.ron` -> `World.leis`, globais como `regras/jogadores.ron`; `var_disponivel` passou para `CompetitionDef`.
- `arbitros/<id>.json` virou a lista `arbitros.json` (opcional; quadro vazio falha so na escalacao).
- Formatos: `SCHEMA_VERSION` 3, `FORMAT_VERSION` 5, novo save dourado.
- Todo o quadro e elegivel em toda competicao (a spec nao define criterio); a competicao entra no caminho da seed.
- `check_options` tambem recusa saves com `var_por_competicao` invalido.
- Faixas nao fixadas pela spec foram escolhidas em `check_laws` (`crates/pack/src/validate.rs`).

## Spec Change Log

## Review Triage Log

### 2026-11-30 — Review pass
- verdicts: 35 findings — high 0, medium 2, low 25, false 8, maybe-false 0
- findings:
  - `[low]` `[reject]` save não revalida leis e árbitros — só com save forjado; exige novas guardas.
  - `[false]` `[reject]` protocolo aceita qualquer subconjunto de lances — o intent quer o regulamento como dado do pack.
  - `[false]` `[reject]` Leis globais em vez de por `RuleSet` — a matriz pede `regras/leis.ron` embutido como `LawsDef` no `World`; a diferença para a AD-7 está nos riscos residuais.
  - `[low]` `[patch]` comentário do `calendario.ron` desatualizado — comentário atualizado e golden v5 regenerado.
  - `[low]` `[patch]` árbitro em partidas simultâneas e vigência ignorada — limite documentado com `ponytail:`; resolver exige estado de escala.
  - `[low]` `[patch]` propósitos do stream `Partida` privados — reserva documentada em `SystemTag::Partida`.
  - `[low]` `[reject]` valores fora de `u8` viram erro de parse — o erro cita o arquivo; improvável.
  - `[low]` `[reject]` `InvalidReferee` sem o valor lido — o erro já traz arquivo, campo e faixa pedidos; incluir o valor muda o tipo.
  - `[false]` `[reject]` erro de competição como `InvalidLaws` — a matriz prescreve `InvalidLaws` para a coerência de VAR.
  - `[low]` `[reject]` flags de VAR com default silencioso — o default é o lado seguro (sem VAR).
  - `[low]` `[patch]` flags dependentes do VAR sem regra — documentado que só valem com VAR ligado.
  - `[low]` `[patch]` faixas das Leis não documentadas — faixas nos doc comments.
  - `[medium]` `[patch]` faixas sem teste — duas linhas na tabela e o caso de lista vazia.
  - `[low]` `[patch]` atributos do árbitro no `World` sem asserção — asserção de um árbitro do exemplo.
  - `[low]` `[patch]` save adulterado não testado via `load` — caso no teste de determinismo.
  - `[low]` `[patch]` teste de Escanteio com edição vazia — confere `caminho`/`campo` e o caso condicional.
  - `[low]` `[reject]` save carregado com leis fora de faixa — só com save forjado.
  - `[low]` `[patch]` mesmo árbitro em dois jogos — limite documentado.
  - `[low]` `[reject]` lance repetido é deduplicado — improvável; exigiria desserializador próprio.
  - `[false]` `[reject]` `RuleSet` perdeu as Leis — desenho prescrito pela matriz e pelo Code Map.
  - `[low]` `[patch]` faixas omitidas nos testes — linhas adicionadas; os testes de faixa ficam em `pack.rs`.
  - `[medium]` `[patch]` ramos de `check_laws` sem teste — casos adicionados.
  - `[low]` `[patch]` formato do id de árbitro sem teste — caso `Arb 01`.
  - `[low]` `[patch]` exigência de Escanteio não testada como condicional — caso adicionado.
  - `[false]` `[reject]` Leis fora do `RuleSet` — segue a matriz; registrado nos riscos residuais.
  - `[low]` `[defer]` segundo amarelo e vermelho sem dado — registrado em `deferred`.
  - `[low]` `[patch]` `impedimento_semiautomatico` sem leitor — documentado quando vale.
  - `[false]` `[reject]` escalação sem consumidor — o motor de partida vem na Story 2.3.
  - `[low]` `[reject]` escala de árbitro não exercitada no wasm — vetor congelado no nativo e RNG já determinístico; exigiria ampliar a sessão de referência.
  - `[low]` `[patch]` bloqueio de VAR não testado via `load` — caso adicionado.
  - `[low]` `[reject]` erros de parse, primeiro erro só e CLI — o CLI usa o mesmo `build_pack`; improvável.
  - `[low]` `[reject]` faixas só conferidas no pack — só com save forjado.
  - `[low]` `[patch]` lances revisáveis só contados — conjunto exato conferido.
  - `[false]` `[reject]` constantes de limite no validador — são limites de validação, não do motor.
  - `[false]` `[reject]` mudanças fora do intent — informativo: formatos e arquivos exigidos pelos novos dados.

## Design Notes

Separar disponibilidade estrutural (`var_disponivel` no regulamento da competição) da preferência ativa (`var_padrao_ativo` no pack, sobrescrita por `BTreeMap<CompetitionId, bool>` em `SaveOptions`) permite desligar o VAR por escolha do jogador na Série A sem permitir ligá-lo numa divisão regional sem infraestrutura:

```rust
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct LawsDef {
    pub trocas_oficiais: u8,          // 5
    pub paradas_oficiais: u8,         // 3 (intervalo nao consome)
    pub prorrogacao_trocas_extra: u8, // 1 (+1 parada)
    pub trocas_amistoso_selecao: (u8, u8), // (8, 11 com acordo)
    pub amarelos_suspensao: u8,       // 3
    pub min_jogadores_em_campo: u8,   // 7 (< 7 declara W.O.)
    pub contagem_reposicao_s: u8,     // 5; goleiro_maos_s: 8; saida_troca_s: 10
    pub minutos_fora_atendimento: u8, // 1
    pub var: VarConfig,
}
```

## Verification

**Commands:**
- `cargo run -p uaifoot-cli -- pack validate data/sample` -- expected: código 0 validando `regras/leis.ron`, competições e `arbitros.json`
- `cargo test -p uaifoot-rules -p uaifoot-core -p uaifoot-pack` -- expected: todos os testes de faixas inválidas, sorteio de árbitro e `var_efetivo` passam
- `cargo clippy --workspace --all-targets -- -D warnings` -- expected: compilação limpa respeitando lints de determinismo

## Auto Run Result

Status: done

**Resumo:** as Leis IFAB 2026/27 e o protocolo do VAR viraram dados do pack carregados no `World`; árbitros ganharam três atributos e escalação determinística; o VAR efetivo por competição respeita a opção do save só onde há VAR.

**Arquivos alterados:**
- `crates/rules/src/{laws.rs, competition.rs, lib.rs}` — `LawsDef`, `VarConfig` e flags de VAR.
- `crates/core/src/` — `Referee`, `escalar_arbitro`, `var_efetivo`, `World.leis`, erros e bloqueio da opção.
- `crates/pack/src/*`, `tests/pack.rs` — schema 3, `regras/leis.ron`, `arbitros.json` e validação.
- `crates/save/src/format.rs`, `tests/golden/save-v5.*` — formato de save 5.
- `data/sample/` — Leis, quadro de árbitros e duas competições.
- `crates/engine/`, `tests/determinism.rs`, `tests/golden_save.rs` — testes.

**Revisão:** 35 achados. Corrigidos (por entrada, no maior veredito): 1 medium (ramos de `check_laws` sem teste) e 9 low (comentário do calendário; limite da escalação; reserva dos propósitos; docs de faixas e flags; testes do id de árbitro, do Escanteio, dos atributos, do `load` adulterado e dos lances). Adiado: 1 (segundo amarelo e vermelho como dados). Rejeitados e motivos no Review Triage Log.

**Revisão de acompanhamento recomendada:** não.

**Verificação (Linux):** `fmt`, `clippy` (workspace, `uaifoot-core` e wasm), `cargo test --workspace` (133 passaram), `cargo deny check`, `pack validate data/sample` e testes wasm no Firefox headless passaram. Nativo (1 e 8 threads) e Firefox deram o hash `e0dfcf42b5261b3289f14a6ad63d95cd87c07e263b9760b1b630c06d968c0556`.

**Mudanças de formato:** schema do pack 3 e save 5; `arbitros/<id>.json` virou `arbitros.json`.

**Riscos residuais:**
- A AD-7 e o critério da story dizem que as Leis ficam em `RuleSet`; a implementação segue a matriz do spec e mantém uma `LawsDef` por mundo. Competições não podem ter Leis diferentes. Convém alinhar a arquitetura ou o desenho.
- O mesmo árbitro pode ser sorteado para jogos simultâneos.
- As faixas aceitas que o spec não fixava foram escolhidas na implementação.
- Chrome, Windows e o workflow no GitHub não rodaram.

