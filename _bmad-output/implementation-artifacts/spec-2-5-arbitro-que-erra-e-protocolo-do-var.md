---
title: "Story 2.5: Árbitro que erra e protocolo do VAR"
type: 'feature'
created: '2026-11-29'
status: 'ready-for-dev'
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
- [ ] `crates/rules/src/laws.rs` -- verificar e completar campos inteiros em pontos-base e segundos de checagem em `VarConfig` (silenciosa, factual/semiautomática, monitor e escanteio opcional) -- garantir parametrização 100% em dados antes da lógica no core
- [ ] `crates/core/src/events.rs` -- adicionar variantes em `GameEventKind` para revisão do VAR contendo lance revisado, modo (`FactualOverride` ou `OnFieldMonitor`), tempo de checagem em segundos e veredito -- expor dados puros para CLI e Views futuras
- [ ] `crates/core/src/match_sim/var.rs` -- implementar separação `Truth` vs `FieldCall` ponderada por precisão/rigor/condicionamento do árbitro e máquina de protocolo `VarConfig` 2026/27 (incluindo chave acoplada de impedimento semiautomático) -- isolar o julgamento arbitral em função pura e determinística
- [ ] `crates/core/src/match_sim/minute.rs` -- conectar lances de gol, impedimento, pênalti e escanteio ao módulo `var.rs` e converter segundos acumulados de checagem em minutos extras de acréscimo -- refletir revisões no relógio e no placar real
- [ ] `crates/core/src/match_sim/laws.rs` -- conectar vermelho direto, segundo amarelo errado e identidade errada ao protocolo de revisão, revertendo ou redirecionando cartões antes de consolidar expulsão ou W.O. -- manter integridade disciplinar da partida
- [ ] `crates/core/src/match_sim/var.rs` -- escrever testes unitários e de determinismo cobrindo todos os lances revisáveis com VAR ligado/desligado, opção de escanteio e soma nos acréscimos -- assegurar cobertura integral da matriz I/O e zero regressão

**Acceptance Criteria:**
- Given um lance revisável (gol, impedimento, pênalti, vermelho direto, identidade errada, segundo amarelo errado ou escanteio quando habilitado na competição), when o árbitro decide em campo, then a decisão inicial (`FieldCall`) pode divergir da verdade do lance (`Truth`) com probabilidade inteira derivada da precisão e do condicionamento dele.
- Given uma partida com VAR efetivo ativo, when ocorre qualquer lance revisável, then há checagem silenciosa em todos eles, corrigindo diretamente erros factuais claros (impedimento, bola fora, escanteio opcional ativo) e acionando revisão no monitor para erros subjetivos claros.
- Given uma revisão do VAR concluída, when o lance é retomado, then é emitido `GameEvent` estruturado de VAR com tempo de checagem e decisão final aplicada ao estado da partida, somando esse tempo ao cálculo de acréscimos do período.
- Given uma competição com VAR efetivo desligado (`opcao_do_save.unwrap_or(pack) == false`), when o árbitro erra qualquer lance, then a decisão de campo permanece inalterada e o impedimento semiautomático segue desligado pela mesma chave.

## Implementation Notes

## Spec Change Log

## Review Triage Log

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
