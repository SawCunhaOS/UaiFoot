---
title: "Story 2.1: Jogadores com atributos, posições e estado"
type: 'feature'
created: '2026-11-29'
status: 'done'
baseline_revision: 'dde7e6422fcd32548f1eb4a2ae0328a99d870d6e'
route: 'dispatch'
review_loop_iteration: 0
followup_review_recommended: true
deferred:
  - summary: >-
      `pack validate` não confere a idade de quem está em `juniores`, então um atleta acima do limite recebe a faixa de potencial.
    evidence: |-
      `idade_maxima_junior` existe nas regras e nenhuma validação o usa (a checagem de idade já faltava antes desta story). No pack de exemplo os juniores têm de 15 a 18 anos.
    location: >-
      crates/pack/src/validate.rs
    severity: low
  - summary: >-
      O potencial numérico continua acessível a hosts por `GameSession::sim_state()`, fora das Views.
    evidence: |-
      O acessor é anterior a esta story; os DTOs não expõem o valor. Resolver antes do `GameClient` (Story 6.1), por exemplo servindo Views pela sessão (AD-4).
    location: >-
      crates/engine/src/session.rs
    severity: low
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
- [x] `crates/rules/src/player_rules.rs` -- criar `Position`, `Familiarity`, `TraitId`, `PotentialBand` e `PlayerRulesDef` serializáveis em RON/JSON e reexportar em `crates/rules/src/lib.rs` -- estabelece o contrato puro de dados antes do core e do pack
- [x] `crates/core/src/entities/player.rs` -- implementar `Player`, structs de atributos `u8` (`1..=99`), `PlayerState` e `forca_efetiva_posicao` em pontos-base, registrando em `entities/mod.rs` e `world.rs` -- entrega o modelo de domínio determinístico consumido pelo motor na Story 2.3
- [x] `crates/pack/src/{schema.rs, validate.rs, loader.rs}` -- estender leitura e validação de `PlayerRulesDef` e atletas dos clubes (faixas `1..=99`, catálogo de 10 características, máximo 2 por atleta, composição mínima do elenco) -- bloqueia packs malformados na fronteira de entrada
- [x] `data/sample/regras/jogadores.ron` -- adicionar configuração de familiaridade (`0`, `1_000`, `2_500` bps), pesos por posição, faixas de potencial e catálogo configurável de 10 características, atualizando `data/sample/clubes/*.json` -- torna o pack de exemplo compatível com o novo schema
- [x] `crates/engine/src/views/player.rs` -- implementar `player_view(&World, PlayerId)` e DTOs em `dto.rs` expondo faixa qualitativa apenas para juniores -- garante encapsulamento da informação oculta
- [x] `tests/determinism.rs` -- adicionar testes unitários e de integração cobrindo carga do pack, rejeição de inválidos, cálculo em pontos-base de familiaridade e omissão do potencial bruto na View -- comprova todos os critérios de aceite sem regressão

**Acceptance Criteria:**
- Given o pack fictício em `data/sample/`, when um jogador é carregado no `World`, then ele possui atributos `u8` em `1..=99` (técnicos: finalização, passe, drible, cruzamento, desarme, cabeceio; físicos: velocidade, resistência, força; mentais: posicionamento, decisão, liderança, temperamento; goleiro: reflexo, posicionamento, saída do gol), potencial oculto, até 2 características validadas contra a lista de 10 do `RuleSet`, mapa de posições dentre `GOL`, `ZAG`, `LD`, `LE`, `ALA`, `VOL`, `MC`, `MEI`, `PD`, `PE`, `SA`, `CA` com familiaridade e estado (`moral`, `condicao`, `forma`, `lesao`, `suspensao`).
- Given um jogador escalado em qualquer uma das 12 posições, when a força efetiva da posição é calculada no core, then a perda aplicada é `0%` (`Natural`), `~10%` (`Adaptado`) ou `~25%` (`Improvisado`) usando os valores configurados no `RuleSet` e aritmética estritamente inteira em pontos-base.
- Given um jogador consultado pela `PlayerView` na `engine`, when o atleta pertence à categoria júnior, then a View expõe somente a faixa qualitativa de potencial (`Medio`, `Alto` ou `MuitoAlto`) e nunca o número exato em juniores ou profissionais.

