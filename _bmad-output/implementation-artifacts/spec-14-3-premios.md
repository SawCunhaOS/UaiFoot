---
title: "Story 14.3: Prêmios"
type: 'feature'
created: '2026-11-29'
status: 'ready-for-dev'
route: 'dispatch'
review_loop_iteration: 0
context:
  - '{project-root}/_bmad-output/implementation-artifacts/epic-14-context.md'
---

<frozen-after-approval reason="human-owned intent — do not modify unless human renegotiates">

## Intent

**Problem:** Grandes campanhas de técnicos, clubes, países, atletas e artilheiros passam sem reconhecimento mensal ou anual nem registro histórico permanente por ano, deixando o mundo vivo e o histórico do usuário sem marcos de premiação (FR-34).

**Approach:** Gerar técnico do mês em `MonthStart` e prêmios anuais na `Virada` — Melhor Técnico (técnico do ano), técnico revelação, Melhor Clube, Melhor País, Melhor Jogador de cada uma das 12 posições (`Position::ALL`), Bola de Ouro, seleção/craque do campeonato e prêmio ao clube pelo artilheiro de cada competição — persistindo permanentemente os prêmios anuais com o ano da conquista em `World.historico_premios: BTreeMap<i32, SeasonAwards>`, gravando eventos no feed, resetando `notas_temporada` após a apuração e expondo histórico consultável por ano e por entidade (além da galeria de troféus do usuário).

## Boundaries & Constraints

**Always:** Usar média em meias estrelas/centésimos inteiros com mínimo de `10` jogos avaliados para seleção/craque do campeonato e Melhor Jogador de cada posição (com fallback determinístico para `>= 1` jogo apenas quando nenhum atleta natural daquela posição atingir o mínimo na temporada); classificar jogadores nas 12 posições de `Position::ALL` (`GOL`, `ZAG`, `LD`, `LE`, `ALA`, `VOL`, `MC`, `MEI`, `PD`, `PE`, `SA`, `CA`) pela posição natural (`Familiarity::Natural`); calcular Melhor Técnico combinando aproveitamento do clube (`70%`) + média das notas do elenco (`30%`), Melhor Clube por aproveitamento em pontos-base e desempates inteiros (`pontos`, `vitorias`, `saldo_gols`, `gols_pro`, `ClubId`), e Melhor País combinando desempenho agregado dos clubes do país (`60%`) + média de notas dos jogadores daquela nacionalidade (`40%`), usando 100% da frente disponível quando só uma existir; usar desempate inteiro determinístico com menor `Id` como critério final; emitir `GameEventKind` no passado apenas com IDs, `Position` e números; registrar premiação financeira do artilheiro no clube via delta `Money(i64)` `checked_*`; persistir permanentemente cada prêmio anual com o `ano: i32` em que foi ganho, vencedor, clube de vínculo na época e métricas em `World.historico_premios: BTreeMap<i32, SeasonAwards>` (nunca podado na compactação), refletindo histórico por ano/entidade e galeria de troféus em `carreira/` e `meu-clube/`; zerar `notas_temporada` na `Virada` após a apuração dos prêmios.

**Never:** Usar floats ou ordenação instável para desempate de prêmios; incluir strings formatadas dentro de `GameEventKind`; calcular prêmios anuais antes da conclusão das competições na `Virada`; descartar ou sobrescrever prêmios de anos anteriores em `World.historico_premios`.

## I/O & Edge-Case Matrix

| Scenario | Input / State | Expected Output / Behavior | Error Handling |
|----------|--------------|---------------------------|----------------|
| Técnico do mês | Mês encerrado em `MonthStart` com ≥ 1 rodada disputada | Elege técnico do mês por aproveitamento/média e publica no feed | N/A |
| Mês sem jogos | Mês sem partidas oficiais (férias/pré-temporada) | Nenhum prêmio de técnico do mês é emitido no ciclo | N/A |
| Prêmios na `Virada` | Temporada encerrada com partidas, artilheiros e notas registradas | Saem Melhor Técnico (ano), técnico revelação, Melhor Clube, Melhor País, Melhor Jogador de cada uma das 12 posições, Bola de Ouro, craque/seleção (mín. 10 jogos) e bônus de artilharia ao clube; grava `SeasonAwards` em `World.historico_premios[ano]` e zera `notas_temporada` | N/A |
| Melhor País parcial | País possui apenas clubes com jogos ou apenas jogadores avaliados na temporada | Usa 100% da frente disponível em escala `0..=10_000` sem penalizar ausência da outra frente | N/A |
| Posição com < 10 jogos ou vazia | Nenhum atleta natural da posição atingiu `min_jogos_posicao = 10` | Fallback determinístico para atletas naturais da posição com `>= 1` jogo avaliado; se ninguém atuou na posição, ela fica ausente do mapa do ano | N/A |
| Histórico multi-temporada | Múltiplas viradas de temporada consecutivas | `World.historico_premios` mantém todos os anos intactos (`BTreeMap<i32, SeasonAwards>`), consultáveis por ano e por entidade (técnico, clube, país, jogador) | N/A |
| Usuário premiado | Usuário vence prêmio mensal ou anual | Entra no histórico da Carreira, em `historico_premios` e na galeria de troféus em Carreira e Meu Clube | N/A |
| Conquista do título `Craque` | Atleta com `craque == false` atinge força efetiva `>= 85`, média `>= 8,0` em `>= 15` jogos na temporada, ou vence Bola de Ouro / Melhor Jogador da Posição na `Virada` | Recebe título permanente `craque = true` com `craque_desde_ano = Some(ano)` e emite `GameEventKind::TituloCraqueConquistado` no feed | N/A |
| Empate em critério | Dois candidatos empatam em pontuação de prêmio | Desempate determinístico por critérios secundários e menor `Id` | N/A |

