---
title: "Story 9.4: Escudos reais com fallback"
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

**Problem:** Clubes brasileiros ficam imediatamente reconhecíveis com seus escudos no pack, mas nem todo clube possui arte gráfica livre disponível e escudos binários não devem inflar ou acoplar os arquivos de save (`.uaifoot`).

**Approach:** Implementar `crates/data-builder/src/crests.rs` (pós-decisão da questão aberta) para empacotar `assets/escudos/<slug>.png` no `.uaipack` com `source` registrada, caindo deterministicamente para `Escudo::Gerado { cores, padrao }` nos demais clubes e mantendo o save sem imagens binárias.

## Boundaries & Constraints

**Always:**
- Gravar escudos reais em `assets/escudos/<slug>.png` dentro do `.uaipack` em ordem lexicográfica, registrando `source` e licença de cada imagem.
- Emitir `Escudo::Gerado { cores, padrao }` derivado das cores e do padrão do uniforme do clube sempre que não houver PNG disponível.
- Manter o `.uaifoot` livre de bytes de escudo: o save armazena apenas dados leves do mundo (`pack_id` / slug / cores), e `crates/engine` resolve `Escudo::Pack { pack_id, slug } | Gerado { cores, padrao }`.
- Permanecer bloqueada para implementação final até a decisão da questão em aberto sobre a fonte de escudos.

**Never:**
- Gravar PNGs, URLs externas ou blobs binários de escudo dentro de `World`, `SimState` ou arquivos `.uaifoot`.
- Incluir imagens sem registro explícito de fonte ou de sites não permitidos.
- Quebrar renderização na UI (`ClubCrest.tsx`) quando o `.uaipack` original não estiver carregado (fallback automático para `Gerado`).


**Decision (Escudos reais):** Coletar apenas escudos sob licença livre ou domínio público do Wikimedia Commons convertidos para PNG `128×128` com fonte registrada, usando `Escudo::Gerado` nos demais clubes.

## I/O & Edge-Case Matrix

| Scenario | Input / State | Expected Output / Behavior | Error Handling |
|----------|--------------|---------------------------|----------------|
| Clube com escudo válido | Fonte definida + imagem disponível para `<slug>` | Grava `assets/escudos/<slug>.png` no `.uaipack` e DTO emite `Escudo::Pack { pack_id, slug }` | N/A |
| Clube sem escudo ou pack ausente | Sem PNG no `.uaipack` ou save aberto sem pack | DTO e `ClubCrest.tsx` usam `Escudo::Gerado { cores, padrao }` | N/A |
| Imagem corrompida ou inválida | Arquivo não decodifica como PNG válido | Ignora ativo inválido, registra aviso no relatório e aplica fallback `Escudo::Gerado` | Erro logado sem abortar build se política permitir |

</frozen-after-approval>


## Code Map

- `crates/data-builder/src/crests.rs` -- leitura/conversão de escudos segundo a política escolhida, registro de `source` e empacotamento em `assets/escudos/<slug>.png`
- `crates/pack/src/{schema.rs, loader.rs, writer.rs}` -- inclusão determinística de `assets/escudos/<slug>.png` e verificação de existência na carga do pack
- `crates/engine/src/dto.rs` -- resolução do DTO `Escudo::Pack { pack_id, slug } | Gerado { cores, padrao }` sem leitura direta na UI
- `app/ui/src/components/ClubCrest.tsx` -- renderização do PNG via protocolo/asset do host ou SVG gerado por `cores` e `padrao`

## Tasks & Acceptance

**Execution:**
- [ ] `crates/data-builder/src/crests.rs` -- implementar pipeline de escudos conforme decisão da Open Question, gravando `assets/escudos/<slug>.png` com `source` registrada -- padronizar ativos no `.uaipack`
- [ ] `crates/pack/src/{writer.rs, loader.rs}` -- garantir inclusão lexicográfica de `assets/escudos/<slug>.png` e carregamento seguro sem acoplar `World` -- preservar determinismo e saves enxutos
- [ ] `crates/engine/src/dto.rs` & `app/ui/src/components/ClubCrest.tsx` -- expor `Escudo::Pack | Gerado` com fallback automático quando ativo faltar -- garantir exibição consistente no desktop e navegador
- [ ] `crates/data-builder/tests/crests_fallback.rs` & `crates/save/tests/` -- testar geração de `assets/escudos/<slug>.png`, fallback por cores/uniforme e ausência de escudos no `.uaifoot` -- validar requisitos de save e visual

**Acceptance Criteria:**
- Given a fonte de escudos decidida na Open Question, when `data-builder build` roda, then grava `assets/escudos/<slug>.png` dentro do `.uaipack` com `source` registrada.
- Given um clube sem escudo no pack (ou carregamento sem ativo), when renderizado pela engine/UI, then recebe o escudo gerado a partir das cores e do padrão do uniforme.
- Given um jogo salvo em `.uaifoot`, when inspecionado o payload serializado, then nenhum PNG ou dado binário de escudo está presente no save.

## Implementation Notes

## Spec Change Log

## Review Triage Log

## Design Notes

O motor nunca persiste bytes de imagem em `Club`: o `pack_id` e `slug` permitem à camada de engine consultar o loader de assets ativo em memória e rebaixar transparentemente para `Escudo::Gerado` caso o arquivo não exista.

```rust
#[derive(Debug, Clone, Serialize, Deserialize, specta::Type)]
pub enum EscudoDto {
    Pack { pack_id: String, slug: String },
    Gerado { cores: [String; 2], padrao: KitPattern },
}
```

## Verification

**Commands:**
- `cargo test -p data-builder crests` -- expected: gravação de PNGs em `assets/escudos/<slug>.png` com `source` e fallback `Gerado` aprovados
- `cargo test -p uaifoot-save` -- expected: saves `.uaifoot` não contêm payloads de imagem e reabrem sem erro
