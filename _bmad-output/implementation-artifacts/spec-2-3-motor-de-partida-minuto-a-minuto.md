---
title: "Story 2.3: Motor de partida minuto a minuto"
type: 'feature'
created: '2026-11-29'
status: 'done'
baseline_revision: '9f73520a8b21e2c343c701fcd3ecb8c059236913'
route: 'dispatch'
review_loop_iteration: 0
followup_review_recommended: true
context:
  - '{project-root}/_bmad-output/implementation-artifacts/epic-2-context.md'
---

<frozen-after-approval reason="human-owned intent — do not modify unless human renegotiates">

## Intent

**Problem:** Mesmo com jogadores (Story 2.1) e regras/árbitros (Story 2.2) carregados, o projeto ainda não simula uma partida minuto a minuto nem executa a rodada paralela `MatchDay` ou o subcomando CLI de teste, faltando provar que a força define probabilidades e nunca o placar (FR-11).

**Approach:** Implementar em `uaifoot-core::match_sim` a máquina de estados determinística de 90 minutos + acréscimos ponderada por pontos-base e streams `SeedTree` por minuto, acoplar a simulação paralela ordenada de `Fixture`s na etapa `MatchDay`, e expor `uaifoot match` na CLI.

## Boundaries & Constraints

**Always:** Derivar cada sorteio de minuto a partir de `SeedTree::stream(seed, SystemTag::Partida, proposito, data, match_id, minuto)` usando amostragem inteira sem `gen_range` e aritmética em pontos-base (`0..=10_000`). Emitir `GameEvent`s contendo somente variante no passado, IDs tipados e números inteiros. Executar as partidas do dia em `MatchDay` via `par_map_sorted` produzindo hash idêntico em 1 ou N threads e no `wasm32`.

**Never:** Inserir código de roteiro, handicap oculto, limitador de goleada ou reequilíbrio artificial de tabela; concatenar texto humano narrativo dentro do `core`; usar floats/`HashMap`; ou antecipar cartões/substituições/W.O. (Story 2.4), VAR (Story 2.5) e prorrogação/pênaltis (Story 2.6).


**Decision (Nível de caos):** `nivel_caos` usa escala inteira `0..=100` (padrão `50`) em pontos-base modulando a amplitude do fator do dia (`±5%` em `0`, `±10%` em `50`, `±18%` em `100`) e o bônus de jogo da vida/zebra.

## I/O & Edge-Case Matrix

| Scenario | Input / State | Expected Output / Behavior | Error Handling |
|----------|--------------|---------------------------|----------------|
| Partida avulsa pela CLI | `uaifoot match --home A --away B --seed 42` com dois clubes de XI titular válido | Percorre 1º e 2º tempos (`90` min + `1..=6` de acréscimo cada), imprime placar e lista de `GameEvent`s estruturados | N/A |
| Modificadores de pré-jogo e zebra limpa | Confronto pequeno × grande (copa, clássico ou amistoso) | Aplica em pontos-base fatores do dia por atleta (`±10%` base, modulados por `nivel_caos`), dia do goleiro, trave, desvio e bônus de "jogo da vida", sem travar o vencedor | N/A |
| Dia com múltiplas partidas em `MatchDay` | Data do calendário com `N` `Fixture`s (incluindo amistosos de `calendario-2027.ron`) | `par_map_sorted` simula todas concorrentemente e aplica resultados ordenados por `MatchId`, gerando o mesmo `content_hash` com 1 ou 8 threads | N/A |
| Clube inexistente ou XI incompleto | `--home` aponta slug ausente ou clube com menos de 11 titulares válidos | Falha limpa antes do minuto 1 sem pânico | `EngineError::ClubNotFound` / `CoreError::InvalidLineup` |

</frozen-after-approval>


## Code Map

- `crates/core/src/match_sim/{mod.rs, state.rs, minute.rs}` -- define `MatchInput`, `MatchState`, `MatchPhase`, `MatchResult`, modificadores de pré-jogo e resolução minuto a minuto (posse pelo meio-campo, chance `ataque × defesa`, conclusão `finalizacao × goleiro`)
- `crates/core/src/events.rs` -- estende `GameEventKind` com `Gol`, `Assistencia`, `Chute`, `Desarme`, `Escanteio`, `Falta`, `DefesaDificil`, `GolContra`, `Penalti` e `Impedimento` (apenas IDs e inteiros)
- `crates/core/src/competitions/calendar.rs` -- modela `Fixture` e partidas avulsas (amistosos) indexadas por `Date` e `MatchId`
- `crates/core/src/{cycle.rs, command.rs, apply.rs}` -- implementa o sistema da barreira `MatchDay` usando `par_map_sorted` e persistindo `MatchResult` via `Command`
- `crates/pack/src/{schema.rs, validate.rs, loader.rs}` -- lê `data/sample/calendario-2027.ron` com amistosos fictícios para exercitar `MatchDay`
- `crates/engine/src/session.rs` e `crates/cli/src/{main.rs, cmd_sim.rs}` -- expõem simulação isolada e o subcomando `uaifoot match --home A --away B --seed N`