</frozen-after-approval>

## Code Map

- `crates/rules/src/career_rules.rs` -- define `AwardWeightsRule` e `AwardCriteriaDef` (`#[serde(default)]`: `min_jogos_posicao`, pesos de Melhor Técnico `70/30` e Melhor País `60/40`, bônus de artilheiro)
- `crates/core/src/world.rs` -- adiciona `historico_premios: BTreeMap<i32, SeasonAwards>` ao `World` com dono `Stage::Virada` (`Campo::HistoricoPremios`)
- `crates/core/src/career/progression.rs` (ou `crates/core/src/awards.rs`) -- calcula técnico do mês, Melhor Técnico (do ano), técnico revelação, Melhor Clube, Melhor País, Melhor Jogador das 12 posições, Bola de Ouro e prêmios de competição
- `crates/core/src/competitions/season_rollover.rs` -- invoca premiações anuais na `Virada` antes do reset de `notas_temporada` e da compactação
- `crates/core/src/events.rs` -- adiciona variantes `GameEventKind` de prêmios no pretérito com IDs, `Position` e valores (`MelhorTecnicoEleito`, `MelhorClubeEleito`, `MelhorPaisEleito`, `MelhorJogadorPosicaoEleito`, etc.)
- `crates/engine/src/views/{awards.rs, career.rs, my_club.rs, competitions.rs, feed.rs}` -- expõe prêmios da temporada, histórico completo por ano e consultas por entidade (`coach_awards_history`, `club_awards_history`, `nation_awards_history`, `player_awards_history`), artilheiros e galeria de troféus
- `app/ui/src/screens/{carreira, meu-clube, fim-temporada}/` -- exibe galeria de troféus, premiações anuais (técnico, clube, país e 12 posições) e histórico por ano com `StarRating.tsx` e `FeedTicker.tsx`

## Tasks & Acceptance

**Execution:**
- [ ] `crates/rules/src/career_rules.rs` -- adicionar `AwardCriteriaDef` (com `#[serde(default)]`) e pesos/critérios inteiros das premiações mensais e anuais (Melhor Técnico `70/30`, Melhor País `60/40`, `min_jogos_posicao = 10`) -- parametrizar no `RuleSet`
- [ ] `crates/core/src/world.rs`, `command.rs`, `apply.rs` -- persistir `historico_premios: BTreeMap<i32, SeasonAwards>` (incrementando `FORMAT_VERSION` e atualizando save dourado) e adicionar `Command::RegistrarPremiosTemporada` e `Command::ZerarNotasTemporada` -- garantir escrita única AD-2 e preservação permanente por ano
- [ ] `crates/core/src/career/progression.rs` -- implementar `evaluate_monthly_coach_award` e `evaluate_annual_awards` cobrindo Melhor Técnico, técnico revelação, Melhor Clube, Melhor País, Melhor Jogador de cada uma das 12 posições (`Position::ALL` via `Familiarity::Natural`), Bola de Ouro, craque/seleção (mín. 10 jogos) e bônus de artilharia
- [ ] `crates/core/src/events.rs` -- registrar eventos de feed no final de `GameEventKind`/`EventKind` para cada prêmio emitido -- seguir padrão IDs/`Position`/números sem strings
- [ ] `crates/engine/src/views/` -- atualizar views de Carreira, Meu Clube, Competições e Feed e criar projeções de histórico de premiações por ano e por entidade (`season_awards_view`, `season_awards_by_year_view`, `coach_awards_history`, `club_awards_history`, `nation_awards_history`, `player_awards_history`), regenerando `bindings.ts` -- ligar troféus, histórico e feed
- [ ] `app/ui/src/screens/{carreira, meu-clube, fim-temporada}/` -- exibir galeria de troféus, lista de premiados da temporada (técnico, clube, país e 12 posições) e histórico por ano -- seguir i18n pt-BR e contraste AA
- [ ] `tests/uj_core.rs` -- testar `MonthStart`, `Virada`, Melhor Clube, Melhor País (combinado/parcial), 12 posições (mín. 10 jogos + fallback), persistência multi-temporada em `historico_premios`, reset de `notas_temporada`, desempate determinístico, bônus de artilheiro e galeria do usuário -- cobrir casos de borda

