---
title: "Story 4.5: Confiança, alerta, ultimato e demissão"
type: 'feature'
created: '2026-11-29'
status: 'ready-for-dev'
route: 'dispatch'
review_loop_iteration: 0
context:
  - '{project-root}/_bmad-output/implementation-artifacts/epic-4-context.md'
---

<frozen-after-approval reason="human-owned intent — do not modify unless human renegotiates">

## Intent

**Problem:** O técnico precisa sentir a pressão contínua de diretoria e torcida conforme resultados, clássicos e expectativas, com escalada realista de alerta, ultimato e demissão quando o desempenho cai.

**Approach:** Implementar o sistema de confiança em `crates/core/src/career/confidence.rs` e limiares em `crates/rules/src/career_rules.rs`, reagindo na etapa `Career` por comandos delta saturados (0–100) e emitindo `InboxItem`s interruptores e `GameEvent`s semanais e pós-jogo.

## Boundaries & Constraints

**Always:** Alterar confiança apenas por comandos delta com saturação entre 0 e 100 em `apply.rs`. Manter as 6 primeiras rodadas do contrato protegidas contra demissão/ultimato, exceto quando houver goleadas em sequência. Usar perfis de diretoria (`Paciente`, `Exigente`, `Politica`) e margem extra por título/acesso recente. No marco 0.1, excluir impacto financeiro da confiança.

**Never:** Incluir efeitos financeiros de caixa/dívidas no cálculo do 0.1 (adiado para 0.2). Permitir confiança negativa ou acima de 100. Encerrar jogo após demissão; pagar multa ao técnico (registro contratual) e reabrir mercado com nova leva de propostas.

## I/O & Edge-Case Matrix

| Scenario | Input / State | Expected Output / Behavior | Error Handling |
|----------|--------------|---------------------------|----------------|
| Proteção inicial de 6 rodadas | Técnico recém-contratado, rodadas 1–6 sem goleadas seguidas | Confiança cai sem disparar ultimato/demissão precoce | N/A |
| Goleadas seguidas nas 6 iniciais | Duas ou mais derrotas por margem de goleada nas primeiras 6 rodadas | Quebra proteção inicial permitindo alerta/ultimato | N/A |
| Limiar < 50 e < 30 | Diretoria < 50; depois < 30 | < 50 cria alerta (`InboxItem` interruptor + meta curta); < 30 cria ultimato (2 jogos) | N/A |
| Demissão (< 15 ou ultimato falho) | Diretoria < 15 ou meta do ultimato não atingida | Demite técnico, registra multa devida, emite evento e gera nova leva | N/A |
| Torcida < 30 semanal | Fechamento de semana com `torcida < 30` | Emite evento de protesto, reduz fator de público e aplica delta negativo na diretoria | N/A |

</frozen-after-approval>

## Code Map

- `crates/rules/src/career_rules.rs` -- limiares (50/30/15), multiplicadores por perfil de diretoria, bônus de título/acesso recente e definição de goleada
- `crates/core/src/career/confidence.rs` -- cálculo de deltas pós-jogo, proteção de 6 rodadas, gatilhos de alerta/ultimato/demissão e protesto semanal
- `crates/core/src/command.rs` -- `Command::DeltaBoardConfidence`, `Command::DeltaFanConfidence`, `Command::TriggerBoardUltimatum`, `Command::SackCoach`
- `crates/core/src/apply.rs` -- aplicação saturada (0–100), encerramento de `Contract` na demissão e agendamento de nova leva
- `crates/core/src/events.rs` -- eventos de reunião de alerta, sondagens no ultimato, protesto semanal da torcida e demissão

## Tasks & Acceptance

**Execution:**
- [ ] `crates/rules/src/career_rules.rs` -- parametrizar `BoardProfile` (`Paciente`, `Exigente`, `Politica`), limiares 50/30/15, 6 rodadas protegidas e pesos de resultado/clássico/expectativa -- centralizar calibração
- [ ] `crates/core/src/career/confidence.rs` -- implementar avaliação pós-partida em `Career` (sem finanças no 0.1), exceção de goleadas seguidas e avaliação semanal da torcida (< 30) -- cobrir toda a dinâmica de pressão
- [ ] `crates/core/src/career/confidence.rs` -- implementar máquina de estados do alerta (< 50, meta curta ex.: 4 pts em 3 jogos), ultimato (< 30, 2 jogos decisivos) e demissão (< 15 ou falha no ultimato) -- evitar disparos duplicados
- [ ] `crates/core/src/apply.rs` -- saturar deltas 0–100, encerrar contrato pagando multa (sem caixa no 0.1) e acionar nova leva em `offers.rs` após demissão -- manter ciclo contínuo
- [ ] `crates/core/tests/` -- testar 6 rodadas protegidas, quebra por goleadas, alerta/ultimato/demissão e protesto semanal da torcida -- validar critérios e determinismo

**Acceptance Criteria:**
- Given confiança 0–100 de diretoria e torcida, when os resultados acontecem, then mudam por resultados × meta, × expectativa de força, sequência e clássicos (sem finanças no 0.1), na velocidade do perfil da diretoria e com margem extra por título/acesso recente, protegendo as 6 primeiras rodadas salvo goleadas seguidas.
- Given diretoria < 50, when o dia fecha, then sai alerta (`InboxItem` interruptor) com reunião, notícia e meta curta; < 30 gera ultimato ("os próximos 2 jogos decidem", feed noticia sondagens); < 15 ou ultimato não cumprido gera demissão com multa paga ao técnico e retorno ao mercado com nova leva de propostas.
- Given torcida < 30, when cada semana fecha, then há protesto (evento), o público cai e a diretoria perde pontos.

## Implementation Notes

## Spec Change Log

## Review Triage Log

## Design Notes

O estado de pressão do cargo é guardado no contrato ativo do clube (`BoardPressureState`: `Normal`, `Alert { target_points, games_left }`, `Ultimatum { games_left }`), evitando reemitir o mesmo `InboxItem` interruptor a cada jogo enquanto a meta curta está em curso. A queda de público pela torcida < 30 é gravada como modificador inteiro em pontos-base no clube e lida pela simulação de partida/estádio.

```rust
pub enum BoardProfile { Paciente, Exigente, Politica }
pub enum BoardPressureState {
    Normal,
    Alert { min_points: u8, games_remaining: u8 },
    Ultimatum { min_points: u8, games_remaining: u8 },
}
```

## Verification

**Commands:**
- `cargo test -p uaifoot-core career::confidence` -- expected: proteção de 6 rodadas, exceção por goleadas, alerta/ultimato/demissão e protestos semanais aprovados
- `cargo clippy --workspace --all-targets -- -D warnings` -- expected: zero warnings e conformidade com `float_arithmetic = deny`
