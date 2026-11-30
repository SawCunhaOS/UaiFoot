---
title: "Story 2.5: Árbitro que erra e protocolo do VAR"
type: 'feature'
created: '2026-11-29'
status: 'done'
followup_review_recommended: true
deferred:
  - summary: >-
      O VAR não é alcançável pelo calendário nem pela CLI porque a Fixture não tem competição.
    evidence: |-
      cycle.rs e engine/src/session.rs passam competicao: None; só testes informam competição. O motor de competições (Epic 3) precisa levar a competição na Fixture.
    location: >-
      crates/core/src/cycle.rs
    severity: medium
baseline_revision: '703af847e6a02d2540b117227f08ea7ee0598aea'
route: 'dispatch'
review_loop_iteration: 0
context:
  - '{project-root}/_bmad-output/implementation-artifacts/epic-2-context.md'
---

<frozen-after-approval reason="human-owned intent — do not modify unless human renegotiates">

## Intent

**Problem:** Até a Story 2.4, os lances da partida são julgados diretamente como verdade absoluta, sem representar erros humanos da arbitragem nem as regras de intervenção do protocolo do VAR da IFAB 2026/27.

**Approach:** Separar no motor de partida a verdade objetiva do lance (`Truth`) da decisão inicial de campo (`FieldCall`) sorteada conforme precisão, rigor e condicionamento do árbitro, aplicando em `crates/core/src/match_sim/var.rs` o protocolo declarativo `VarConfig` para checagens silenciosas, correções factuais diretas e revisões subjetivas no monitor.

## Boundaries & Constraints

**Always:** Derivar todo sorteio de julgamento e revisão via `SeedTree::stream(seed, SystemTag::Partida, ...)` sem `gen_range`; operar exclusivamente com inteiros em pontos-base (`0..10_000`), zero float e zero `HashMap` em `uaifoot-core`; resolver o VAR efetivo como `opcao_do_save.unwrap_or(pack)` apenas onde o `RuleSet` declara disponibilidade, atrelando o impedimento semiautomático à mesma chave; emitir `GameEvent` estruturado somente com enum no passado, IDs e inteiros, somando o tempo gasto nos acréscimos.

**Never:** Gerar strings narrativas dentro de `uaifoot-core`; introduzir compensação artificial ("roteiro") após erro da arbitragem; ativar VAR ou revisão de escanteio em competição onde o `RuleSet` proíbe; usar `unwrap`, `expect`, `panic` ou relógio do sistema.

## I/O & Edge-Case Matrix

| Scenario | Input / State | Expected Output / Behavior | Error Handling |
|----------|--------------|---------------------------|----------------|
| Erro factual com VAR ativo | Lance revisável factual (impedimento ou bola fora na origem do gol) onde `FieldCall` diverge de `Truth` e VAR/impedimento semiautomático estão ativos | Checagem silenciosa identifica o erro, corrige a decisão direto sem ida ao monitor, emite `GameEvent` de VAR com tempo de análise e soma os segundos aos acréscimos do período | N/A |
| Erro subjetivo com VAR ativo | Lance revisável subjetivo (pênalti, falta no início do gol, vermelho direto, segundo amarelo claramente errado ou identidade errada) com divergência clara | Checagem silenciosa escala para revisão no monitor, emite `GameEvent` com duração maior, aplica veredito final (incluindo troca/reversão de cartão) e acresce minutos aos acréscimos | N/A |
| Escanteio errado opcional | Marcação invertida de escanteio/tiro de meta com chave opcional de revisão de escanteio na competição | Se habilitada na competição com VAR ativo, corrige factualmente; se desabilitada, preserva `FieldCall` sem intervenção | N/A |
| Competição sem VAR ou chave inválida | Partida com VAR efetivo desligado (ou tentativa de forçar opção onde o `RuleSet` veda disponibilidade) | Com VAR e impedimento semiautomático desligados, divergências entre `Truth` e `FieldCall` permanecem definitivas; tentativa inválida de habilitar falha na validação | `CoreError::VarUnavailableForCompetition` |

</frozen-after-approval>

## Code Map

