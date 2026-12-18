# Plano: desempenho com o pack brasfoot-full-assets (branch `perf/pack-full`, a partir de `feat/ui-bevy`)

## Antes de começar
- Resolver as mudanças já preparadas em `feat/ui-bevy` (pack, engine, game, data-builder): commitar ou guardar antes de criar a branch.
- Fixar a linha de base: rodar as sondas do scratchpad (`probe`, `sim/probe` stages, game instrumentado) e guardar os números.
- Meta: temporada do Brasil ≤ 30 s, 8 países e mundo inteiro bem abaixo de hoje, dia ≤ 0,1 s, pico de RAM ≤ 2 GiB no PC e ≤ 2 GB na web.
- Para todo desenvolvimento utilize as seguintes skills:
    * /rust-best-practices
    * /rust-testing
    * /rust-async-patterns
    * /bevy-ecs
- Dispare subagentes para o desenvolvimento.

## Fase 1: correções baratas e sem efeito no determinismo (subagentes em paralelo, uma worktree por item)
- A. Patrocínio: mapa de origem para clube montado uma vez por dia e passado a `competicoes_do_clube` (patrocinio.rs:361).
- B. `regras()` de finanças, mercado, estádio e patrocínio devolvendo `&Regras*` em vez de `.clone()`.
- C. Seleções: índice `(nação, setor)` em `candidatos`/`substituto`; `AposentarJogador` acha o clube pelo contrato.
- D. Host: `offers()` passa pelo cache `lembrar`; `must_choose_offer` e o botão da barra com consulta barata; contratos indexados por empregador em `vagas_abertas`.
- E. Host: Partidas com 1 consulta de calendário em vez de 25; Clubes com `clubs()` 1x e paginação; poda do cache de escudos respeitando o limite.
- Cada item: teste que compara o resultado antigo com o novo, `./scripts/gates.sh`, merge `--no-ff` e medição de novo.

## Fase 2: índices, cache e memória
- F. `IndicesDoMundo` derivado (divisão do clube, competições do clube, clube e técnico do usuário), com `#[serde(skip)]`, fora do hash, refeito na carga, na virada e quando muda contrato.
- G. Agenda da temporada em cache; `AberturaDeLigas` só abre fases pendentes; `ordenar` topológico O(F+E) (acelera também a validação).
- H. Mercado da IA: alvos ordenados uma vez e agrupados por posição; busca binária por faixa de força; `exigencia` só nos primeiros candidatos.
- I. Pack: validar uma vez por `pack_id`; `Pack` carregado repassado ao `new_game`; sem cópia de assets; `archive::read` emprestado; `Wizard` sem os 372 MB.
- J. Avanço do dia, autosave e `load_pack` fora da thread principal no desktop; remover a cópia viva `log.base`; `WinitSettings::desktop_app` fora do Ao vivo.
- K. Paralelizar com `par_map_sorted` o que é por clube e serial (finanças do mês, orçamentos, patrocínio, ranking de técnicos).

## Fase 3: decisões aprovadas
- L (11). Mundo "não visto": mercado, patrocínio e treino semanais para clubes fora do país e das competições do usuário, escolhendo o dia por `hash(clube) % 7`; as partidas continuam diárias.
- M (12). Treino e recuperação aplicados em lote por clube; sobe `FORMAT_VERSION` uma vez e regenera os saves dourados.
- N (13). Web com teto de 2 GB: ajustar o limite de memória do wasm e o texto de `Docs/pendencias.md`; validar o pack full no navegador.

## Fechamento
- Medir de novo com as mesmas sondas e gravar a comparação antes e depois em `Docs/pendencias.md`.
- `graphify update .`, gates verdes, PR de `perf/pack-full` para `feat/ui-bevy`.
