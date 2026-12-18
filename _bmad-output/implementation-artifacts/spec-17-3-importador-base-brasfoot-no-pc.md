---
title: "Story 17.3: Importador da base do Brasfoot integrado no PC (Tauri)"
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

**Problem:** Jogadores no PC já possuem pastas completas do Brasfoot com clubes, elencos, ligas, escudos e camisas; exigir linha de comando para convertê-las impede a adoção pelo público geral.

**Approach:** Reaproveitar o leitor nativo em Rust puro de `.ban`/`.cfg`/`.ces` e PNGs (já implementado no `data-builder`) dentro do host desktop (Tauri), oferecendo um fluxo guiado "Importar do Brasfoot → Base de dados" no Editor e em Novo jogo com seleção de pasta nativa, filtro de países, opção de assets PNG e barra de progresso sem travar a UI.

## Boundaries & Constraints

**Always:** Ler a pasta do Brasfoot estritamente em modo **somente leitura**; executar toda a conversão em Rust puro (sem JVM) fora da thread de UI (`io_thread` / worker desktop) reportando progresso em `ProgressModal`; ignorar arquivos `.ban` corrompidos isolados exibindo a contagem no resumo final; validar o `.uaipack` resultante com `uaifoot-pack::build` antes de registrá-lo no repositório local de packs; respeitar AD-1 (`tests/architecture_lints.rs`), zero `unsafe`/`unwrap`/`expect`/`panic`/`HashMap`.

**Never:** Modificar, apagar ou gravar qualquer arquivo dentro da pasta do Brasfoot; tentar ler caminhos locais no build web (no navegador a opção de pasta fica oculta ou orienta importar `.uaipack`); exceder `MAX_UNPACKED_BYTES` (256 MiB) sem aviso claro (oferecendo omitir mini-escudos ou filtrar países).

## I/O & Edge-Case Matrix

| Scenario | Input / State | Expected Output / Behavior | Error Handling |
|----------|--------------|---------------------------|----------------|
| Importar Brasil de pasta Brasfoot válida | Pasta com `teams/`, `conf_ligas_nacionais/`, `conf_estadual/` + filtro `BRA` | Gera `.uaipack` validado (~25 MB) com escudos e camisas e abre no Editor ou Novo jogo | N/A |
| Importar base mundial completa | Todos os 224 países (~8.396 clubes) | Aplica `--no-mini-escudos` automaticamente quando necessário para ficar abaixo de 256 MiB | Aviso claro se exceder teto |
| Pasta sem `teams/` ou vazia | Diretório inválido selecionado | Recusa antes de iniciar conversão, explicando quais subpastas são esperadas | `ToastBanner` em `pt-BR` |
| `.ban` corrompido isolado (ex.: `forge_can.ban`) | 1 arquivo inválido entre milhares válidos | Continua importação dos demais e mostra aviso "1 arquivo ignorado" no resumo | Log em `tracing` + contagem no resumo |
| Cancelar durante importação | Usuário clica em Cancelar no `ProgressModal` | Interrompe tarefa em background e não deixa arquivo parcial no repositório | Limpa arquivo temporário |

</frozen-after-approval>

## Code Map

- `crates/data-builder/src/{java_ser.rs, brasfoot.rs, convert.rs, main.rs}` -- leitor Java Serialization v5, carregador Brasfoot e conversor determinístico para `.uaipack` *(já implementado e validado com 8.396 clubes)*
- `app/src-tauri/src/{commands.rs, io_thread.rs}` -- comando Tauri `import_brasfoot_database` com diálogo nativo de seleção de pasta e eventos de progresso
- `app/ui/src/client/{GameClient.ts, TauriClient.ts, WorkerClient.ts}` -- capability `brasfootImport` (disponível no desktop, `false` na web)
- `app/ui/src/screens/editor-pack/` e `app/ui/src/screens/novo-jogo/` -- modal/assistente "Importar do Brasfoot → Base de dados"

## Tasks & Acceptance

