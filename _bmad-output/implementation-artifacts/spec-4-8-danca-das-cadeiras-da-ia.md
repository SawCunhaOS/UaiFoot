---
title: "Story 4.8: Dança das cadeiras da IA"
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

**Problem:** Sem rotatividade autônoma dos técnicos controlados pela IA, clubes rivais manteriam treinadores indefinidamente mesmo após campanhas desastrosas, tornando o mercado de técnicos estático e irreal.

**Approach:** Implementar em `crates/core/src/career/ai_coaches.rs` a avaliação contínua de técnicos `Controle::Ia` com as mesmas regras de confiança/demissão do usuário, contratação determinística de substitutos livres compatíveis (podendo incluir proposta ao usuário) e reposição automática de técnicos gerados quando o mercado ficar escasso.

## Boundaries & Constraints

**Always:** Usar exatamente os mesmos limiares de confiança (`50`/`30`/`15` e proteção de 6 rodadas) de `confidence.rs` para `Controle::Ia`; emitir `GameEventKind` no passado apenas com IDs para o feed ("dança das cadeiras"); gerar novos técnicos apenas com `SeedTree::stream` (`SystemTag::CarreiraIa`) e `CoachId` via `TmpRef` em `apply.rs`; manter ordenação determinística por `ClubId`/`CoachId`.

**Never:** Criar lógica divergente entre IA e usuário para demissão, permitir que um clube da IA fique indefinidamente sem técnico em dia de jogo, usar `float`/`HashMap`/I/O no core ou incluir ex-jogadores aposentados nesta etapa (entra apenas no Marco 0.2).

## I/O & Edge-Case Matrix

| Scenario | Input / State | Expected Output / Behavior | Error Handling |
|----------|--------------|---------------------------|----------------|
| Demissão de técnico IA | Técnico `Controle::Ia` com confiança < 15 ou ultimato falho | Demitido pelas regras de `confidence.rs`; gera evento `Feed` de demissão e abre vaga no clube | N/A |
| Contratação de substituto | Clube sem técnico; técnicos livres + usuário compatível | Seleciona técnico livre compatível (reputação/estilo/salário) ou envia proposta ao usuário; emite evento `Feed` | N/A |
| Mercado escasso | Quantidade de técnicos livres abaixo do mínimo da regra | Gera novos `Coach` (`Controle::Ia`) deterministicamente via `NameTable` e `SeedTree` até atingir piso | `CoreError` tipado se `NameTable` vazia |
| Rodada protegida IA | Técnico IA recém-contratado (< 6 rodadas, sem goleadas) | Mantido no cargo sem demissão prematura | N/A |

</frozen-after-approval>

## Code Map

- `crates/rules/src/career_rules.rs` -- piso mínimo de técnicos livres no mercado e pesos de compatibilidade da contratação IA
- `crates/core/src/career/ai_coaches.rs` -- ciclo de demissão IA, seleção de substituto, envio de proposta ao usuário e geração de reposição
- `crates/core/src/career/confidence.rs` -- regras unificadas de alerta, ultimato e demissão aplicadas a `Usuario` e `Ia`
- `crates/core/src/events.rs` -- variantes `GameEventKind` para demissão e contratação ("dança das cadeiras")
- `crates/core/src/cycle.rs` & `crates/core/src/apply.rs` -- execução no estágio `Career` e criação de `CoachId`/`ContractId` via `TmpRef`

## Tasks & Acceptance

**Execution:**
- [ ] `crates/rules/src/career_rules.rs` -- definir limiar de escassez de técnicos livres e parâmetros de reposição -- configurar mercado vivo
- [ ] `crates/core/src/career/ai_coaches.rs` -- implementar seleção de técnico livre compatível por reputação, estilo e orçamento, além de opção de proposta ao usuário -- simular mercado da IA
- [ ] `crates/core/src/career/ai_coaches.rs` -- implementar gerador determinístico de técnicos `Ia` usando `SeedTree` e `NameTable` quando livres < mínimo -- evitar falta de treinadores
- [ ] `crates/core/src/events.rs` -- emitir eventos `Feed` estruturados (IDs de técnico e clube) em cada demissão e contratação -- alimentar ticker e feed
- [ ] `crates/core/src/cycle.rs` -- integrar rotina de `ai_coaches` no estágio `Career` após `confidence` -- garantir demissão e reposição no mesmo ciclo
- [ ] `crates/core/src/career/ai_coaches.rs` -- adicionar testes cobrindo demissão IA, contratação compatível, proposta ao usuário e reposição por escassez -- verificar determinismo

**Acceptance Criteria:**
- Given técnicos com `controle: Ia` cuja confiança cai abaixo do limite de demissão ou falha no ultimato, when o estágio `Career` executa, then são demitidos pela mesma regra aplicada ao usuário.
- Given um clube sem técnico após demissão IA, when busca substituto, then contrata um técnico livre compatível ou envia proposta ao usuário caso atenda aos critérios de compatibilidade.
- Given cada troca de comando na IA e eventual escassez no mercado livre, when concluída a operação, then emite evento de feed ("dança das cadeiras") e gera novos técnicos `Ia` deterministicamente para repor o mercado (ficando ex-jogadores aposentados reservados ao Marco 0.2).

## Implementation Notes

## Spec Change Log

## Review Triage Log

## Design Notes

Para evitar ciclos infinitos ou contratação de um mesmo técnico por dois clubes no mesmo dia, `ai_coaches.rs` processa clubes vagos em ordem crescente de `ClubId`, mantendo um `BTreeSet<CoachId>` local de técnicos já alocados no lote atual e usando `TmpRef` para técnicos recém-gerados antes do `apply.rs`.

```rust
pub fn run_ai_coach_carousel(world: &World, rng: &mut SeedTree) -> Vec<Command>;
pub fn generate_replacement_coach(world: &World, rng: &mut SeedTree, tmp_id: TmpRef) -> Command;
```

## Verification

**Commands:**
- `cargo test -p uaifoot-core career::ai_coaches` -- expected: testes de demissão IA, contratação, feed e reposição de escassez passam determinísticamente
- `cargo test --test determinism` -- expected: simulação de temporada com dança das cadeiras produz hash idêntico em 1×N threads