## Implementation Notes

- `PlayerRulesDef` é lido de `regras/jogadores.ron` (fora do mapa de `RuleSet`) e fica em `World::regras_jogadores`; `RegrasJogador` segue no `RuleSet`.
- `Player::posicao` e `Player::moral` saíram: o setor (cotas do elenco) vem da primeira posição `Natural` na ordem de `Position`; a moral está em `estado.moral` e, ausente no pack, continua sorteada pela seed.
- Júnior na `PlayerView` é quem está em `Club::juniores` (não calculado por idade).
- Mudança de formato (AD-18): `SCHEMA_VERSION` 2, `FORMAT_VERSION` 4 e save dourado `save-v4`.
- `pack validate` passou a aceitar o diretório dos fontes, exigido pelo comando de verificação.
- Rejeições de packs inválidos estão em `crates/pack/tests/pack.rs`; carga, pontos-base e View em `tests/determinism.rs`.

## Spec Change Log

## Review Triage Log

### 2026-11-30 — Review pass
- verdicts: 35 findings — high 0, medium 4, low 26, false 5, maybe-false 0
- findings:
  - `[low]` `[defer]` júnior não conferido por idade — pré-existente na validação; registrado em `deferred`.
  - `[low]` `[reject]` `Command::Create` não valida o jogador — nenhum sistema de produção cria jogadores; validar adiciona guardas.
  - `[low]` `[reject]` 12 jogadores com potencial abaixo da força atual — dados fictícios sem consumidor além da faixa; calibragem é a Story 2.10.
  - `[low]` `[reject]` `perdas_bps` sem ordem entre níveis — erro improvável de autor de pack; exige nova guarda.
  - `[low]` `[reject]` chaves duplicadas em `posicoes`/`pesos` — improvável; exigiria desserializador próprio.
  - `[low]` `[patch]` duas posições `Natural` sem teste — teste de `{ZAG, CA}` como `Defesa`.
  - `[low]` `[patch]` `InvalidPlayer.campo` não bate com o fonte — `campo` com o caminho do JSON e posições na grafia do arquivo.
  - `[low]` `[reject]` arredondamento duplo na força — segue as Design Notes; 1 ponto-base; mudar seria editar o desenho do spec.
  - `[low]` `[reject]` posição sem pesos vale 0 — documentado e barrado pelo validador.
  - `[low]` `[reject]` `Attribute` e `Setor` não reexportados — não há host consumidor; reexportar amplia a API.
  - `[low]` `[defer]` potencial acessível por `sim_state()` — acessor anterior; registrado em `deferred`.
  - `[low]` `[patch]` doc de `world.rs` desatualizada — tabela e doc de `regras_jogadores` atualizadas.
  - `[medium]` `[patch]` defaults de `estado` e lesão/suspensão sem teste — asserções no teste de carga.
  - `[low]` `[patch]` comentário do teste de CLI promete o que não confere — afirmação removida.
  - `[low]` `[patch]` catálogo fora do `RuleSet` e nomes livres — o arquivo `regras/jogadores.ron` é o desenho do Code Map; os 10 nomes do exemplo agora são conferidos.
  - `[low]` `[reject]` `Command::Create` aceita jogador inválido — inalcançável hoje; exige guardas.
  - `[low]` `[reject]` chaves duplicadas sobrescrevem — mesma razão.
  - `[low]` `[reject]` perdas invertidas aceitas — mesma razão.
  - `[low]` `[reject]` faixas estreitas revelam o potencial — configuração deliberada do autor do pack.
  - `[low]` `[reject]` `load` não revalida jogadores e regras — só com save forjado; exige guardas.
  - `[false]` `[reject]` perdas e catálogo fora do `RuleSet` — o spec define `PlayerRulesDef` em `regras/jogadores.ron`; os valores vêm de dados.
  - `[medium]` `[patch]` `lesao`/`suspensao` do pack não verificadas — asserções adicionadas.
  - `[medium]` `[patch]` defaults de `estado` não verificados — asserções adicionadas.
  - `[medium]` `[patch]` braços de `Attributes::get` trocáveis — teste com 16 valores distintos.
  - `[low]` `[patch]` setor com duas `Natural` sem teste — teste adicionado.
  - `[low]` `[patch]` ramos de `check_player_rules` sem teste — cinco linhas na tabela.
  - `[low]` `[patch]` campo de erro usa nome da variante — caminho do JSON.
  - `[false]` `[reject]` regras fora do `RuleSet` — desenho prescrito pelo Code Map e pela Verification.
  - `[low]` `[patch]` nomes das características não fixados no código — asserção dos 10 nomes no pack de exemplo.
  - `[low]` `[defer]` júnior por pertencimento, não por idade — o AC fala em categoria júnior; a checagem de idade está em `deferred`.
  - `[false]` `[reject]` erros de parse não usam `InvalidPlayer` — a matriz lista quatro casos semânticos, todos cobertos; erro de parse aponta arquivo e motivo.
  - `[low]` `[defer]` potencial acessível pela sessão — registrado em `deferred`.
  - `[false]` `[reject]` `player_view` e força sem consumidor — o intent pede expor a View; o motor de partida vem na Story 2.3.
  - `[false]` `[reject]` ordem canônica da arena sem teste novo — alocação inalterada e coberta desde o Épico 1.
  - `[low]` `[reject]` perdas sem ordem validada — mesma razão do item de `perdas_bps`.