- `crates/rules/src/laws.rs` -- reutiliza `LawsDef` e `VarConfig` da Story 2.2 (chaves de disponibilidade, impedimento semiautomático, segundo amarelo, identidade errada, escanteio opcional e faixas de tempo de checagem)
- `crates/core/src/entities/referee.rs` -- consome precisão, rigor com cartões e condicionamento do `Referee` escalado para modular chance de erro conforme desgaste físico no minuto
- `crates/core/src/match_sim/var.rs` -- cria `Truth`, `FieldCall`, `VarReviewMode` (`SilentConfirm`, `FactualOverride`, `OnFieldMonitor`) e `adjudicate_play`, separando geração física do lance e apito final
- `crates/core/src/match_sim/minute.rs` -- submete gols, impedimentos, pênaltis e escanteios revisáveis ao pipeline `Truth -> FieldCall -> VAR` antes de mutar placar ou posse, acumulando segundos para acréscimos
- `crates/core/src/match_sim/laws.rs` -- integra vermelho direto, segundo amarelo claramente errado e erro de identidade na aplicação/reversão de cartões em campo e registros de `PostMatch`
- `crates/core/src/events.rs` -- estende `GameEventKind` com variantes estruturadas de decisão revisada e checagem de VAR (tipo do lance, modo de revisão, duração em segundos e decisão final)

## Tasks & Acceptance

**Execution:**
- [x] `crates/rules/src/laws.rs` -- verificar e completar campos inteiros em pontos-base e segundos de checagem em `VarConfig` (silenciosa, factual/semiautomática, monitor e escanteio opcional) -- garantir parametrização 100% em dados antes da lógica no core
- [x] `crates/core/src/events.rs` -- adicionar variantes em `GameEventKind` para revisão do VAR contendo lance revisado, modo (`FactualOverride` ou `OnFieldMonitor`), tempo de checagem em segundos e veredito -- expor dados puros para CLI e Views futuras
- [x] `crates/core/src/match_sim/var.rs` -- implementar separação `Truth` vs `FieldCall` ponderada por precisão/rigor/condicionamento do árbitro e máquina de protocolo `VarConfig` 2026/27 (incluindo chave acoplada de impedimento semiautomático) -- isolar o julgamento arbitral em função pura e determinística
- [x] `crates/core/src/match_sim/minute.rs` -- conectar lances de gol, impedimento, pênalti e escanteio ao módulo `var.rs` e converter segundos acumulados de checagem em minutos extras de acréscimo -- refletir revisões no relógio e no placar real
- [x] `crates/core/src/match_sim/laws.rs` -- conectar vermelho direto, segundo amarelo errado e identidade errada ao protocolo de revisão, revertendo ou redirecionando cartões antes de consolidar expulsão ou W.O. -- manter integridade disciplinar da partida
- [x] `crates/core/src/match_sim/var.rs` -- escrever testes unitários e de determinismo cobrindo todos os lances revisáveis com VAR ligado/desligado, opção de escanteio e soma nos acréscimos -- assegurar cobertura integral da matriz I/O e zero regressão

**Acceptance Criteria:**
- Given um lance revisável (gol, impedimento, pênalti, vermelho direto, identidade errada, segundo amarelo errado ou escanteio quando habilitado na competição), when o árbitro decide em campo, then a decisão inicial (`FieldCall`) pode divergir da verdade do lance (`Truth`) com probabilidade inteira derivada da precisão e do condicionamento dele.
- Given uma partida com VAR efetivo ativo, when ocorre qualquer lance revisável, then há checagem silenciosa em todos eles, corrigindo diretamente erros factuais claros (impedimento, bola fora, escanteio opcional ativo) e acionando revisão no monitor para erros subjetivos claros.
- Given uma revisão do VAR concluída, when o lance é retomado, then é emitido `GameEvent` estruturado de VAR com tempo de checagem e decisão final aplicada ao estado da partida, somando esse tempo ao cálculo de acréscimos do período.
- Given uma competição com VAR efetivo desligado (`opcao_do_save.unwrap_or(pack) == false`), when o árbitro erra qualquer lance, then a decisão de campo permanece inalterada e o impedimento semiautomático segue desligado pela mesma chave.

## Implementation Notes

- `MatchInput` ganhou `arbitro` e `competicao`; sem árbitro o apito é a verdade (nada é sorteado) e sem competição não há VAR.
- `MatchDay` e `uaifoot match` escalam árbitro (`escalar_arbitro` passou a aceitar `Option<CompetitionId>`), mas passam `competicao: None`: a `Fixture` ainda não tem competição, então o VAR só roda por `MatchInput`.
- Disponibilidade, semiautomático e escanteio continuam na `CompetitionDef`; `VarConfig` ganhou `erro_claro_bps` e cinco faixas de segundos. `SCHEMA_VERSION` 7, `FORMAT_VERSION` 9, dourado `save-v9`.
- Checagens silenciosas somam tempo sem evento; cada minuto começado de checagem no tempo vira um minuto de acréscimo (teto 54).
- Apito e revisão usam streams distintos (13 e 14).

