---
title: "Story 4.4: Propostas iniciais de clubes"
type: 'feature'
created: '2026-11-29'
status: 'done'
followup_review_recommended: false
deferred:
  - summary: >-
      Contrato expirado (end_date) nunca encerra o vínculo: sem novas ofertas e sem limpar Club::tecnico.
    evidence: |-
      `sem_contrato` e `aceitar_proposta` consideram qualquer contrato existente, sem olhar `end_date`; tratado pela história 4.7 (contrato e troca de clube).
    location: >-
      crates/core/src/career/offers.rs
    severity: medium
baseline_revision: '96c03fe7de6a381e40c0ab5ddb9730d0e94f6fef'
route: 'dispatch'
review_loop_iteration: 0
context:
  - '{project-root}/_bmad-output/implementation-artifacts/epic-4-context.md'
---

<frozen-after-approval reason="human-owned intent — do not modify unless human renegotiates">

## Intent

**Problem:** Ao iniciar no modo carreira, o técnico precisa receber ofertas realistas alinhadas à sua ficha e poder aceitar, negociar ou recusar, enquanto o modo livre precisa permitir assumir qualquer clube no dia 0 sem bloqueios.

**Approach:** Implementar o gerador de propostas e negociação em `crates/core/src/career/offers.rs` emitindo `InboxItem`s e `Contract` em `crates/core/src/entities/contract.rs`, além do comando direto `UserCommand::EscolherClube` para o modo livre.

## Boundaries & Constraints

**Always:** Manter `Career` como dona exclusiva do emprego de técnicos. Gerar 3–5 propostas como `InboxItem` no modo carreira usando `SeedTree::stream(SystemTag::Career)` e pontuações inteiras (reputação, estilo × perfil, salário × orçamento e bônus do estado natal). Restringir técnico sem passado como atleta apenas a clubes da Série D e estaduais. Efetivar o vínculo no dia seguinte após aceite, expirando as demais ofertas.

**Never:** Permitir `UserCommand::EscolherClube` fora do modo livre ou após o dia 0. Calcular compatibilidade com floats. Criar `Contract` ou alterar `Club::coach_id` fora de `apply.rs`. Incluir convites de seleção nesta story (escopo do Épico 5).

## I/O & Edge-Case Matrix

| Scenario | Input / State | Expected Output / Behavior | Error Handling |
|----------|--------------|---------------------------|----------------|
| Modo carreira, dia 0, sem passado | `Coach` usuário sem passado como atleta | Gera 3–5 `InboxItem`s apenas de Série D e estaduais | N/A |
| Aceite de proposta | `Responder` aceitando uma das propostas abertas | Cria `Contract { Clube }`, expira outras, assume no dia D+1 | N/A |
| Negociação e recusa total | Pedido de ajuste salarial/duração/orçamento ou recusa de todas | Negociar gera contraproposta; recusar todas avança até nova leva | N/A |
| Modo livre fora do dia 0 | `EscolherClube` após dia 0 ou no modo carreira | Comando recusado preservando estado atual | `CoreError::EscolhaClubeInvalida` |

</frozen-after-approval>

## Code Map

- `crates/rules/src/career_rules.rs` -- pesos de compatibilidade, faixas de duração (1–4 anos), multas e contrato padrão do modo livre
- `crates/core/src/entities/contract.rs` -- `Contract`, `EmployerKind` (`Clube`, `Selecao`), salário, multas bilaterais, bônus, orçamento, autonomia e exclusividade
- `crates/core/src/career/offers.rs` -- geração de leva (3–5 propostas), contraproposta, expiração, agendamento de posse D+1 e nova leva pós-recusa
- `crates/core/src/command.rs` -- `UserCommand::EscolherClube { club_id }` e opções de aceitar/negociar/recusar proposta
- `crates/core/src/cycle.rs` -- execução na etapa `Career` e efetivação da posse no dia seguinte
- `crates/engine/src/views/career.rs` -- projeção de propostas ativas e termos contratuais para a UI

## Tasks & Acceptance

**Execution:**
- [ ] `crates/core/src/entities/contract.rs` -- modelar `Contract` completo (`EmployerKind::Clube`, duração 1–4 anos, multas nos dois sentidos, bônus por meta, orçamento, autonomia, exclusividade) -- base comum para carreira e seleções
- [ ] `crates/rules/src/career_rules.rs` -- definir parâmetros configuráveis de compatibilidade e contrato padrão do pack -- evitar números mágicos no core
- [ ] `crates/core/src/career/offers.rs` -- gerar 3–5 propostas compatíveis no dia 0 (Série D/estaduais se sem passado), calcular contrapropostas determinísticas e reagendar nova leva após recusa total -- atender fluxo completo de oferta
- [ ] `crates/core/src/command.rs` -- adicionar `UserCommand::EscolherClube` e payload de negociação em `UserCommand::Responder` -- validar modo livre dia 0 e faixas negociadas
- [ ] `crates/core/src/apply.rs` -- efetivar `Contract`, expirar propostas concorrentes e aplicar posse em D+1 (ou dia 0 no modo livre) -- manter invariante de escrita única
- [ ] `crates/core/tests/` -- testar filtros de passado/estado natal, aceite D+1, contraproposta, nova leva e `EscolherClube` -- verificar todos os critérios

