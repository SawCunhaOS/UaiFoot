---
title: "Story 12.3: Gramado, clima, altitude, manutenção, exigências e aluguel"
type: 'feature'
created: '2026-11-29'
status: 'ready-for-dev'
route: 'dispatch'
review_loop_iteration: 0
context:
  - '{project-root}/_bmad-output/implementation-artifacts/epic-12-context.md'
---

<frozen-after-approval reason="human-owned intent — do not modify unless human renegotiates">

## Intent

**Problem:** Sem desgaste de gramado, clima determinístico, altitude do estádio, custos recorrentes de manutenção e exigências regulatórias de competição, o estádio se comporta como ativo estático sem impacto real no ritmo do jogo, desgaste físico, lesões ou perda de mando.

**Approach:** Integrar qualidade de gramado (`0..=100`), clima determinístico por partida (`Weather` sorteado via `SeedTree` por mês/região), altitude do estádio (`altitude_m`), manutenção mensal proporcional ao porte, verificação de capacidade mínima/iluminação para estádio emprestado e aluguel em datas livres ao ciclo diário/mensal e ao `match_sim` de `uaifoot-core`.

## Boundaries & Constraints

**Always:**
- Degradar gramado em `PostMatch` (agravado por chuva/chuva forte) e por eventos extras (aluguel comum e shows da diretoria), aplicando efeitos de `pitch_quality`, `weather` e `altitude_m` no `MatchInput` (rendimento técnico/variância, faltas/escorregões em chuva, desgaste físico `queda_condicao` e vigor do visitante não aclimatado em altitude/calor), em `injuries.rs` (risco de lesão) e na demanda de público.
- Cobrar manutenção mensal em `MonthStart` via `finance.rs` proporcional ao porte, nível de estrutura e qualidade escolhida.
- Respeitar calendário (`calendar.rs`) antes de aprovar aluguel do estádio (manual ou show decidido pela diretoria via `SeedTree`) em data livre, sem conflito com jogo próprio; quando a diretoria alugar para show, creditar receita no caixa, aplicar desgaste acentuado no gramado e notificar o técnico em `inbox.rs`.
- Manter cálculo determinístico com inteiros em pontos-base (`0..=100` para qualidade de gramado, `altitude_m: u16`), `SeedTree` + `SystemTag` dedicada para clima/desgaste/shows, e calibragem preservada em `uaifoot calibrate`.

**Never:**
- Permitir aluguel em dia de partida agendada do clube ou liberar competição de Série A/mata-mata sem aplicar penalidade de estádio emprestado quando reprovado.
- Usar `float` ou `std::time` para calcular clima, altitude, desgaste, probabilidade de lesão ou receita de aluguel.
- Introduzir roteiro artificial de placar para simular efeitos de clima, gramado ou altitude.

## I/O & Edge-Case Matrix

| Scenario | Input / State | Expected Output / Behavior | Error Handling |
|----------|--------------|---------------------------|----------------|
| Sequência de jogos e chuva | 3 jogos seguidos + clima `Chuva`/`ChuvaForte` + corte de manutenção | Qualidade do gramado cai mais rápido; risco de lesão sobe; precisão técnica cai, faltas/variância sobem e público reduz | Clamp em `0..=100` |
| Estádio em altitude elevada | Estádio com `altitude_m >= limiar` (ex.: `2800 m`) recebendo visitante de baixa altitude | Visitante não aclimatado sofre penalidade física em pontos-base e maior `queda_condicao` em `PostMatch`; mandante aclimatado sofre impacto reduzido/nulo | Sem overflow em `u16`/bps |
| Calor intenso na partida | Clima `CalorIntenso` sorteado deterministicamente via `SeedTree` | Ambos os times sofrem aumento inteiro no desgaste de condição física (`queda_condicao`) conforme `RuleSet` | Determinístico em 1T/NT/WASM |
| Estádio fora da exigência | Série A ou mata-mata sem capacidade mínima ou iluminação | Partida transferida para estádio emprestado com retenção percentual de bilheteria | Aviso na `inbox.rs` |
| Aluguel em data livre | Clube aceita/agenda aluguel sem jogo na data | Receita extra entra no caixa e gramado sofre desgaste compatível | N/A |
| Show decidido pela diretoria | Data livre sorteada deterministicamente via `SeedTree` (peso por porte/caixa) | Diretoria aluga o estádio para show, credita receita de show no caixa, aplica desgaste acentuado no gramado e envia aviso em `inbox.rs` | Clamp de gramado em `0..=100` |
| Conflito de calendário | Tentativa de alugar em data com partida marcada | Operação recusada sem alterar caixa nem gramado | Erro tipado `StadiumBusyOnDate` |

