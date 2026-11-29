---
title: "Story 2.2: Árbitros e Leis do Jogo como dados"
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
- [ ] `crates/rules/src/laws.rs` -- criar `LawsDef` e `VarConfig` cobrindo substituições (oficiais, prorrogação e amistosos 8/11), cartões, W.O., contagens 5s/8s/10s, 1 min fora e lances revisáveis 2026/27, expondo também flags em `competition.rs` e `lib.rs` -- separa o contrato declarativo de regras da simulação
- [ ] `crates/core/src/entities/referee.rs` -- implementar `Referee`, `escalar_arbitro` via `SeedTree::stream` e `var_efetivo(&World, CompetitionId)` combinando `SaveOptions` e `CompetitionDef` -- entrega arbitragem e protocolo prontos para as Stories 2.3 a 2.5
- [ ] `crates/core/src/apply.rs` -- integrar `Arena<RefereeId, Referee>` e `LawsDef` em `world.rs` e restringir `UserCommand::DefinirOpcao` para recusar ativação de VAR onde `var_disponivel == false` -- preserva a invariante de escrita única e validade de opções
- [ ] `crates/pack/src/{schema.rs, validate.rs, loader.rs}` -- validar faixas estritas de `LawsDef`, coerência de VAR por competição e atributos `1..=99` de `arbitros.json`, populando o `World` em ordem lexicográfica de `id` -- protege contra packs inconsistentes
- [ ] `data/sample/regras/leis.ron` -- gravar as Leis IFAB 2026/27 padrão, criar `data/sample/arbitros.json` com árbitros fictícios variados e atualizar competições de exemplo -- habilita execução imediata pela CLI
- [ ] `tests/determinism.rs` -- testar `pack validate` com entradas fora de faixa, determinismo de `escalar_arbitro` e precedência/bloqueio de `var_efetivo` -- assegura cobertura integral dos critérios

**Acceptance Criteria:**
- Given o `RuleSet` em `.ron` no pack, when o pack é lido e validado, then ele declara substituições (`5` em `3` paradas, `+1/+1` na prorrogação, intervalo não conta), limite em amistosos de seleção (`8`, ou `11` com acordo), acúmulo de amarelos para suspensão (`3`), W.O. com menos de `7` em campo, contagens de `5 s`/`8 s` (e `10 s` na saída), `1` minuto fora após atendimento, lances revisáveis pelo VAR (incluindo novidades 2026/27 e escanteio como opção da competição) e disponibilidade de VAR por competição, e `pack validate` rejeita qualquer valor fora de faixa.
- Given árbitros fictícios declarados no pack, when o mundo é criado via `new_game`, then cada árbitro possui `precisao`, `rigor_cartoes` e `condicionamento` (`1..=99`) e é escalado por competição com sorteio determinístico derivado da seed.
- Given uma competição no save ativo, when o VAR efetivo da competição é consultado ou alterado nas opções ajustáveis, then seu estado resolve `opcao_do_save.unwrap_or(pack)` e a opção só pode ser ligada onde o `RuleSet` declara o VAR disponível.

## Implementation Notes

## Spec Change Log

## Review Triage Log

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
