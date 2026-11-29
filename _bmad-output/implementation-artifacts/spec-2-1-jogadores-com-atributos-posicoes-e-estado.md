---
title: "Story 2.1: Jogadores com atributos, posições e estado"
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

**Problem:** O `World` e o pack fictício do Épico 1 ainda não modelam os atributos técnicos, físicos, mentais e de goleiro, as posições com familiaridade nem o estado dinâmico dos atletas, impedindo o cálculo da força efetiva por posição no motor de partida (FR-15).

**Approach:** Declarar os tipos parametrizáveis de regras de atletas em `uaifoot-rules`, implementar a entidade `Player` e o cálculo inteiro de força efetiva em `uaifoot-core`, estender o carregamento e validação de `data/sample/` em `uaifoot-pack` e expor `PlayerView` em `uaifoot-engine` ocultando o potencial numérico.

## Boundaries & Constraints

**Always:** Manter atributos base em `u8` (`1..=99`), coleções determinísticas (`BTreeMap`/`Vec`) e cálculo de força efetiva exclusivamente em aritmética inteira com pontos-base (`0..=10_000`, zero float em `uaifoot-core`). Validar no `pack validate` faixas de atributos, máximo de 2 características do catálogo de 10 do `RuleSet` e presença de posição natural. Exibir em `PlayerView` apenas a faixa qualitativa de potencial para juniores e nunca o valor bruto.

**Never:** Expor `potencial: u8` em DTOs da `engine`, usar `f32`/`f64` ou `HashMap` no core, fixar perdas de familiaridade fora do `RuleSet` ou implementar evolução por idade, treinos, contratos ativos ou regens (escopo do marco `0.2` e posteriores; no `0.1` idades e atributos base permanecem estáticos).


**Decision (Características):** Fixar no `RuleSet` do 0.1 as 10 características `Finalizador`, `Cabeceador`, `Driblador`, `Armador`, `Marcador`, `Veloz`, `CobradorDeFalta`, `Lider`, `Muralha` e `PegadorDePenalti`.

## I/O & Edge-Case Matrix

| Scenario | Input / State | Expected Output / Behavior | Error Handling |
|----------|--------------|---------------------------|----------------|
| Carga nominal de atleta do pack fictício | JSON de clube em `data/sample/clubes/` com 16 atributos `1..=99`, potencial oculto, ≤2 características do `RuleSet`, posições e estado | `Player` alocado em `Arena<PlayerId, Player>` em ordem canônica de ID textual | N/A |
| Força efetiva por familiaridade | Jogador escalado em posição `Natural`, `Adaptado` ou `Improvisado` | Aplica redutor do `RuleSet` em pontos-base (`0`, `1_000` para ~10%, `2_500` para ~25%) sem truncamento com float | N/A |
| Visualização de potencial oculto | Consulta `PlayerView` para atleta júnior (sub-21) vs profissional | Júnior retorna apenas `PotentialBand` (`Medio`, `Alto`, `MuitoAlto`); profissional retorna `None` sem vazar o inteiro | N/A |
| Dados inválidos no pack | Atributo `0` ou `100`, >2 características, característica fora das 10 do `RuleSet` ou sem posição `Natural` | `pack validate` e `loader` rejeitam o arquivo apontando atleta e campo inválido | `PackError::InvalidPlayer` (`thiserror`) |

</frozen-after-approval>


## Code Map

- `crates/rules/src/player_rules.rs` -- declara `Position` (12 posições), `Familiarity`, `TraitId` indexado/parametrizado sobre o catálogo de 10 entradas do `RuleSet`, `PotentialBand` e `PlayerRulesDef` (redutores em pontos-base, pesos posicionais e limiares de faixa qualitativa)
- `crates/core/src/entities/player.rs` -- define `Player`, grupos `TechnicalAttrs`, `PhysicalAttrs`, `MentalAttrs`, `GoalkeeperAttrs`, `PlayerState` (`moral`, `condicao`, `forma`, `lesao`, `suspensao`) e `forca_efetiva_posicao`
- `crates/core/src/world.rs` -- integra `Arena<PlayerId, Player>` e `PlayerRulesDef` embutido no `World` autossuficiente criado em `new_game`
- `crates/pack/src/{schema.rs, validate.rs, loader.rs}` -- lê e valida `regras/jogadores.ron` e elencos de `clubes/*.json` (≥23 profissionais + 7 juniores por clube)
- `data/sample/{regras/jogadores.ron, clubes/}` -- fornece regras de jogador e atributos completos fictícios versionados no Git
- `crates/engine/src/{dto.rs, views/player.rs}` -- projeta `PlayerView` convertendo potencial de júnior em faixa qualitativa

