---
title: "Story 9.5: Lista de exclusão e processo de remoção"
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

**Problem:** Atletas, técnicos ou clubes podem solicitar a remoção de seus dados reais do jogo distribuído. Sem um mecanismo declarativo, auditável e testado no build, pedidos legítimos de remoção exigiriam edições manuais frágeis e arriscariam regressão em releases futuros.

**Approach:** Criar `crates/data-builder/exclusoes.ron` e o módulo `exclusions.rs` aplicados durante `data-builder build`, substituindo integralmente os atributos identificáveis de qualquer entidade listada pelo ID da fonte por equivalentes fictícios determinísticos, além de documentar o canal no `README.md` e em template de issue.

## Boundaries & Constraints

**Always:**
- Chavear cada entrada de `exclusoes.ron` pelo identificador imutável da fonte (ex.: Wikidata QID do clube/técnico/atleta ou `jog-<fonte>-<id>`), acompanhado de motivo/referência sem expor dados pessoais extras.
- Substituir nome, slug, cores, escudo e qualquer referência de imagem da entidade excluída por equivalentes fictícios gerados deterministicamente via `ChaCha8Rng`.
- Executar o filtro de exclusão antes de gravar JSON/RON e `assets/escudos/` no `.uaipack`, impedindo vazamento em relatórios de cobertura ou metadados.
- Documentar o procedimento público de solicitação de remoção no `README.md` e em `.github/ISSUE_TEMPLATE/remocao-dados.yml`.

**Never:**
- Deixar o slug original, nome real, cores oficiais ou arquivo `assets/escudos/<slug_real>.png` no `.uaipack` para uma entidade listada em `exclusoes.ron`.
- Quebrar o equilíbrio numérico do elenco (`23` profissionais `3/8/7/5` + `7` juniores) ou a integridade referencial das competições ao anonimizar uma entidade.

## I/O & Edge-Case Matrix

| Scenario | Input / State | Expected Output / Behavior | Error Handling |
|----------|--------------|---------------------------|----------------|
| Clube excluído em `exclusoes.ron` | QID ou ID de clube real presente na lista | Nome, slug, cores e escudo trocados por fictícios; mantendo divisão e elenco funcional | N/A |
| Jogador ou técnico excluído | ID da fonte (`P2446` / Wikidata QID) na lista | Substituído por atleta/técnico fictício determinístico sem vínculo ao nome/imagem real | N/A |
| Entrada malformada em `exclusoes.ron` | Sintaxe RON inválida ou chave vazia | Build aborta antes de gerar `.uaipack` | Erro `anyhow` claro indicando linha e campo |

</frozen-after-approval>

## Code Map

- `crates/data-builder/exclusoes.ron` -- registro versionado no Git contendo os IDs de fonte a anonimizar nos builds
- `crates/data-builder/src/exclusions.rs` -- parser de `exclusoes.ron` e substituição determinística de nome, slug, cores, escudo e imagem antes da escrita do pack
- `crates/data-builder/src/build.rs` -- ponto de aplicação obrigatória de `exclusions` sobre clubes, atletas, técnicos e escudos
- `README.md` & `.github/ISSUE_TEMPLATE/remocao-dados.yml` -- instruções públicas e formulário estruturado para pedidos de remoção

## Tasks & Acceptance

**Execution:**
- [ ] `crates/data-builder/exclusoes.ron` -- criar schema RON versionado com estrutura para clubes, atletas e técnicos chaveados pelo ID da fonte -- centralizar exclusões auditáveis
- [ ] `crates/data-builder/src/exclusions.rs` -- implementar carga validada e substituição determinística (nome, slug, cores, escudo e imagem) conectada ao `build.rs` -- garantir anonimização completa
- [ ] `README.md` & `.github/ISSUE_TEMPLATE/remocao-dados.yml` -- documentar fluxo claro de pedido de remoção e criar template de issue no GitHub -- atender requisito de transparência e opt-out
- [ ] `crates/data-builder/tests/exclusions_test.rs` -- testar remoção de clube e atleta verificando que nenhum nome, slug, cor ou PNG real consta no `.uaipack` nem nos relatórios -- prevenir regressão

**Acceptance Criteria:**
- Given uma entrada válida em `exclusoes.ron` chaveada pelo identificador da fonte, when `data-builder build` roda, then nome, slug, cores, escudo e imagem daquela entidade são substituídos por dados fictícios determinísticos.
- Given o `.uaipack` gerado no teste de exclusão, when inspecionados todos os arquivos e assets internos, then o item excluído não aparece com nenhum dado real no pack.
- Given o repositório, when um interessado consulta a documentação, then `README.md` e `.github/ISSUE_TEMPLATE/remocao-dados.yml` explicam como solicitar remoção.

## Implementation Notes

## Spec Change Log

## Review Triage Log

## Design Notes

O módulo `exclusions.rs` atua imediatamente após a normalização e antes da geração de escudos e serialização do tar, recalculando um `slug` fictício (`anon-<hash_curto>`) derivado da seed fixa e do índice ordenado da exclusão.

```rust
#[derive(Debug, Deserialize)]
pub struct ExclusionEntry {
    pub source_id: String,
    pub kind: ExclusionKind, // Club | Player | Coach
    pub ticket_ref: String,
}

pub fn apply_exclusions(
    dataset: &mut NormalizedDataset,
    exclusions: &[ExclusionEntry],
    rng: &mut ChaCha8Rng,
) -> anyhow::Result<ExclusionReport>;
```

## Verification

**Commands:**
- `cargo test -p data-builder exclusions` -- expected: entidade listada tem nome, slug, cores, escudo e imagem substituídos sem vazamento no `.uaipack`
- `cargo clippy -p data-builder -- -D warnings` -- expected: zero warnings ou desvios de lint