## Tasks & Acceptance

**Execution:**
- [x] `crates/core/src/events.rs` -- adicionar variantes de lance de partida em `GameEventKind` contendo estritamente tipo, `MatchId`, `ClubId`, `PlayerId` e minuto/acréscimo inteiros -- fornece telemetria pura sem strings para CLI e futuras Views
- [x] `crates/core/src/match_sim/state.rs` -- criar `MatchInput`, `MatchState`, `MatchPhase`, `MatchResult` e cálculo inicial de força efetiva (`atributos × encaixe × moral × condicao × fator_casa`) e fatores do dia/jogo da vida parametrizados -- isola o estado da máquina minuto a minuto
- [x] `crates/core/src/match_sim/minute.rs` -- implementar `step_minute` sorteando acréscimos (`1..=6`/tempo), disputa de posse, criação de chance, trave/desvio e finalização × goleiro via `SeedTree::stream`, exportando em `match_sim/mod.rs` -- materializa o motor probabilístico sem roteiro
- [x] `crates/core/src/competitions/calendar.rs` -- definir `Fixture`, carregar amistosos em `crates/pack` e `data/sample/calendario-2027.ron`, e conectar `MatchDay` em `cycle.rs`/`apply.rs` com `par_map_sorted` -- integra partidas ao ciclo diário paralelo
- [x] `crates/cli/src/cmd_sim.rs` -- adicionar subcomando `uaifoot match --home <slug> --away <slug> --seed <u64>` apoiado na fachada `crates/engine/src/session.rs` -- permite inspeção direta de partidas pelo terminal
- [x] `tests/determinism.rs` -- validar reprodutibilidade bit a bit de `uaifoot match` e igualdade de `content_hash` em `MatchDay` entre 1 thread, N threads e `wasm32` -- comprova paralelismo determinístico

**Acceptance Criteria:**
- Given dois clubes com XI escalado e um `MatchId`, when `uaifoot match --home A --away B --seed N` é executado, then a partida avança pelos 90 minutos mais acréscimos sorteados (`1..=6` por tempo), resolvendo posse pelo meio-campo, chance por `ataque × defesa` e conclusão por `finalizacao × goleiro` com streams independentes `(seed, SystemTag::Partida, MatchId, minuto)` e emitindo `GameEvent`s estruturados (gol, assistência, chute, desarme, escanteio, falta, defesa difícil, gol contra, pênalti, impedimento) apenas com tipo, IDs e números.
- Given a força efetiva calculada por `atributos × encaixe_tatico × moral × condicao × fator_casa`, when a partida inicia, then fatores do dia por jogador (`±10%` base), dia do goleiro, trave, desvio e bônus de "jogo da vida" (pequeno contra grande, maior em copa e clássico) entram como probabilidades em pontos-base, sem nenhum código de roteiro, limitador ou equilíbrio artificial.
- Given entidades `Fixture`/`Match` e amistosos declarados em `data/sample/calendario-2027.ron`, when o dia corrente possui partidas agendadas, then a etapa `MatchDay` simula todas em paralelo via `par_map_sorted` produzindo estado e hash idênticos com 1 ou N threads.

## Implementation Notes

- `step_minute(state, seed)` nao recebe `RuleSet`: nada nesta story depende das Leis (amistosos nao tem competicao). Usa `SeedTree::stream(.., Some(tique))` com `tique = tempo*100 + minuto do tempo`, um proposito por uso (3 a 7).
- "XI escalado": escalacao automatica 4-3-3 com os profissionais aptos (`escalar_automatico`) ate a Story 2.7.
- Partida do calendario sem XI apto fica sem resultado e emite `PartidaNaoRealizada`, para o dia nao travar o save (W.O. e da 2.4).
- `nivel_caos` (`SaveOptions::caos`): padrao 50, valores acima de 100 sao recusados.
- `SCHEMA_VERSION` 5 e `FORMAT_VERSION` 7, com novo save dourado.
- `uaifoot match` aceita `--pack` (padrao `data/sample`). Os slugs `atletico-serra`/`uniao-vale` da secao Verification nao existem no pack ficticio; verificado com `atletico-brumavento` x `porto-zimbro`.
- Pesos do motor nao calibrados (Story 2.10).
- Variantes de evento no passado (`GameEventKind`/`EventKind`, mesma ordem): `GolMarcado`, `AssistenciaFeita`, `ChuteDado`, `DesarmeFeito`, `EscanteioConquistado`, `FaltaCometida`, `DefesaDificilFeita`, `GolContraMarcado`, `PenaltiMarcado`, `ImpedimentoMarcado`.