**Acceptance Criteria:**
- Given `MonthStart` e `Virada`, when os sistemas executam com jogos válidos, then são eleitos técnico do mês, Melhor Técnico (do ano), técnico revelação, Melhor Clube, Melhor País, Melhor Jogador de cada uma das 12 posições (`Position::ALL`), Bola de Ouro, seleção/craque do campeonato (mín. 10 jogos) e prêmio ao clube do artilheiro de cada competição, com eventos estruturados no feed e reset de `notas_temporada` ao fim da `Virada`.
- Given qualquer prêmio anual emitido na `Virada`, when gravado no `World`, then o registro permanece salvo em `World.historico_premios[ano]` com o ano da conquista, vencedor, vínculo e métricas, sendo consultável por ano e por entidade (técnico, clube, país e jogador) sem ser podado em temporadas futuras.
- Given um prêmio conquistado pelo usuário, when emitido no core, then o registro entra no histórico de carreira e aparece na galeria de troféus.

## Implementation Notes

## Spec Change Log

- **2026-12-01 (renegociação aprovada pelo usuário):** Ampliado o escopo da Story 14.3 para incluir os prêmios anuais de **Melhor Clube**, **Melhor País** (60% desempenho dos clubes do país + 40% média de notas dos jogadores da nacionalidade) e **Melhor Jogador de cada uma das 12 posições** (`Position::ALL` pela posição natural `Familiarity::Natural`, mín. 10 jogos com fallback `>= 1`), além do **histórico permanente de premiações indexado por ano** (`World.historico_premios: BTreeMap<i32, SeasonAwards>`) consultável por ano e por entidade e do reset de `notas_temporada` na `Virada`.
- **2026-12-01 (renegociação aprovada pelo usuário):** Adicionada na `Virada` a concessão do título permanente de **Craque** (`craque = true`, `craque_desde_ano = Some(ano)`, evento `TituloCraqueConquistado`) para atletas que atingirem força efetiva `>= 85`, média `>= 8,0` em `>= 15` jogos ou vencerem Bola de Ouro / Melhor Jogador da Posição (integrado às Stories `10.1`, `10.2` e `10.5`).

## Review Triage Log

## Design Notes

Todos os escores de premiação usam aritmética inteira com multiplicadores do `RuleSet` (pontos conquistados, aproveitamento em pontos-base `0..=10_000`, média de notas em centésimos `0..=1_000` e peso de divisão) e fallback determinístico pelo menor identificador da entidade. O prêmio ao clube pelo artilheiro gera comando de receita em `Money(i64)` na `Virada`. Os registros em `World.historico_premios` são compactos (apenas `ano`, IDs, `Position` e métricas inteiras) e nunca são descartados pela compactação da Story `3.8`.

```rust
pub enum AwardKind {
    CoachOfTheMonth, CoachOfTheYear, BreakthroughCoach,
    BestClub, BestNation, BestPlayerByPosition(Position),
    GoldenBall, LeagueBestPlayer, LeagueTopScorerClub,
}

pub struct SeasonAwards {
    pub ano: i32,
    pub melhor_tecnico: Option<BestCoachAward>,
    pub melhor_clube: Option<BestClubAward>,
    pub melhor_pais: Option<BestNationAward>,
    pub melhores_por_posicao: BTreeMap<Position, BestPositionPlayerAward>,
}

pub fn evaluate_monthly_coach_award(world: &World, rules: &CareerRules) -> Vec<Command>;
pub fn evaluate_annual_awards(world: &World, rules: &CareerRules) -> Vec<Command>;
```

## Verification

**Commands:**
- `cargo test -p uaifoot-core -- career::progression competitions::season_rollover` -- expected: prêmios mensais/anuais, artilharia e troféus validados
- `cargo run -p uaifoot-cli -- sim --seasons 2 --seed 7` -- expected: eventos de prêmio gerados em `MonthStart` e `Virada` sem panics
- `cargo clippy --workspace --all-targets -- -D warnings` -- expected: zero warnings
