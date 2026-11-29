---
title: "Story 9.1: Levantamento dos dados pendentes"
type: 'feature'
created: '2026-11-29'
status: 'ready-for-dev'
route: 'dispatch'
review_loop_iteration: 0
context:
  - '{project-root}/_bmad-output/implementation-artifacts/epic-9-context.md'
---

<frozen-after-approval reason="human-owned intent — do not modify unless human renegotiates">

## Intent

**Problem:** O pack real 2027 depende de dados regulatórios e esportivos não cobertos integralmente por fontes automáticas, incluindo formatos de estaduais, Ranking CBF completo e definições pós-temporada. Sem curadoria verificável, `fetch` e `build` não conseguem montar o calendário nem as divisões brasileiras de 2027.

**Approach:** Consolidar os dados pendentes em arquivos `.ron` e consultas SPARQL versionadas dentro de `crates/data-builder/curated/`, registrando a fonte primária oficial de cada entrada e executando as 8 consultas no Wikidata.

## Boundaries & Constraints

**Always:**
- Registrar `source` explícita em cada arquivo ou registro curado (federação estadual, CBF, Wikidata CC0 ou `openfootball/south-america` CC0).
- Marcar explicitamente qualquer fórmula provisória usada no Ranking CBF quando a metodologia oficial de algum critério estiver pendente.
- Manter ordenação determinística por ID/slug e zero dados proprietários no Git.

**Never:**
- Utilizar Wikipédia ou BID da CBF como fonte em qualquer campo ou consulta.
- Deixar TBDs sem marcação formal de fórmula provisória ou valores fictícios misturados aos dados curados.
- Armazenar fotos de atletas, marcas de patrocinadores reais ou dumps completos do cache no repositório.

## I/O & Edge-Case Matrix

| Scenario | Input / State | Expected Output / Behavior | Error Handling |
|----------|--------------|---------------------------|----------------|
| Curadoria completa | Dados dos 27 estaduais, 235 clubes CBF e 8 SPARQL | Arquivos `.ron` válidos em `curated/` com `source` registrada | N/A |
| Estadual sem regulamento final | AP, MT, MS ou RN com formato em ajuste | Formato 2027 + vagas fechadas com referência oficial da federação | Rejeitar entrada sem `source` |
| Fonte proibida detectada | URL/menção à Wikipédia ou BID da CBF | Verificação automática falha antes do `build` | Erro explícito indicando arquivo e linha |

</frozen-after-approval>

## Code Map

- `crates/data-builder/curated/estaduais-2027.ron` -- formato 2027, datas-base e vagas dos 27 estaduais (incluindo AP, MT, MS, RN) com `source`
- `crates/data-builder/curated/ranking-cbf.ron` -- pontuação dos 235 clubes do Ranking CBF e metodologia (ou fórmula provisória marcada)
- `crates/data-builder/curated/definicoes-2027.ron` -- rebaixados da Série A, campeão da Copa do Brasil e 12º clube da Sul-Sudeste
- `crates/data-builder/curated/sparql/*.rq` -- as 8 consultas SPARQL executadas (clubes, elencos, estaduais, 211 seleções FIFA masculinas, nomes por país com peso, inspiração de árbitros e técnicos livres)
- `crates/data-builder/src/curated_check.rs` -- validação de integridade, completude e proibição de fontes vedadas

## Tasks & Acceptance

**Execution:**
- [ ] `crates/data-builder/curated/estaduais-2027.ron` -- curar formato 2027 e vagas das 27 federações estaduais (incl. AP, MT, MS, RN) com fonte registrada -- fechar lacunas de calendário estadual
- [ ] `crates/data-builder/curated/ranking-cbf.ron` -- registrar pontuação dos 235 clubes e metodologia ou fórmula provisória sinalizada -- alimentar divisões e cabeças de chave
- [ ] `crates/data-builder/curated/definicoes-2027.ron` -- registrar rebaixados da Série A, campeão da Copa do Brasil e 12º clube da Sul-Sudeste -- completar participantes nacionais 2027
- [ ] `crates/data-builder/curated/sparql/*.rq` -- escrever e executar as 8 consultas SPARQL contra o endpoint Wikidata validando retornos -- preparar entrada para `fetch`
- [ ] `crates/data-builder/src/curated_check.rs` -- adicionar testes verificando 27 UFs, 235 clubes CBF, 8 queries e bloqueio a Wikipédia/BID CBF -- garantir auditoria automatizada

**Acceptance Criteria:**
- Given as pendências de dados de 2027, when o levantamento termina, then `crates/data-builder/curated/` contém com fonte registrada: formato 2027 e vagas dos 27 estaduais (incluindo AP, MT, MS, RN), pontuação dos 235 clubes do Ranking CBF e metodologia (ou fórmula provisória marcada), rebaixados da Série A, campeão da Copa do Brasil e 12º clube da Sul-Sudeste.
- Given as 8 consultas SPARQL em `crates/data-builder/curated/sparql/`, when executadas no endpoint público do Wikidata, then todas retornam conjuntos consistentes sem timeouts estruturais.
- Given todos os arquivos de `crates/data-builder/curated/`, when auditados pelo teste de fontes, then Wikipédia e BID da CBF não aparecem em nenhuma referência.

## Implementation Notes

## Spec Change Log

## Review Triage Log

## Design Notes

Os arquivos curados adotam schema RON tipado com campo obrigatório `source: String` e enum `MethodologyStatus::Oficial | Provisoria(String)` para impedir ambiguidades entre dado oficial e estimativa documentada.

```rust
#[derive(Debug, Deserialize)]
pub struct CuratedRankingEntry {
    pub club_slug: String,
    pub points: u32,
    pub position: u16,
    pub source: String,
}

#[derive(Debug, Deserialize)]
pub enum MethodologyStatus {
    Oficial { source: String },
    Provisoria { note: String, source: String },
}
```

## Verification

**Commands:**
- `cargo test -p data-builder curated_check` -- expected: todas as 27 UFs, 235 entradas do Ranking CBF, definições 2027 e ausência de Wikipédia/BID CBF aprovados
- `cargo clippy -p data-builder -- -D warnings` -- expected: zero warnings ou violações de lint