- Nota: o diff entregue aos revisores trazia só um excerto dos 8 `clubes/*.json` regenerados; os arquivos completos ficaram disponíveis no repositório.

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

## Auto Run Result

Status: done

**Resumo:** o jogador ganhou os 16 atributos, potencial oculto, características, posições com familiaridade e estado. A força efetiva por posição é calculada em pontos-base, o pack valida os dados novos e `player_view` mostra só a faixa de potencial dos juniores.

**Arquivos alterados:**
- `crates/rules/src/player_rules.rs`, `lib.rs` — posições, atributos, características e `PlayerRulesDef`.
- `crates/core/src/{entities/*, apply.rs, world.rs, lib.rs}` — novo `Player` e `forca_efetiva_posicao`.
- `crates/pack/src/*`, `tests/pack.rs` — schema 2, carga e validação.
- `crates/engine/src/{dto.rs, views/*, lib.rs}` — `PlayerView`.
- `crates/cli/*` — `pack validate` também aceita o diretório dos fontes.
- `crates/save/src/format.rs`, `tests/golden/save-v4.*` — formato de save 4.
- `data/sample/` — regras de jogador e 240 jogadores regenerados.
- `tests/determinism.rs` — testes novos.

**Revisão:** 35 achados. Corrigidos (por entrada, no maior veredito): 2 medium (estado do pack e defaults; `Attributes::get`) e 6 low (duas posições `Natural`; ramos das regras; caminho do campo de erro; docs; comentário do teste de CLI; nomes das características). Adiados: 2 (idade dos juniores; potencial acessível por `sim_state()`). Rejeitados e motivos no Review Triage Log.

**Revisão de acompanhamento recomendada:** sim. Os patches não passaram por revisão independente, em especial o novo mapeamento de caminhos de erro em `validate.rs`.

**Verificação (Linux):** `fmt`, `clippy` (workspace, `uaifoot-core` e wasm), `cargo test --workspace` (128 passaram), `cargo deny check`, `pack validate data/sample` e testes wasm no Firefox headless passaram. Nativo (1 e 8 threads) e Firefox deram o hash `fff35b9840d6086541190f0de94bbcfb3d37510b32fdefa188d2fc44e7cda56d`.

**Mudanças de formato:** schema do pack 2 e save 4; packs e saves antigos são recusados.

**Decisões tomadas na implementação:** o catálogo e as perdas ficam em `regras/jogadores.ron` (um por mundo), não por `RuleSet`; júnior é quem está em `juniores`; o setor das cotas vem da primeira posição `Natural`; `lesao` conta dias e `suspensao` conta jogos.

**Riscos residuais:** Chrome, Windows e o workflow no GitHub não rodaram. Atributos e pesos são provisórios até a Story 2.10. O gerador dos dados de exemplo não está no repositório.

