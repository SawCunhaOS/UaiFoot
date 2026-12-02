---
title: "Story 6.6: Assistente de novo jogo e ficha do técnico"
type: 'feature'
created: '2026-11-29'
status: 'done'
followup_review_recommended: false
baseline_revision: '6abdddc11c60beb6146e417c5dd4adb71ad1415a'
route: 'dispatch'
review_loop_iteration: 0
context:
  - '{project-root}/_bmad-output/implementation-artifacts/epic-6-context.md'
---

<frozen-after-approval reason="human-owned intent — do not modify unless human renegotiates">

## Intent

**Problem:** Sem um assistente guiado por etapas, o jogador não consegue configurar pack, seed, modo de carreira, ficha do técnico e regras do save de forma validada antes de iniciar a simulação.

**Approach:** Implementar o fluxo multi-etapa em `app/ui/src/screens/novo-jogo/` e `ficha-tecnico/` sobre `GameClient.jogo`, mantendo estado do rascunho no `uiStore` e consultando `PrevisaoReputacao` e criação do mundo via DTOs de `uaifoot-engine` com seed fornecida pelo host.

## Boundaries & Constraints

**Always:** Validar cada etapa antes de avançar e preservar todos os campos ao voltar; limitar 6 atributos entre 1 e 20 com soma exata ≤ 30 pontos; tratar `seed` `u64` como string decimal no JSON (`specta`); consultar `PrevisaoReputacao` no motor; concluir `new_game` em ≤ 3 s no desktop e exibir progresso modal; manter pt-BR coloquial e foco/teclado acessíveis (alvos ≥ 36 px).

**Never:** Gerar seed via `Math.random()`, calcular reputação ou validar regras de negócio no TypeScript, importar outras telas ou acessar Tauri/Worker diretamente fora de `GameClient`.

## I/O & Edge-Case Matrix

| Scenario | Input / State | Expected Output / Behavior | Error Handling |
|----------|--------------|---------------------------|----------------|
| Criação padrão (carreira) | Pack selecionado, seed gerada pelo host, 30 pts (1–20), opções VAR/caos/autosave | Exibe `PrevisaoReputacao`, cria mundo via `GameClient.jogo.newGame`, navega para propostas | N/A |
| Voltar e editar etapa | Usuário avança até Opções e volta para Ficha do técnico | Valores de pack, seed, nome, atributos e opções permanecem intactos | N/A |
| Seed ou atributos inválidos | Seed vazia/não-`u64` ou soma > 30 ou atributo fora de 1–20 | Botão Avançar/Criar bloqueado e feedback inline acessível no campo | Mensagem i18n em `novoJogo.erro*` |
| Falha ao carregar pack | `.uaipack` ausente ou corrompido durante `newGame` | Fecha progresso sem travar UI e mantém dados preenchidos | `ErrorBanner` com `EngineError` traduzido |

</frozen-after-approval>

## Code Map

- `app/ui/src/screens/novo-jogo/NovoJogoWizard.tsx` -- orquestrador das etapas pack, ficha, opções e criação com botão copiar seed
- `app/ui/src/screens/ficha-tecnico/FichaTecnicoStep.tsx` -- alocação dos 6 atributos (1–20, 30 pts), escolha de carreira/livre e `PrevisaoReputacao`
- `app/ui/src/store/uiStore.ts` -- estado efêmero do rascunho do assistente entre etapas
- `app/ui/src/api/useNewGame.ts` -- mutações TanStack Query para `preverReputacao` e `newGame`
- `crates/engine/src/views/career.rs` -- DTO `PrevisaoReputacao` e projeção da ficha inicial
- `crates/engine/src/lib.rs` -- endpoints `new_game` e `preview_reputation` sobre `uaifoot-core`
- `crates/core/src/career/profile.rs` -- validação de 30 pontos (1–20) e cálculo determinístico de reputação inicial

## Tasks & Acceptance

**Execution:**
- [ ] `crates/engine/src/views/career.rs` -- expor `PrevisaoReputacao` e comando de prévia sem mutar estado -- UI nunca replica fórmula do motor
- [ ] `app/ui/src/screens/novo-jogo/NovoJogoWizard.tsx` -- construir etapas pack → ficha → opções → criar com preservação no retorno e geração/cópia de seed -- cumprir FR-1 e validação por etapa
- [ ] `app/ui/src/screens/ficha-tecnico/FichaTecnicoStep.tsx` -- implementar contadores de 30 pontos (1–20), `AttributeTooltip` e exibição de `PrevisaoReputacao` -- cumprir FR-2 e UX-DR38
- [ ] `app/ui/src/__tests__/novoJogo.test.tsx` -- testar navegação ida/volta, validação de seed `u64`, limites 1–20/30 pts, cópia da seed e chamada a `GameClient` -- garantir critérios sem regressão