**Execution:**
- [x] `crates/data-builder/src/{java_ser.rs, brasfoot.rs, convert.rs, main.rs}` -- implementar leitor `.ban`/`.cfg`/`.ces`/PNGs em Rust puro e conversor determinístico validado por `uaifoot-pack::build` -- motor de importação testado contra base real (830 clubes BRA e 8.396 clubes mundiais)
- [ ] `app/src-tauri/src/` -- expor inspeção de pasta (`inspect_brasfoot_dir`) e importação assíncrona com progresso e cancelamento no host desktop -- integrar sem travar a UI
- [ ] `app/ui/src/screens/editor-pack/` e `screens/novo-jogo/` -- criar assistente de importação (selecionar pasta, escolher países, marcar escudos/camisas, exibir resumo final e abrir direto no Editor ou Novo jogo) -- usabilidade zero-CLI no PC
- [ ] `app/src-tauri/` e `app/ui/src/__tests__/` -- testar importação válida, pasta inválida, arquivo `.ban` corrompido e ocultação da opção no build web -- garantir confiabilidade

**Acceptance Criteria:**
- Given o app desktop (Tauri) e uma pasta válida do Brasfoot, when o usuário escolhe "Importar do Brasfoot → Base de dados", seleciona os países desejados e confirma, then o app gera um `.uaipack` validado com clubes, elencos, competições, escudos e camisas e o disponibiliza imediatamente no Editor e em Novo jogo.
- Given a pasta original do Brasfoot, when a importação termina ou é cancelada, then nenhum arquivo da pasta original foi modificado.

## Implementation Notes

- Motor CLI em `crates/data-builder` (`java_ser.rs`, `brasfoot.rs`, `convert.rs`, `main.rs`) implementado e validado em 2026-12-01 contra base real (`/home/sawcunha/Downloads/AP`):
  - `brasfoot-bra.uaipack`: 830 clubes, 682 estádios, 45 seleções, 4 competições, 27.181 jogadores, 830 escudos, 829 mini-escudos, 1.058 camisas (~25 MB).
  - `brasfoot-full.uaipack`: 8.396 clubes, 6.452 estádios, 224 seleções, 518 competições, 290.123 jogadores, 8.262 escudos, 7.490 camisas (~228 MB).
- Pendente a integração com o host Tauri (`app/src-tauri`) e UI do assistente.
- O `app/` saiu em 16/12/2026; o host desktop é o `game/` (Bevy). Pelo AD-29 o `game/` não depende do `data-builder`: chama o binário que vai ao lado do executável (AD-13, frente RL).
- Já feito antes (frentes O, W, E9 e E9b): "Importar do Brasfoot" no Editor de packs (desktop; na web some e o `.uaipack` entra por "Importar"), pasta digitável (aceita aspas, `~/` e a pasta de cima da base), recusa antes de rodar a pasta sem `teams/`, conversão numa thread com a etapa à vista (3 etapas, barra e segundos) e Cancelar (mata o importador, apaga o temporário, nada se instala), arquivos ignorados contados no resumo, pack validado e instalado em streaming, e na hora em Novo jogo e no Editor. Teste: `career::side_tests::brasfoot_importado_e_editado_vira_jogo` (pasta só lida, Cancelar, pasta errada).
- Fechamento (frente FE, 17/12/2026): o filtro de países passa de "Brasil ou todos" para os códigos digitados (`BRA`, `BRA,ARG`; vazio = todos; padrão `BRA`), e a opção "Com/Sem escudos e camisas" (`--no-assets`). Testes: `career::tests::opcoes_do_importador_do_brasfoot` e, no teste acima, a importação só de `SMR` sem imagens (2 clubes, nenhum `assets/`).
- Fora: barra de progresso por registro (o `data-builder` só avisa o fim da leitura; a barra anda por etapa) e o aviso automático de omitir mini-escudos acima de 256 MiB (o pack de todos os países com imagens tem ~370 MB e cabe no teto do pack, hoje 1 GiB em `MAX_UNPACKED_BYTES`).

## Spec Change Log

## Review Triage Log

## Design Notes

Para manter o grafo AD-1 fechado, o host Tauri (`app/src-tauri`) pode chamar o binário/módulo importador sem introduzir novas arestas em `crates/{core,pack,save,engine}`, mantendo o motor 100% agnóstico a formatos externos.

## Verification

**Commands:**
- `cargo run --release -p data-builder -- inspect --input /caminho/para/brasfoot` -- expected: lista contagens de `.ban`, `.cfg`, `.ces` e PNGs sem erro
- `cargo run --release -p data-builder -- brasfoot --input /caminho/para/brasfoot --countries BRA --output data/generated/brasfoot-bra.uaipack` -- expected: gera `.uaipack` válido com `pack_id` determinístico
- `cargo test -p uaifoot-cli --test architecture_lints` -- expected: 10/10 portões de arquitetura verdes