## Spec Change Log

## Review Triage Log

### 2026-11-30 — Review pass
- verdicts: 40 findings — high 0, medium 9, low 25, false 6, maybe-false 0
- findings:
  - `[low]` `[reject]` `MatchDay` converte qualquer erro em `PartidaNaoRealizada` — os outros erros são inalcançáveis num mundo válido; propagá-los exige mudar `System::run`.
  - `[low]` `[reject]` partida avulsa reusa o próximo `MatchId` — o spec chaveia o stream por `match_id`; só correlaciona prévias de desenvolvimento.
  - `[low]` `[reject]` amistoso anterior à data do pack nunca é jogado — erro improvável de autor de pack; exige nova guarda.
  - `[low]` `[patch]` finalização e cruzamento sem perda de familiaridade — perda aplicada às duas notas.
  - `[low]` `[patch]` política da autoescalação não documentada — doc em `escalar_automatico`.
  - `[low]` `[reject]` eventos não reconstroem todo o desfecho do chute — o conjunto de eventos é o prescrito pelo spec.
  - `[low]` `[reject]` `MatchState` não guarda a seed — segue a assinatura esboçada no spec.
  - `[medium]` `[patch]` guardas novas sem teste — casos de caos 101 e de resultado em dobro.
  - `[medium]` `[patch]` semântica dos lances sem teste — teste em 300 seeds com todos os tipos e o lado certo.
  - `[low]` `[patch]` wasm cobre partidas por coincidência de datas — a sessão de referência agora exige partida com resultado; doc corrigida.
  - `[low]` `[patch]` pack padrão relativo ao diretório — uso do CLI informa.
  - `[low]` `[patch]` caminhos do `match` sem teste — teste ampliado.
  - `[low]` `[patch]` erro de amistoso aponta `calendario` — aponta `calendario-<ano>.ron`.
  - `[low]` `[reject]` comando de Verification do spec inválido — a correção seria editar o spec; anotado nos riscos residuais.
  - `[low]` `[reject]` erro genérico vira partida não realizada — mesma razão do primeiro item.
  - `[low]` `[reject]` data anterior ao pack aceita — mesma razão do item de data.
  - `[low]` `[patch]` pipe fechado derruba o CLI — `BrokenPipe` tratado como sucesso; conferido com `| head`.
  - `[false]` `[reject]` estouro de `u8` em acréscimos — os acréscimos saem de `1..=6`; só um chamador alterando o campo chegaria lá.
  - `[medium]` `[patch]` limite de caos sem teste — casos adicionados.
  - `[low]` `[patch]` guarda de resultado em dobro sem teste — teste adicionado.
  - `[medium]` `[patch]` fatores de pré-jogo não verificados — teste das 22 forças.
  - `[medium]` `[patch]` escolha da autoescalação sem teste — teste com banco, lesionado e empate.
  - `[medium]` `[patch]` tipos de evento podem sumir sem teste — teste em 300 seeds.
  - `[medium]` `[patch]` chave do stream não verificada — testes de partida e data.
  - `[medium]` `[patch]` golden sem partida jogada — golden v7 regenerado com resultado e `Classico`.
  - `[low]` `[patch]` CLI sem pack padrão, `.uaipack` e formato — teste ampliado.
  - `[low]` `[reject]` erro genérico engolido (outros achados) — mesma razão do primeiro item.
  - `[low]` `[reject]` amistoso antigo nunca jogado (outros achados) — mesma razão do item de data.
  - `[medium]` `[patch]` variantes de evento não estão no passado — renomeadas conforme o intent e a convenção `GolMarcado`.
  - `[false]` `[reject]` chave do stream usa um tique por tempo — é o que mantém os minutos independentes dos acréscimos.
  - `[low]` `[reject]` XI incompleto no `MatchDay` vira evento — W.O. é a Story 2.4.
  - `[false]` `[reject]` bônus de copa e clássico só no core — competições chegam no Épico 3.
  - `[false]` `[reject]` números do motor escolhidos na implementação — calibragem é a Story 2.10.
  - `[low]` `[patch]` modificadores pouco testados — teste das forças.
  - `[low]` `[reject]` prova do FR-11 num só cenário — a prova estatística é a Story 2.10.
  - `[low]` `[reject]` menos de 11 não testado via CLI — coberto no core e no engine.
  - `[false]` `[reject]` 1 vs N threads — exercitado diretamente.
  - `[low]` `[patch]` wasm indireto — asserção na sessão de referência.
  - `[low]` `[patch]` comando literal sem `--pack` não testado — caso adicionado.
  - `[false]` `[reject]` mudanças além do intent — dão suporte ao que o spec pede.