## Spec Change Log

## Review Triage Log

### 2026-11-30 — Review pass
- verdicts: 32 findings — high 0, medium 7, low 19, false 6, maybe-false 0
- findings:
  - `[low]` `[reject]` Pênalti ignorado não sorteia lesão nem cartão — exige erro num lance já raro (1,5% das faltas); corrigir pede ramos novos.
  - `[low]` `[reject]` Gol anulado por bola fora ou falta no ataque sem VAR não tem evento próprio — chute sem desfecho já ocorre em chutes para fora; corrigir cria variante pública nova.
  - `[low]` `[reject]` Com árbitro, 6% das bolas na rede são irregulares e sem árbitro não — calendário e partida avulsa sempre escalam árbitro; a calibragem é da Story 2.10.
  - `[low]` `[reject]` Escanteio fantasma em bola que não saiu — indistinguível para o usuário; corrigir pede um desfecho "bola em jogo" novo.
  - `[medium]` `[patch]` Impedimento sem gol passava pelo VAR — agora só o apito de campo (`apitar`); teste rejeita revisão de `SemImpedimento`.
  - `[low]` `[reject]` Qualquer checagem soma um minuto inteiro e o teto 54 descarta tempo — arredondamento para cima do total é escolha legítima; o teto só é atingido com pack extremo.
  - `[low]` `[patch]` CLI escondia o que o VAR mudou — passa a imprimir `campo>decisao`.
  - `[medium]` `[defer]` VAR inalcançável pelo calendário e pela CLI — a `Fixture` não tem competição (preexistente).
  - `[false]` `[reject]` `.ok()` esconderia falhas de escalação — com `comp: None`, o único erro alcançável é `NoEligibleReferee` (quadro vazio).
  - `[false]` `[reject]` Sentinela `u32::MAX` vazaria no erro — os chamadores com `None` descartam o erro com `.ok()`; ninguém o exibe.
  - `[low]` `[reject]` Cobertura de determinismo não exercita o VAR em paralelo — o árbitro já passa pelo teste 1×N do `MatchDay`; o VAR é função pura e não é alcançável pelo calendário.
  - `[low]` `[reject]` `PlayTruth` é só alias de `PlayCall` — o alias segue o Design Notes; newtype adiciona superfície.
  - `[medium]` `[defer]` (intenção) VAR só existe via `MatchInput` — mesma causa do item adiado acima.
  - `[medium]` `[patch]` (intenção) Impedimento revisado fora da origem do gol — mesmo patch do impedimento sem gol.
  - `[low]` `[reject]` (intenção) A verdade altera frequências mesmo com árbitro perfeito — mesma causa dos 6% irregulares; calibragem na 2.10.
  - `[false]` `[reject]` (intenção) Primeiro amarelo e segundo amarelo não dado ficam fora da revisão — é o protocolo ("segundo amarelo claramente errado").
  - `[low]` `[reject]` (intenção) Sem tipo `FieldCall` — mesma razão do alias.
  - `[low]` `[reject]` (intenção) Acréscimo por minuto começado com teto — mesma razão do arredondamento.
  - `[low]` `[reject]` (intenção) "Monitor demora mais" não é invariante validada — os dados do sample respeitam (empate só em 60 s); validação cruzada adiciona regra.
  - `[false]` `[reject]` (intenção) `VarUnavailableForCompetition` já existia — nenhum resultado ruim; o teste passou a cobri-lo.
  - `[low]` `[reject]` (intenção) `regras` e `competicao` independentes no `MatchInput` — só testes informam competição hoje; guarda adiciona complexidade.
  - `[false]` `[reject]` (intenção) Mudanças de schema/formato além da intenção — exigidas pelos campos novos (AD-18).
  - `[false]` `[reject]` Pack sem `IdentidadeErrada` não revisa jogador trocado — respeita a configuração do pack.
  - `[low]` `[patch]` Sem árbitro e com VAR, pênalti/impedimento/escanteio somavam tempo — `revisar` retorna cedo sem sortear nada.
  - `[medium]` `[patch]` Escalação de árbitro no calendário e na partida avulsa sem teste — `calendar_and_single_matches_are_officiated`.
  - `[medium]` `[patch]` Erros sem VAR só verificados no agregado — `without_var_each_wrong_call_takes_effect`.
  - `[low]` `[patch]` Viés de rigor não observado nos chamadores — `a_strict_referee_books_more_and_invents_more_penalties`.
  - `[low]` `[patch]` Minuto do 2º tempo e mapeamento do árbitro sem teste — `the_referee_and_the_second_half_minute_reach_the_whistle`.
  - `[medium]` `[patch]` Chaves de semiautomático/escanteio só testadas iguais — competições com chaves diferentes no teste da opção do save.
  - `[low]` `[patch]` Falta caso negativo de `cartao_revisavel` — `only_protocol_cards_are_reviewable`.
  - `[low]` `[patch]` Teto de acréscimos e duração do tempo com VAR sem teste — `var_stoppage_is_capped_and_played_in_full`.
  - `[low]` `[patch]` Três faixas de duração sem caso de rejeição — linhas novas em `laws_out_of_range_are_rejected`.