## Tasks & Acceptance

**Execution:**
- [ ] `crates/rules/src/player_rules.rs` -- criar `Position`, `Familiarity`, `TraitId`, `PotentialBand` e `PlayerRulesDef` serializáveis em RON/JSON e reexportar em `crates/rules/src/lib.rs` -- estabelece o contrato puro de dados antes do core e do pack
- [ ] `crates/core/src/entities/player.rs` -- implementar `Player`, structs de atributos `u8` (`1..=99`), `PlayerState` e `forca_efetiva_posicao` em pontos-base, registrando em `entities/mod.rs` e `world.rs` -- entrega o modelo de domínio determinístico consumido pelo motor na Story 2.3
- [ ] `crates/pack/src/{schema.rs, validate.rs, loader.rs}` -- estender leitura e validação de `PlayerRulesDef` e atletas dos clubes (faixas `1..=99`, catálogo de 10 características, máximo 2 por atleta, composição mínima do elenco) -- bloqueia packs malformados na fronteira de entrada
- [ ] `data/sample/regras/jogadores.ron` -- adicionar configuração de familiaridade (`0`, `1_000`, `2_500` bps), pesos por posição, faixas de potencial e catálogo configurável de 10 características, atualizando `data/sample/clubes/*.json` -- torna o pack de exemplo compatível com o novo schema
- [ ] `crates/engine/src/views/player.rs` -- implementar `player_view(&World, PlayerId)` e DTOs em `dto.rs` expondo faixa qualitativa apenas para juniores -- garante encapsulamento da informação oculta
- [ ] `tests/determinism.rs` -- adicionar testes unitários e de integração cobrindo carga do pack, rejeição de inválidos, cálculo em pontos-base de familiaridade e omissão do potencial bruto na View -- comprova todos os critérios de aceite sem regressão

**Acceptance Criteria:**
- Given o pack fictício em `data/sample/`, when um jogador é carregado no `World`, then ele possui atributos `u8` em `1..=99` (técnicos: finalização, passe, drible, cruzamento, desarme, cabeceio; físicos: velocidade, resistência, força; mentais: posicionamento, decisão, liderança, temperamento; goleiro: reflexo, posicionamento, saída do gol), potencial oculto, até 2 características validadas contra a lista de 10 do `RuleSet`, mapa de posições dentre `GOL`, `ZAG`, `LD`, `LE`, `ALA`, `VOL`, `MC`, `MEI`, `PD`, `PE`, `SA`, `CA` com familiaridade e estado (`moral`, `condicao`, `forma`, `lesao`, `suspensao`).
- Given um jogador escalado em qualquer uma das 12 posições, when a força efetiva da posição é calculada no core, then a perda aplicada é `0%` (`Natural`), `~10%` (`Adaptado`) ou `~25%` (`Improvisado`) usando os valores configurados no `RuleSet` e aritmética estritamente inteira em pontos-base.
- Given um jogador consultado pela `PlayerView` na `engine`, when o atleta pertence à categoria júnior, then a View expõe somente a faixa qualitativa de potencial (`Medio`, `Alto` ou `MuitoAlto`) e nunca o número exato em juniores ou profissionais.

## Implementation Notes

## Spec Change Log

## Review Triage Log

## Design Notes

`PlayerRulesDef` declara o catálogo de 10 slugs válidos e os pesos posicionais somando `10_000` pontos-base por `Position`, aplicando `(10_000 - perda_bps) / 10_000` em inteiros:

```rust
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Serialize, Deserialize)]
pub enum Position { Gol, Zag, Ld, Le, Ala, Vol, Mc, Mei, Pd, Pe, Sa, Ca }

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum Familiarity { Natural, Adaptado, Improvisado }

pub fn forca_efetiva_posicao(p: &Player, pos: Position, rules: &PlayerRulesDef) -> u16 {
    let base_bps: u32 = rules.pesos_posicao(pos).ponderar_atributos(p); // 100..=9_900
    let fator_bps: u32 = 10_000u32.saturating_sub(u32::from(rules.perda_familiaridade_bps(p.familiaridade(pos))));
    ((base_bps * fator_bps + 5_000) / 10_000) as u16
}
```

## Verification

**Commands:**
- `cargo run -p uaifoot-cli -- pack validate data/sample` -- expected: exit 0 para clubes, juniores e `regras/jogadores.ron`
- `cargo test -p uaifoot-core -p uaifoot-pack -p uaifoot-engine` -- expected: familiaridade em bps e ocultação de potencial aprovadas
- `cargo clippy --workspace --all-targets -- -D warnings` -- expected: zero avisos e sem float ou `HashMap`