</frozen-after-approval>

## Code Map

- `crates/rules/src/club_rules.rs` -- custos de manutenção por porte, tabela de desgaste por jogo/chuva/aluguel, `PitchAndWeatherRules` (probabilidades sazonais de clima, modificadores em pontos-base de chuva/calor/gramado/altitude e limiar de altitude), exigências mínimas por competição e taxa de estádio emprestado
- `crates/core/src/entities/stadium.rs` -- `pitch_quality (0..=100)`, `altitude_m: u16`, `climate_zone`, `maintenance_tier`, `rental_bookings`
- `crates/core/src/club_mgmt/stadium.rs` -- sorteio determinístico de `Weather` via `SeedTree`, desgaste pós-jogo, recuperação por manutenção, checagem de exigências e aluguel em datas livres
- `crates/core/src/match_sim/state.rs` -- campos `pitch_quality`, `weather` (`Weather`) e `altitude_m` em `MatchInput` afetando `minute.rs`, `laws.rs` e `queda_condicao`
- `crates/core/src/living_world/injuries.rs` -- fator de risco adicional por gramado ruim (`pitch_quality`) e chuva forte
- `crates/core/src/living_world/finance.rs` -- débito mensal de manutenção em `MonthStart` e crédito de aluguel
- `crates/core/src/competitions/calendar.rs` -- verificação de datas livres para aluguel e marcação de mando emprestado
- `crates/core/src/inbox.rs` -- notificação de não conformidade e mando emprestado
- `crates/pack/src/{schema.rs, validate.rs, loader.rs}` -- leitura e validação de `altitude_m` e `climate_zone` nos estádios do pack

## Tasks & Acceptance

**Execution:**
- [ ] `crates/rules/src/club_rules.rs` -- definir parâmetros de manutenção proporcional, desgaste por chuva/sequência, `PitchAndWeatherRules` (clima, gramado e altitude em bps inteiros) e requisitos de capacidade/iluminação -- parametrizar equilíbrio por divisão
- [ ] `crates/core/src/entities/stadium.rs` -- adicionar `altitude_m: u16`, `climate_zone`, `pitch_quality (0..=100)`, `maintenance_tier` e `rental_bookings`, com carga/validação em `crates/pack` -- modelar atributos físicos e climáticos do estádio
- [ ] `crates/core/src/club_mgmt/stadium.rs` -- implementar sorteio determinístico de `Weather` via `SeedTree`, degradação e recuperação de gramado, verificação de exigências, agendamento de aluguel e evento probabilístico determinístico de show pela diretoria em datas livres (receita + desgaste acentuado + aviso na `inbox.rs`) -- unificar regras do estádio
- [ ] `crates/core/src/match_sim/minute.rs` -- aplicar via `MatchInput` os efeitos em pontos-base de `pitch_quality` (técnica/variância), `weather` (chuva reduz passe/finalização e aumenta faltas; calor eleva desgaste) e `altitude_m` (penalidade física e desgaste extra no visitante não aclimatado) -- gerar impacto tático e físico realista na partida
- [ ] `crates/core/src/living_world/injuries.rs` -- incorporar `pitch_quality` e `weather` no cálculo diário/pós-jogo de lesões e desgaste (`queda_condicao`) -- conectar condições do campo à saúde e fadiga do elenco
- [ ] `crates/core/src/living_world/finance.rs` -- cobrar manutenção mensal em `MonthStart` e registrar retenção de renda em estádio emprestado -- manter balanço financeiro fiel
- [ ] `crates/core/src/club_mgmt/stadium.rs` -- testar sequência chuvosa, altitude elevada, calor intenso, queda de público, estádio emprestado e conflito de aluguel -- cobrir todas as bordas da matriz e determinismo