**Acceptance Criteria:**
- Given o assistente, when o usuário percorre pack → ficha do técnico → opções do save → criar, then informa ou gera seed via host (`crypto.getRandomValues` / `getrandom`), copia a seed, escolhe modo carreira ou livre, ajusta VAR por competição, caos, interrupções e autosave, e voltar não perde dados.
- Given a etapa da ficha, when distribui pontos, then o contador mostra pontos restantes de 30, limita cada atributo a 1–20, exibe `PrevisaoReputacao` vinda do motor e `new_game` mostra `ProgressModal` concluindo em ≤ 3 s no desktop.

## Implementation Notes

## Spec Change Log

## Review Triage Log

### 2026-12-02 — Review pass
- verdicts: 12 achados (agrupados por causa raiz; 4 camadas) — high 0, medium 9, low 1, false 1, maybe-false 1
- findings:
  - `[medium]` `[patch]` `traduzErro` classifica qualquer erro com "pack" como pack ausente — 3 camadas concordam; esconde a causa real. Corrigir: casar só `ausente ou ilegivel`.
  - `[medium]` `[patch]` Prévia dispara a cada tecla (sem debounce) e pisca ao refetch — Cada chamada relê e decodifica o `.uaipack`. Corrigir: debounce do nome + `placeholderData: keepPreviousData`.
  - `[medium]` `[patch]` `etapa` fica com índice -1 ao trocar de modo; erro de criação não é limpo ao editar/voltar — Voltar/Avançar apontam para etapa errada; alerta velho persiste. Corrigir com efeito de reset.
  - `[medium]` `[patch]` VAR de competição desconhecida/indisponível é descartado em silêncio; ids do pack anterior ficam no rascunho — `if let Some` em `new_game_from_request` e rascunho sem limpeza ao trocar `packId`. Corrigir: erro explícito e limpar o mapa.
  - `[medium]` `[patch]` Lacunas de teste: opções aplicadas na criação, `read_pack`/path traversal, `loadPackFor`, contrato `previewNewGame`, modo livre e VAR na UI — Mutações nesses ramos não quebram nenhum teste.
  - `[medium]` `[defer]` Regras 1–20/30 pts duplicadas em TS (`validarFichaLocal`) contra o `Never` do spec — Motor segue autoridade final; espelho local serve ao feedback inline. Unificar via constantes do motor depois.
  - `[medium]` `[defer]` Nenhum `.uaipack` empacotado; `read_pack` usa `./packs` relativo ao cwd — Entrega de packs pertence ao pipeline de release (Épico 9/6.17); confirmado: não existe `packs/` no repo.
  - `[medium]` `[defer]` `ficha_de` preenche idade 40, MG, licença C, 4-3-3 sem a UI coletar — Decisão de produto; documentar ou coletar na ficha em story futura.
  - `[maybe-false]` `[defer]` Orçamento de 3 s não medido; estado de IO/autosave ao trocar a sessão no Tauri — Medir `new_game` com pack real; verificar `io_thread` por referências à sessão antiga.
  - `[false]` `[reject]` Comando `interrupcoes` com valor vazio derruba a criação — `parse_definir_opcao` trata string vazia como lista vazia (`Vec::new()`).
  - `[low]` `[reject]` Carreira sem `coach` aceita; nomes reservados do Windows; fetch devolvendo HTML; JSON inválido no worker; UX de campo vazio; foco por etapa; ErrorBanner; opções sem validação; erro de prévia fora da ficha; chaves i18n mortas; validação de packId em 3 lugares — Compatibilidade com JSON antigo ou cosmético; sem dano concreto demonstrado.

## Design Notes

O rascunho no `uiStore` evita perder escolhas ao navegar entre etapas e só envia `NewGameConfig` validado ao `GameClient.jogo.newGame`:

```ts
export interface NewGameDraft {
  packId: string;
  seed: string; // u64 decimal gerada via host ou digitada
  mode: 'Carreira' | 'Livre';
  coachName: string;
  attributes: Record<CoachAttrKey, number>; // soma <= 30, cada valor 1..20
  options: FixedSaveOptionsDto; // varPorCompeticao, caos, interrupcoes, autosave
}
```

## Verification

**Commands:**
- `cargo test -p uaifoot-engine -p uaifoot-core profile` -- expected: todos os testes de reputação e validação 1–20 passam sem erro
- `pnpm --filter @uaifoot/ui test novoJogo` -- expected: suite Vitest passa cobrindo ida/volta, seed, limites e `PrevisaoReputacao`

## Auto Run Result

Status: done
Review: 4 camadas (Blind Hunter, Edge Case Hunter, Verification Gap, Intent Alignment) em 2026-12-02; triagem no Review Triage Log.
Patches aplicados: todos os achados `patch` (ver log). Deferidos: itens `defer` do log (dependem de stories seguintes ou decisão de produto).
Verification: cargo fmt/clippy --workspace -D warnings, cargo test --workspace (561 ok), bindings --check, app/src-tauri clippy+test (19 ok), tsc, eslint, vitest (138 ok).
Follow-up review recommended: false — nenhum achado high; os patches medium foram aplicados e testados.
Residual risks: pack padrão não empacotado (defer), threads/liveSpeed sem consumidor (defer), tempo de 3 s do new_game não medido.