## Auto Run Result

Status: done

**Resumo:** o motor separa a verdade do lance da marcação de campo (erro do árbitro por precisão, rigor e condicionamento) e aplica o protocolo do VAR (`match_sim/var.rs`), com eventos `DecisaoRevisada` e tempo de checagem nos acréscimos.

**Arquivos alterados:**
- `crates/core/src/match_sim/{var.rs,var/tests.rs}` — julgamento, protocolo e testes (novos).
- `crates/core/src/match_sim/{minute.rs,laws.rs,state.rs,mod.rs}` — lances e cartões passam pelo apito/VAR; acréscimos.
- `crates/core/src/{events.rs,lib.rs,cycle.rs,rng.rs,entities/referee.rs}` — evento novo, escalação de árbitro.
- `crates/rules/src/{laws.rs,lib.rs}`, `crates/pack/src/{manifest.rs,validate.rs}`, `data/sample/` — `VarConfig` ampliado, schema 7.
- `crates/save/src/format.rs`, `tests/golden/save-v9.*` — formato 9.
- `crates/engine/src/{lib.rs,session.rs}`, `crates/cli/src/cmd_sim.rs` — árbitro na partida avulsa e saída da revisão.

**Review:** 11 patches (medium 4, low 7), 1 item adiado (2 achados), rejeitados com motivo no log acima.

**Revisão de acompanhamento recomendada:** sim (4 patches medium). Risco não verificado: o teste de calendário prova que há árbitro aplicado, mas não que é o escolhido por `escalar_arbitro`; os patches não passaram por nova revisão independente.

**Verificação (após os patches):** `cargo fmt --check` ok; `cargo clippy --workspace --all-targets -- -D warnings` sem avisos; `cargo test -p uaifoot-core match_sim::var` 10 passaram; `cargo test --workspace` 193 passaram; `pack validate data/sample` ok; `cargo deny check` ok.

**Riscos residuais:** VAR não roda em jogo real até a `Fixture` ter competição; todos os pesos de erro e durações são valores iniciais sem calibragem (Story 2.10); saves e packs antigos são recusados.

## Design Notes

Separar `Truth` de `FieldCall` impede que o VAR altere sorteios de outros sistemas: o sub-stream `(seed, SystemTag::Partida, Proposito::Arbitragem, data, match_id, minuto)` decide percepção e revisão com determinismo `1×N`.

```rust
pub enum VarReviewMode { SilentConfirm, FactualOverride, OnFieldMonitor }

pub struct AdjudicationResult {
    pub truth: PlayTruth,
    pub field_call: PlayCall,
    pub final_call: PlayCall,
    pub review: Option<(VarReviewMode, u16)>, // segundos adicionados
}
```

## Verification

**Commands:**
- `cargo test -p uaifoot-core match_sim::var` -- expected: todos os testes de divergência `Truth` vs `FieldCall`, correção factual/monitor, chave VAR desligada e acréscimos passam
- `cargo clippy --workspace --all-targets -- -D warnings` -- expected: zero avisos ou violações de lints (`float_arithmetic`, `unwrap_used`, `disallowed_types`)
- `cargo run -p uaifoot-cli -- pack validate data/sample` -- expected: `data/sample` validado com sucesso com parâmetros de `VarConfig` dentro das faixas
