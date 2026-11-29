# Reconciliação — "Prancheta — Arquitetura do código em Rust" × PRD/addendum

- **Fonte:** `Docs/Prancheta — Arquitetura do código em Rust.md` (extrato: `extract-arquitetura-rust.md`)
- **Comparado com:** `prd.md`, `addendum.md` (2026-11-29)
- **Decisões deliberadas consideradas (`.memlog.md`):** navegador além de desktop/CLI; UI jogável já no 0.1; pack real distribuído desde o 0.1 (com escudos, técnicos, jogadores, Transfermarkt); marcos 0.x → 1.0.0; seleções no 0.1; demissão no 0.1 só por desempenho; macOS fora (via navegador).

Legenda de severidade: **Alta** (muda escopo/arquitetura ou gera contradição), **Média** (requisito/decisão que se perde), **Baixa** (detalhe).

---

## 1. Lacunas no PRD (capacidades, NFRs, configurações, restrições omitidas)

| # | Sev. | O que a fonte diz | Situação no PRD | Correção sugerida |
| --- | --- | --- | --- | --- |
| P1 | Alta | Configurações globais (`config.toml`): idioma, tema, **velocidade da rodada ao vivo, número de threads, pasta dos saves**; ajustáveis do save incluem **"nível de caos"**; fixas do save: pack, seed, modo, seleção-alvo. | Não existe FR de configurações. FR-1 cita só VAR/interrupção/autosave; "nível de caos" virou questão aberta; número de threads e pasta de saves somem. FR-18 só cita "configurações" como tela faltante. | Criar **FR de Configurações** com os 3 níveis (fixas do save, ajustáveis do save, globais) e dizer o equivalente no navegador (sem pasta de saves; threads = nº de workers ou fixo). Incluir "nível de caos" em FR-1 marcado `[ASSUMPTION]` até ser definido. |
| P2 | Alta | Save com **migração automática v1→v2→v3** e backup do original. | FR-20 exige migração automática, mas §10 diz que compatibilidade entre 0.x **não** é garantida. Contradição interna. | Escolher um: (a) FR-20 vale só a partir do 1.0.0 e saves 0.x são recusados com mensagem clara; ou (b) migração desde o 0.1. Ajustar FR-20 e §10 juntos. |
| P3 | Média | Rodada ao vivo tem **modo Campo** (estilo clássico) além da Narração; front abre o modo campo ao pausar no intervalo/lesão; narração "completa ou só os lances importantes"; trocas por clique além de arrastar. | FR-13 só cita narração de texto; FR-18 cita "layout de partida" sem os dois modos. | Acrescentar a FR-13: modos Narração/Campo, filtro de narração (completa/importantes), substituição por arrastar ou clique no modo campo. |
| P4 | Média | CLI é **jogo completo em terminal** ("tudo que funciona no terminal funciona no app"), além de simulação em massa, calibragem e `pack validate`. | §6 reduz a CLI a "simulação em massa e calibragem". Corte não registrado no memlog. | Confirmar com o usuário; se intencional, registrar como não-objetivo ("CLI é ferramenta de dev, não modo de jogo"); senão, incluir em §6. |
| P5 | Média | Patrocinadores do pack são **"marcas fictícias"**; técnicos fictícios gerados com a seed. | PRD distribui pack "com tudo real" mas não diz nada sobre patrocinadores; FR-32 é omisso. Técnicos reais são decisão deliberada. | Dizer explicitamente em FR-21/FR-32 se patrocinadores continuam fictícios (recomendado — reduz risco de marca sem perder nada de jogo). |
| P6 | Média | Escala: "dezenas de milhares de jogadores", listas com milhares de linhas "sem travar" (rolagem virtual); "dias sem jogo são baratos". | NFR-1 não cobre fluidez de listas grandes nem custo de dias vazios. | Acrescentar a NFR-1: listas de milhares de jogadores roláveis sem travar (≥ 60 fps em hardware de referência) e dia sem jogo com custo desprezível. |
| P7 | Média | Segurança: nenhum conteúdo remoto pela UI, **CSP restritiva**, capabilities mínimas do Tauri 2 (só comandos do jogo e pasta de saves); core sem rede. | NFR-3 fala só em "offline". | Acrescentar NFR de segurança: CSP restritiva em web e desktop, permissões mínimas no Tauri, core sem rede. |
| P8 | Baixa | Deep links para clube, jogador e partida; rotas (`/elenco`, `/partida/:id` etc.). | Ausente. | Acrescentar a FR-18 "toda entidade tem link direto" (vale ainda mais no navegador: URL compartilhável/botão voltar). |
| P9 | Baixa | Aposentados saem do mundo ativo e ficam no histórico (nome, clubes, títulos). Amistosos com renda estimada; marcar e **cancelar**. | FR-24 fala de aposentadoria sem histórico; FR-25 só "marcar amistosos". | Ajustar FR-24/FR-25. |
| P10 | Baixa | §7 do PRD fala em "camisas/escudos/bandeiras **desenhados**" (protótipo), FR-21 distribui **escudos reais**. | Ambiguidade interna. | Dizer se o escudo real substitui o desenhado ou se o desenhado é fallback (útil para FR-23, remoção). |
| P11 | Baixa | Metas de desempenho são "valor inicial, a validar com `criterion`"; sem hardware de referência. | NFR-1 trata como metas firmes. | Marcar como metas iniciais e definir hardware de referência (ex.: CPU 8 threads de 2020+). |