## Design Notes

Cada minuto deriva o próprio gerador `ChaCha8` a partir de `(seed, SystemTag::Partida, proposito, data, match_id, minuto_absoluto)`. Assim, acréscimos variáveis no 1º tempo ou eventos futuros (VAR/trocas nas próximas stories) não deslocam a sequência pseudoaleatória de outros minutos nem criam dependência de ordem entre threads:

```rust
pub fn step_minute(state: &mut MatchState, rules: &RuleSet, seed: u64) -> Vec<GameEvent> {
    let mut rng = SeedTree::stream_minute(
        seed, SystemTag::Partida, Purpose::LanceMinuto, state.date, state.match_id, state.clock_tick,
    );
    let posse_mandante = rng.roll_ratio_bps(state.meio_casa_bps, state.meio_fora_bps);
    resolve_attack_sequence(state, rules, posse_mandante, &mut rng)
}
```

## Verification

**Commands:**
- `cargo run -p uaifoot-cli -- match --home atletico-serra --away uniao-vale --seed 2027` -- expected: executa os dois tempos com acréscimos `1..=6` e imprime eventos estruturados reproduzíveis na mesma seed
- `cargo test -p uaifoot-core --features parallel` -- expected: testes de `step_minute` e `MatchDay` passam com hash idêntico entre 1 e múltiplas threads
- `cargo clippy --workspace --all-targets -- -D warnings` -- expected: zero avisos e ausência total de floats no core

## Auto Run Result

Status: done

**Resumo:** o motor joga partidas minuto a minuto (90 minutos mais `1..=6` de acréscimo por tempo), a etapa `MatchDay` simula em paralelo as partidas do dia e `uaifoot match` mostra placar e lances de um jogo avulso.

**Arquivos alterados:**
- `crates/core/src/match_sim/*` — estado, fatores de pré-jogo e resolução por minuto.
- `crates/core/src/competitions/*`, `{cycle,apply,command,events,world}.rs` — calendário, `MatchDay`, resultado e eventos de lance.
- `crates/pack/src/*` — `calendario-<ano>.ron`, schema 5.
- `crates/save/src/format.rs`, `tests/golden/save-v7.*` — save 7.
- `crates/engine/`, `crates/cli/` — `simulate_match` e `uaifoot match`.
- `data/sample/calendario-2027.ron` — 7 amistosos.
- `tests/`, testes dos crates — cobertura.

**Revisão:** 40 achados. Corrigidos, por entrada no maior veredito: 7 medium (eventos no passado; testes das guardas, da semântica dos lances, dos fatores de pré-jogo, da autoescalação, da chave dos streams e do golden com partida jogada) e 6 low (familiaridade em finalização e cruzamento; doc da autoescalação; partidas na sessão de referência; CLI; caminho do erro; pipe fechado). Rejeitados e motivos no Review Triage Log.

**Revisão de acompanhamento recomendada:** sim. Os patches não passaram por revisão independente, em especial a mudança nas notas de finalização e cruzamento e a renomeação dos eventos.

**Verificação (Linux):** `fmt`, `clippy` (workspace, `uaifoot-core` e wasm), `cargo test --workspace` (151 passaram), testes do core com e sem `parallel`, `cargo deny check`, `pack validate`, `uaifoot match` reproduzível e testes wasm no Firefox headless passaram. Nativo (1 e 8 threads) e Firefox deram o hash `5bca8978c29d5ffd7db76abfd4d2839c9048e80e366e41a15529c60d9bad8b26`.

**Mudanças de comportamento:** schema do pack 5, save 7, caos padrão 50 e valores acima de 100 recusados.

**Riscos residuais:**
- O primeiro comando de Verification cita `atletico-serra` e `uniao-vale`, que não existem no pack; usar, por exemplo, `atletico-brumavento` e `porto-zimbro`.
- Os pesos do motor não estão calibrados (Story 2.10).
- A escalação é automática (4-3-3 guloso) até a Story 2.7.
- Sem 11 aptos a partida fica sem resultado (W.O. é a Story 2.4).
- Um amistoso anterior à data do pack é aceito e nunca jogado.
- Só o placar é salvo; os lances saem com os eventos do dia.
- Chrome, Windows e o workflow no GitHub não rodaram.