**Acceptance Criteria:**
- Given o estado do gramado (`0..=100`), a `altitude_m` do estádio, o clima determinístico (`Weather`) e a manutenção mensal proporcional ao tamanho do clube, when ocorrem jogos seguidos, chuva/chuva forte, calor intenso, altitude elevada ou falta de manutenção, then a qualidade do gramado cai (mais rápido sob chuva), elevando lesões em `injuries.rs`, reduzindo rendimento técnico/precisão e elevando faltas/variância em `match_sim`, aumentando `queda_condicao` (especialmente para visitantes não aclimatados em altitude e sob calor intenso) e diminuindo o público do estádio.
- Given um clube sem capacidade mínima ou iluminação exigidas por Série A ou mata-mata, when a partida é preparada, then o clube atua em estádio emprestado perdendo parte da renda; e, em datas livres sem conflito em `calendar.rs`, o estádio pode ser alugado (manualmente ou por decisão probabilística determinística da diretoria para shows via `SeedTree`) gerando receita extra, desgaste compatível (acentuado em shows) e aviso na `inbox.rs`.

## Implementation Notes

## Spec Change Log

- **2026-11-30 (renegociação do usuário):** Expandido o escopo da Story 12.3 para incluir clima determinístico (`Weather`: `Normal`, `Chuva`, `ChuvaForte`, `CalorIntenso`) e altitude do estádio (`altitude_m`) integrados à qualidade do gramado (`pitch_quality`) com efeitos diretos em `match_sim` (rendimento técnico, variância, faltas e desgaste físico `queda_condicao`).
- **2026-11-30 (renegociação do usuário):** Adicionado evento determinístico (`SeedTree`) em que a diretoria pode alugar o estádio para shows em datas livres, gerando receita extra no caixa, desgaste acentuado do gramado e notificação em `inbox.rs`.

## Review Triage Log

## Design Notes

A checagem de exigências ocorre antes da definição de mando no `MatchDay`: se `active_capacity < req.min_capacity` ou `!has_floodlights && req.requires_floodlights`, o `MatchInput` usa o estádio emprestado neutro (sem bônus pleno de casa) e aplica `borrowed_stadium_fee_bp` sobre a bilheteria bruta. O clima é sorteado deterministicamente a partir de `SeedTree` usando `(MatchId, Date, StadiumId)` e todos os efeitos de `pitch_quality`, `Weather` e `altitude_m` entram em `MatchInput` como inteiros (pontos-base), sem ponto flutuante em `uaifoot-core`.

```rust
pub enum Weather {
    Normal,
    Chuva,
    ChuvaForte,
    CalorIntenso,
}

pub struct CompetitionStadiumReq {
    pub min_capacity: u32,
    pub requires_floodlights: bool,
    pub borrowed_revenue_retention_bp: i32,
}
```

## Verification

**Commands:**
- `cargo test -p uaifoot-core club_mgmt::stadium match_sim living_world::injuries` -- expected: desgaste, chuva, altitude, calor, lesões, zebras, estádio emprestado e aluguel aprovados
- `cargo run --release -p uaifoot-cli -- calibrate --n 10000` -- expected: calibragem segue dentro das faixas com clima/gramado/altitude
- `cargo clippy --workspace --all-targets -- -D warnings` -- expected: zero warnings e conformidade com `clippy.toml`