## 2. Decisões técnicas importantes ausentes do addendum

| # | Sev. | Decisão da fonte | Por que importa | Correção sugerida |
| --- | --- | --- | --- | --- |
| A1 | Alta | **Competições declarativas** (`CompetitionDef`, `StageDef = League/Knockout/Playoff/Final`, `EntrySource = Fixed/FromOutcome/CbfRanking/StateQualifiers`, `valid_from/valid_until`), motor único; pack valida ciclos e origem de vagas. | É o que torna FR-9/FR-10 ("formatos vêm do pack") implementável. | Adicionar ao addendum. |
| A2 | Alta | **Regras de determinismo**: proibido iterar `HashMap/HashSet`, sem `thread_rng`, sem float salvo, sem `exp/ln/pow` em estado, reduções paralelas só com inteiros, lints de workspace (`unwrap_used`, `disallowed_types` etc.). | NFR-2 entre Windows, Linux **e WASM** depende exatamente disso (transcendentais de float divergem entre plataformas). | Copiar a lista para o addendum como restrição. |
| A3 | Média | **Texto fora do core**: core emite eventos estruturados (tipo + IDs), UI monta frases do catálogo i18n com variações sorteadas; UI nunca calcula regra. | Define a fronteira core/UI e NFR-7. | Adicionar. |
| A4 | Média | **VAR com `Truth` separada da decisão do árbitro**; partida como máquina de estados pura (`MatchInput`+seed → ticks → `MatchResult`), `intervene` para ordens. | Base de FR-11/12/13. | Adicionar. |
| A5 | Média | Pack: IDs estáveis em texto (`cruzeiro`, `jog-cruzeiro-0007`) convertidos para numéricos; `manifest.ron` com `schema_version` (recusa desconhecida); `SaveHeader { version, pack_id, seed, hash }`; log de `UserCommand` junto do autosave; compactação de histórico na virada de temporada. | FR-23 (remoção) e NFR-8 dependem de IDs estáveis e do log de comandos. | Adicionar. |
| A6 | Média | Estratégia de testes: `proptest` (elenco mínimo, dinheiro conservado, 3/1/0), `insta`, `criterion`, `calibrate` antes de merge, validação de pack em todo commit; CI `fmt`/`clippy -D warnings`/`cargo deny`. | Critérios de pronto dos marcos dependem disso. | Adicionar resumo. |
| A7 | Baixa | Nome "Prancheta" em crates, CLI e extensão `.prancheta`. | PRD adota UaiFoot; addendum não decide renomear. | Decidir: renomear para `uaifoot-*` / `.uaifoot` antes do primeiro código. |

## 3. Conflitos com decisões deliberadas (intencionais — confirmar atualização do doc-fonte)