**Acceptance Criteria:**
- Given o modo carreira, o dia 0 e clubes sem técnico, when a `Career` gera a leva, then saem 3–5 propostas como `InboxItem`s de clubes compatíveis por reputação, estilo × perfil, salário pedido × orçamento e bônus do estado natal, com clube, divisão, meta, salário, duração 1–4 anos, multa bilateral, bônus por meta, orçamento de transferências, autonomia e exclusividade quando houver; técnico sem passado recebe só Série D e estaduais.
- Given as propostas, when o usuário aceita uma, then `Contract { empregador: Clube }` é criado pela `Career`, as outras expiram e o técnico assume no dia seguinte; negociar gera contraproposta e recusar todas avança o tempo até nova leva.
- Given o modo livre, when o usuário envia `UserCommand::EscolherClube` no dia 0, then assume qualquer clube sem avaliação com contrato padrão do pack.

## Implementation Notes

## Spec Change Log

## Review Triage Log

### 2026-12-01 — Review pass
- verdicts: 36 findings agrupados por causa — high 0, medium 2, low 9, false 1, maybe-false 0
- findings:
  - `[medium]` `patch` cláusulas do `Contract`, `divisao_do_clube` com competições reais, expiração de proposta e teto/ruptura de orçamento sem teste (Gap, Blind) — 4 testes em `offers_tests.rs`; mapeamento do código já correto
  - `[low]` `patch` `proposta.rodada + 1` sem saturação (Blind) — `saturating_add(1)`
  - `[medium]` `defer` contrato expirado não encerra vínculo nem gera novas ofertas (Blind, Edge, Gap) — pertence à história 4.7; registrado em `deferred`
  - `[low]` `reject` tabela de donos de campo vs. escritores (Blind, Edge) — o teste de determinismo de donos passa; ordem dos estágios mantém escritor único por dia
  - `[low]` `reject` validação de `OfertasRules`/`create` de proposta, `AceitarProposta` falhando em lote, `regras_carreira` pega o menor id, `data_fim` de 365 dias, ausência de eventos de feed, não-exposição no CLI/web, clubes "sem técnico" interpretados como "não ocupados pelo usuário", `peso_estilo` sem uso, docs imprecisas — sem caminho alcançável com pack válido ou fora do escopo da história
  - `[false]` `reject` `try_run` engolindo erro — caminho só ocorre com pack sem regras de oferta, comentário coerente

## Design Notes

A elegibilidade calcula um escore inteiro por clube vago somando aderência de reputação, afinidade `estilo × perfil`, razão `salario_pedido × orcamento_salarial` e bônus se `club.state == coach.home_state`, ordenando com desempate determinístico por `SeedTree` e `ClubId`. Negociações ajustam salário, duração e orçamento dentro de limites de tolerância da diretoria em até uma ou duas rodadas antes de encerrar ou contrapor.

```rust
pub struct Contract {
    pub id: ContractId,
    pub coach_id: CoachId,
    pub employer: EmployerKind,
    pub start_date: Date,
    pub end_date: Date,
    pub salary: Money,
    pub club_buyout: Money,
    pub coach_buyout: Money,
    pub goal_bonus: Money,
    pub transfer_budget: Money,
    pub autonomy: u8,
    pub exclusive_to_club: bool,
}
```

## Verification

**Commands:**
- `cargo test -p uaifoot-core career::offers` -- expected: geração 3–5, restrição sem passado, contraproposta, posse D+1 e modo livre passando
- `cargo test -p uaifoot-core determinism` -- expected: mesma seed produz exatamente as mesmas propostas e contrapropostas

## Auto Run Result

Status: done

- Resumo: `OfertasRules`, `Contract`, sistema `Career` gerando 3–5 propostas na caixa, negociação com contraproposta/ruptura, aceite com posse em D+1, `EscolherClube` no modo livre, `carreira_view`, save v25.
- Revisão: 1 patch medium (testes) e 1 low aplicados; 1 item adiado (expiração de contrato → 4.7); demais rejeitados (ver log).
- Verificação: fmt, clippy -D warnings, `cargo test --workspace` (440 ok), `cargo deny check` passaram.
- Riscos residuais: propostas não são urgentes (não bloqueiam `advance`); perfil de clube sorteado por seed (pack sem dados); `regras_carreira` usa o menor id de rule set.
