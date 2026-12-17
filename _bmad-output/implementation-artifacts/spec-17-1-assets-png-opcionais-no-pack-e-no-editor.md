---
title: "Story 17.1: Assets PNG opcionais (escudos e camisas) no pack e no editor"
type: 'feature'
created: '2026-12-01'
status: 'in-progress'
route: 'dispatch'
review_loop_iteration: 0
context:
  - '{project-root}/_bmad-output/implementation-artifacts/epic-17-context.md'
---

<frozen-after-approval reason="human-owned intent — do not modify unless human renegotiates">

## Intent

**Problem:** Packs comunitários e bases importadas do Brasfoot trazem escudos e camisas em PNG, mas sem suporte validado em `assets/` e sem edição visual no editor o usuário fica restrito a cores em hex.

**Approach:** Suportar assets PNG opcionais em `crates/pack` (`assets/escudos/<id>.png`, `assets/escudos-mini/<id>.png`, `assets/camisas/<id>-<1|2|3>.png`) com fallback procedural quando ausentes, e adicionar upload, substituição, remoção e pré-visualização desses PNGs na aba de clubes do editor (`screens/editor-pack/`).

## Boundaries & Constraints

**Always:** Validar assinatura PNG (`\x89PNG\r\n\x1a\n`), slug e existência do clube/seleção referenciado em `crates/pack/src/validate.rs`; respeitar `MAX_UNPACKED_BYTES` (256 MiB); manter 100% de compatibilidade com packs sem `assets/` (fallback procedural por `cores` e `uniformes`); expor assets ao frontend via `GameClient.pack` sem tocar o disco diretamente na UI.

**Never:** Aceitar arquivos não-PNG ou referências órfãs em `assets/`; exigir PNGs como obrigatórios em packs abertos; quebrar `pack_id` determinístico (`blake3` cobre os bytes de `assets/`).

## I/O & Edge-Case Matrix

| Scenario | Input / State | Expected Output / Behavior | Error Handling |
|----------|--------------|---------------------------|----------------|
| Pack com escudos e camisas PNG válidos | `assets/escudos/<id>.png`, `assets/camisas/<id>-1..3.png` | `uaifoot-pack` valida, empacota e expõe via `Pack::{escudo, escudo_mini, camisa}`; UI renderiza PNG | N/A |
| Clube sem PNG no pack | Apenas `cores` e `uniformes` em hex | `Pack::escudo` retorna `None`; `ClubCrest`/`KitSvg` renderizam fallback procedural | N/A |
| Arquivo corrompido ou formato não-PNG | Bytes sem assinatura PNG em `assets/` | Rejeitado em `validate.rs` e no upload do editor antes de alterar a sessão | `PackError::InvalidRecord` + `ToastBanner` |
| PNG apontando para clube inexistente | `assets/escudos/clube-x.png` sem `clubes/clube-x.json` nem `selecoes/clube-x.json` | Rejeitado em `check_references` | `PackError::UnknownReference` |
| Camisa com índice fora de `1..=3` | `assets/camisas/clube-4.png` | Rejeitado em `parse_asset` | `PackError::InvalidPath` |

</frozen-after-approval>

## Code Map

- `crates/pack/src/{validate.rs, loader.rs}` -- validação de `assets/{escudos,escudos-mini,camisas}/*.png` e helpers `Pack::{escudo, escudo_mini, camisa}` *(já implementado)*
- `crates/pack/tests/pack.rs` -- teste `optional_png_assets_are_validated_and_exposed` *(já implementado)*
- `crates/engine/src/pack_editor.rs` -- comandos `set_asset` e `remove_asset` na sessão do editor
- `app/ui/src/components/{ClubCrest.tsx, KitSvg.tsx}` -- renderização de PNG do pack com fallback procedural
- `app/ui/src/screens/editor-pack/` -- painel de upload/remoção e pré-visualização de escudo, mini-escudo e camisas 1–3

## Tasks & Acceptance

**Execution:**
- [x] `crates/pack/src/{validate.rs, loader.rs}` -- validar e expor `assets/escudos/<id>.png`, `assets/escudos-mini/<id>.png` e `assets/camisas/<id>-<1|2|3>.png` -- base determinística no formato `.uaipack`
- [x] `crates/pack/tests/pack.rs` -- adicionar teste cobrindo PNG válido, PNG inválido, referência desconhecida e número de camisa inválido -- garantir contrato do formato
- [x] `crates/engine/src/pack_editor.rs` -- adicionar comandos de definir/remover asset PNG na sessão do editor com validação imediata -- permitir edição segura
- [x] `app/ui/src/components/{ClubCrest.tsx, KitSvg.tsx}` e `app/ui/src/screens/editor-pack/` -- exibir PNGs do pack com fallback procedural e controles de upload/remoção no editor -- entregar experiência visual completa

**Acceptance Criteria:**
- Given um `.uaipack` com PNGs em `assets/escudos/` e `assets/camisas/`, when carregado pelo engine e exibido na UI, then escudos e camisas 1–3 são validados e renderizados corretamente, com fallback procedural para clubes sem PNG.
- Given o editor aberto em um clube, when o usuário envia ou remove um PNG de escudo/camisa, then a pré-visualização atualiza imediatamente e arquivos inválidos são recusados com erro claro em português.

## Implementation Notes

- Parte de `crates/pack` (validação em `validate.rs`, helpers em `loader.rs` e teste `optional_png_assets_are_validated_and_exposed` em `crates/pack/tests/pack.rs`) concluída em 2026-12-01. Pendente a camada de engine (`pack_editor.rs`) e UI (`ClubCrest`/`KitSvg` + `screens/editor-pack/`).
- O `app/` saiu em 16/12/2026; a UI é o `game/` (Bevy). Já feito antes (frentes O, 0d e FU2): o jogo desenha o escudo PNG do pack em todo lugar que mostra escudo (`ui::crest`, com o escudo pelas cores quando falta) e as camisas na ficha do clube, lidos sob demanda (`game/src/imagens.rs`).
- Fechamento (frente FE, 17/12/2026): `PackEdit::Imagem { clube, tipo: ImagemPack, png }` no motor põe ou tira escudo, mini-escudo e camisas 1 a 3, recusando sem mudar nada o que não é PNG, o maior que `MAX_IMAGEM_BYTES` (1 MB), a camisa fora de 1..=3 e o clube inexistente; `PackEditor::imagem` dá os bytes para a prévia. No editor do `game/`, a seção "Escudo e camisas (PNG)" do clube mostra a prévia de cada imagem com "Trocar…" (diálogo nativo no desktop, seletor de arquivo na web) e "Remover". Testes: `pack_editor::tests::imagens_do_clube_entram_e_saem_validadas` (motor) e a jornada `jornadas::fe::editor_troca_escudo_exporta_e_vira_jogo` (pelos botões, até a 1a partida com o PNG no jogo).

## Spec Change Log

## Review Triage Log

## Design Notes

Convenção de caminhos em `.uaipack`:
- `assets/escudos/<id>.png` (recomendado 60×60 ou 128×128 PNG RGBA)
- `assets/escudos-mini/<id>.png` (opcional, 18×18 PNG RGBA)
- `assets/camisas/<id>-1.png`, `<id>-2.png`, `<id>-3.png` (uniformes 1, 2 e 3)

## Verification

**Commands:**
- `cargo test -p uaifoot-pack -- optional_png_assets` -- expected: validação e acesso aos PNGs passam 100%
- `pnpm --filter @uaifoot/ui test` -- expected: fallback procedural e upload/remoção no editor passam