| # | Decisão deliberada | Texto da fonte em conflito | Ação |
| --- | --- | --- | --- |
| I1 | Navegador como plataforma | Fonte só prevê Tauri desktop + CLI; CI só `ubuntu`/`windows`; e2e só `tauri-driver`. | Intencional, confirmar atualização do doc-fonte. |
| I2 | UI jogável no 0.1 | Fonte: UI só entra no passo 10, depois do MVP (passo 9) só-terminal. | Intencional, confirmar atualização do doc-fonte (reordenar passos 1–11 em marcos 0.x). |
| I3 | Pack real distribuído desde o 0.1 | Fonte: data-builder "não é distribuído junto com dados reais, e o resultado fica fora do Git"; só pack fictício `data/sample/`. | Intencional, confirmar atualização do doc-fonte. |
| I4 | Técnicos reais no pack | Fonte: técnicos fictícios gerados com a seed. | Intencional, confirmar atualização do doc-fonte. |
| I5 | Marcos 0.x → 1.0.0 com seleções no 0.1 | Fonte: ordem 1–11 com "MVP fecha no passo 9". | Intencional, confirmar atualização do doc-fonte. |
| I6 | Editor de packs no 1.0.0 | Fonte só cita "editor do jogo" sem colocá-lo na ordem. | Intencional, confirmar atualização do doc-fonte. |

## 4. Onde a arquitetura-fonte precisa mudar por causa dessas decisões

O addendum já lista WASM, Web Workers/`SharedArrayBuffer` (COOP/COEP), IndexedDB/OPFS, pack como asset estático e ponte de comandos abstraída. Faltam:

1. **`prancheta-engine` assume threads nativas** (`std::thread` próprio, thread de I/O, `crossbeam-channel`, `Arc<WorldSnapshot>`). No `wasm32` não há thread nativa: o engine precisa rodar dentro de um Web Worker, com `postMessage` (DTOs serializados) no lugar de canal + `Arc`. Proposta: separar o engine em "loop puro" (sem threads) + adaptadores nativo e web.
2. **`rayon` no navegador** exige `wasm-bindgen-rayon`, build com atomics (toolchain nightly / `build-std`) e cross-origin isolation. Isso colide com o toolchain fixo estável da fonte. Decidir: build web single-thread no 0.1 (determinismo 1×N já garante resultado igual) e multithread web depois.
3. **`zstd` é binding C** (`zstd-sys`); compilar para `wasm32-unknown-unknown` é frágil. Avaliar alternativa pura em Rust (ex.: `ruzstd` para descompressão, ou trocar por compressão pura Rust) — mudança de formato do save que precisa ser decidida antes do 0.1.
4. **Gravação atômica (temp + rename) e `directories`** não existem no IndexedDB: definir a garantia equivalente (transação única por save) e pedir armazenamento persistente (`navigator.storage.persist()`) — sem isso o navegador pode **apagar saves** por cota. Hoje FR-20 não cobre esse risco: incluir em FR-20/§8.
5. **Ponte de tipos**: a fonte escolhe `tauri-specta` (só Tauri). Com web, gerar tipos que sirvam aos dois transportes (`specta` puro ou `ts-rs`, que a fonte já cita como alternativa) atrás da mesma interface de comandos.
6. **CI e testes**: acrescentar build `wasm32`, hash de determinismo executado no WASM (comparado com Linux/Windows, como pede NFR-2) e e2e web (ex.: Playwright) além de `tauri-driver`.
7. **Relatório de erro** (zip com autosave + logs): no navegador vira download gerado no cliente; `tracing` precisa de subscriber web. Ajustar NFR-8.
8. **Pack real no build**: a fonte põe `data/generated` no `.gitignore` e o data-builder fora do pipeline. Com pack distribuído, o release precisa de passo de CI/release que roda (ou consome artefato do) data-builder, aplica a lista de exclusão (FR-23) e empacota no `.msi`/`.AppImage` e no site. O formato do pack também precisa ganhar **imagens (escudos)**, que a fonte não prevê (só `.ron`/`.json`), e um campo de fonte por dado (FR-22).
9. **Segurança web**: CSP do site precisa conviver com COOP/COEP e WASM (`wasm-unsafe-eval`); a fonte só define CSP/capabilities do Tauri.
10. **Memória**: meta de ≤ 1 GB é próxima do limite prático de memória de WASM em abas; registrar meta específica do navegador junto da `[ASSUMPTION]` de NFR-1.
