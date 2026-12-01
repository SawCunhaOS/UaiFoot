---
title: "Story 17.2: Patches/overlays de atualização e edição por planilha (CSV)"
type: 'feature'
created: '2026-12-01'
status: 'ready-for-dev'
route: 'dispatch'
review_loop_iteration: 0
context:
  - '{project-root}/_bmad-output/implementation-artifacts/epic-17-context.md'
---

<frozen-after-approval reason="human-owned intent — do not modify unless human renegotiates">

## Intent

**Problem:** Atualizar janelas de transferências, viradas de temporada (sobe/desce) ou regras exige hoje reenviar o `.uaipack` inteiro (25–228 MB) ou editar manualmente JSONs longos de clubes.

**Approach:** Implementar: (1) `uaifoot pack unpack` no CLI; (2) sistema determinístico de patches/overlays (`.uaipatch` / pasta de patch) no `data-builder` e no `GameClient.pack` para aplicar transferências, sobe/desce, overrides de regras e novos assets sobre um `.uaipack` base; e (3) `data-builder export-csv` / `import-csv` para edição de clubes, jogadores e transferências via planilha (Excel/Google Sheets).

## Boundaries & Constraints

**Always:** Aplicar patches de forma 100% determinística (`BTreeMap`, ordem lexicográfica) sem modificar o `.uaipack` base; validar o resultado final com `uaifoot-pack::build` antes de gravar; recalcular `pack_id` com `blake3`; suportar preenchimento opcional de cotas mínimas (`--fill-quotas`) ao importar CSV ou aplicar transferências que deixem um clube abaixo de 23 profissionais / 7 juniores; zero `unwrap`/`expect`/`panic`/`HashMap`.

**Never:** Modificar saves `.uaifoot` existentes ao aplicar um patch; aceitar caminhos com `..` ou fora do schema do pack; perder IDs textuais estáveis de clubes ou jogadores durante round-trip CSV.

## I/O & Edge-Case Matrix

| Scenario | Input / State | Expected Output / Behavior | Error Handling |
|----------|--------------|---------------------------|----------------|
| Aplicar patch de mercado | `base.uaipack` + `patch/transferencias.ron` | Move jogadores entre clubes, valida elencos e gera novo `.uaipack` com novo `pack_id` | Erro explícito se jogador ou clube não existir |
| Aplicar patch de regras ou assets | `base.uaipack` + `patch/regras/padrao.ron` ou `patch/assets/` | Sobrescreve apenas os arquivos do delta e revalida tudo | `PackError` se regra/PNG for inválido |
| Round-trip CSV (export → edit → import) | `export-csv` → editar `clube_id`/atributos em `jogadores.csv` → `import-csv` | Reconstroi `.uaipack` válido preservando IDs, posições, características e assets | Relata linha e coluna exatas em erro de CSV |
| Desempacotar pack (`pack unpack`) | `uaifoot pack unpack pack.uaipack ./dir` | Extrai todos os arquivos `.ron`/`.json`/`.png` validando caminhos seguros | Recusa sobrescrever diretório não vazio sem `--force` |

</frozen-after-approval>

## Code Map

- `crates/cli/src/{main.rs, cmd_validate.rs}` -- subcomando `uaifoot pack unpack <arquivo.uaipack> <dir>`
- `crates/data-builder/src/patch.rs` -- leitor e aplicador de patches (`transferencias.ron`, `temporada.ron`, overrides de arquivos e `assets/`)
- `crates/data-builder/src/csv_io.rs` -- `export-csv` e `import-csv` (`clubes.csv`, `jogadores.csv`, `estadios.csv`, `competicoes.csv`)
- `crates/engine/src/pack_editor.rs` e `app/ui/src/screens/editor-pack/` -- ação "Aplicar patch" e "Exportar patch (delta)" no editor visual

## Tasks & Acceptance

**Execution:**
- [ ] `crates/cli/src/` -- implementar `uaifoot pack unpack <arquivo.uaipack> <dir>` com validação de caminho seguro -- permitir inspeção e edição aberta de qualquer pack
- [ ] `crates/data-builder/src/patch.rs` -- implementar formato de patch (`patch.ron` com `transferencias`, `sobe_desce`, `bump_date` + overrides de arquivos/`assets/`) e comando `data-builder patch` -- viabilizar atualizações leves de mercado, temporada e regras
- [ ] `crates/data-builder/src/csv_io.rs` -- implementar `data-builder export-csv` e `import-csv` preservando IDs estáveis e assets -- destravar edição de elencos via Excel/Google Sheets
- [ ] `crates/engine/src/pack_editor.rs` e `app/ui/src/screens/editor-pack/` -- adicionar aplicação/exportação de patches no editor visual -- mesma facilidade na interface gráfica
- [ ] `crates/data-builder/` e `crates/cli/tests/` -- testar round-trip `unpack → build`, `export-csv → import-csv` e aplicação de patch de transferências/regras -- garantir determinismo e integridade

**Acceptance Criteria:**
- Given um `.uaipack` base e um patch contendo transferências, sobe/desce e novas regras, when aplicado via `data-builder patch` ou pelo editor, then um novo `.uaipack` válido é gerado com novo `pack_id` sem alterar o pack base.
- Given um `.uaipack` exportado para CSV, when um jogador tem seu `clube_id` alterado na planilha e reimportado via `import-csv`, then o `.uaipack` gerado passa em `uaifoot pack validate` com o jogador no novo clube.

## Implementation Notes

## Spec Change Log

## Review Triage Log

## Design Notes

Estrutura sugerida de uma pasta/arquivo de patch:
```text
meu-patch/
  patch.ron          # date opcional, transferencias, sobe_desce, bump_season
  regras/            # overrides opcionais de RuleSet (.ron)
  competicoes/       # overrides opcionais de CompetitionDef (.ron)
  clubes/            # clubes novos ou sobrescritos (.json)
  assets/            # escudos/camisas novos ou atualizados (.png)
```

## Verification

**Commands:**
- `cargo test -p data-builder -p uaifoot-cli` -- expected: `pack unpack`, `patch` e round-trip `csv` passam 100%
- `cargo clippy --workspace --all-targets -- -D warnings` -- expected: zero warnings
