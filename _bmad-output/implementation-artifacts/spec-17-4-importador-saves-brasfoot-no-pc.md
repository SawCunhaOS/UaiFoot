---
title: "Story 17.4: Importador de saves do Brasfoot no PC (Tauri)"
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

**Problem:** Jogadores que já têm carreiras avançadas no Brasfoot (com transferências feitas, acessos/rebaixamentos e clubes evoluídos) querem continuar esse mundo no UaiFoot sem recomeçar do zero.

**Approach:** Estender o leitor Java Object Serialization v5 (`java_ser.rs`) para decodificar `sav/<nome>.info` (`est.InfoArquivoSalvoType`) e `sav/<nome>.sb19` (`best.f`), convertendo o retrato da carreira (ano atual, divisões atualizadas, elencos pós-mercado, clube do técnico humano e assets PNG da pasta do Brasfoot) em um `.uaipack` de snapshot + um save `.uaifoot` inicial no comando do clube, integrado ao app PC (Tauri).

## Boundaries & Constraints

**Always:** Ler `sav/` e `teams/` estritamente em modo **somente leitura**; listar saves encontrados lendo apenas `.info` (`InfoArquivoSalvoType`: nome, técnico, ano, resumo) antes de carregar o `.sb19` completo; validar tanto o `.uaipack` de snapshot (via `uaifoot-pack::build`) quanto o `.uaifoot` gerado (via `uaifoot-save`); informar claramente ao usuário o que é preservado (ano, divisões, elencos, clube atual, escudos/camisas) e o que reinicia na virada do novo motor (calendário da temporada atual, histórico de partidas antigas); zero `unsafe`/`unwrap`/`expect`/`panic`/`HashMap`.

**Never:** Alterar arquivos dentro de `sav/` do Brasfoot; tentar injetar partidas em andamento ou estados incompatíveis diretamente no `SimState` sem passar pela construção válida do `World`; travar a UI durante o parsing do `.sb19`.

## I/O & Edge-Case Matrix

| Scenario | Input / State | Expected Output / Behavior | Error Handling |
|----------|--------------|---------------------------|----------------|
| Pasta com 1 ou mais saves em `sav/` | `<nome>.info` + `<nome>.sb19` válidos | Lista saves com nome, técnico e ano; ao importar, gera `.uaipack` snapshot + `.uaifoot` no clube do usuário e abre em **Carregar jogo** | N/A |
| Pasta sem saves (`sav/` vazia) | Diretório sem `.info`/`.sb19` | Exibe estado vazio explicativo ("Nenhum save encontrado em `sav/`") | N/A |
| Save de versão antiga ou `.sb19` corrompido | Stream Java inválido ou campos incompatíveis | Aborta importação sem gravar pack/save parcial; arquivos originais intactos | Mensagem clara em `pt-BR` com detalhes do erro |
| Clube do usuário no save com menos de 23 prof / 7 jun | Elenco reduzido no save Brasfoot | Completa cotas mínimas deterministicamente e avisa no resumo da importação | Contagem exibida no resumo final |

</frozen-after-approval>

## Code Map

- `crates/data-builder/src/java_ser.rs` -- leitor Java Object Serialization v5 (reutilizado para `.info` e `.sb19`)
- `crates/data-builder/src/brasfoot_save.rs` -- mapeamento tipado de `est.InfoArquivoSalvoType` e `best.f` → snapshot `.uaipack` + metadados do técnico/clube humano
- `crates/data-builder/src/main.rs` -- subcomando CLI `data-builder brasfoot-save --input <DIR> --save <NOME> --out-pack <PACK> --out-save <SAVE>`
- `app/src-tauri/src/{commands.rs, io_thread.rs}` -- listagem de saves Brasfoot e importação assíncrona no PC
- `app/ui/src/screens/saves/` e `app/ui/src/screens/editor-pack/` -- assistente "Importar do Brasfoot → Save" (somente desktop)

## Tasks & Acceptance

**Execution:**
- [ ] `crates/data-builder/src/brasfoot_save.rs` -- mapear todos os campos de `est.InfoArquivoSalvoType` e `best.f` com base em fixture real `.info`/`.sb19` -- extrair ano, divisões, elencos atualizados, técnicos e clube do usuário
- [ ] `crates/data-builder/src/main.rs` -- adicionar subcomando `brasfoot-save` que produz o `.uaipack` de snapshot validado e o `.uaifoot` inicial -- permitir teste automatizado via CLI
- [ ] `app/src-tauri/src/` e `app/ui/src/screens/saves/` -- integrar listagem de `sav/` e importação guiada no app PC com `ProgressModal` e resumo transparente do que foi migrado -- fluxo amigável sem CLI
- [ ] `crates/data-builder/` -- adicionar teste de integração com fixture de save Brasfoot verificando carregamento no `uaifoot-engine` e simulação de 30 dias sem erro -- garantir qualidade ponta a ponta

**Acceptance Criteria:**
- Given uma pasta do Brasfoot com um save válido (`sav/<nome>.info` + `<nome>.sb19`), when o usuário importa o save pela versão PC, then o app gera o `.uaipack` correspondente (com elencos, divisões e assets atualizados) e um `.uaifoot` válido pronto para abrir em **Carregar jogo** com o técnico no comando do seu clube.
- Given um arquivo `.sb19` corrompido ou incompatível, when o usuário tenta importá-lo, then o sistema falha de forma controlada com mensagem em português sem alterar a pasta do Brasfoot nem os saves do UaiFoot.

## Implementation Notes

- Dependência prática antes da implementação de `brasfoot_save.rs`: adicionar um arquivo de save real de exemplo (`.info` + `.sb19`) em `/home/sawcunha/Downloads/AP/sav/` para confirmar o mapeamento exato dos campos internos de `best.f` (divisões, clubes runtime `best.ah`, finanças e treinador humano).

## Spec Change Log

## Review Triage Log

## Design Notes

Fluxo de conversão de um save Brasfoot (`best.f`):
1. Ler `.info` para exibição rápida na lista de saves.
2. Ler `.sb19` (`best.f`) + assets PNG da pasta `teams/`/`selecoes/`.
3. Gerar `.uaipack` de snapshot na data-base do ano do save, com as divisões e elencos exatamente como estão no save.
4. Instanciar novo `.uaifoot` via `uaifoot-engine` com o técnico humano assumindo o mesmo clube em modo carreira/livre.

## Verification

**Commands:**
- `cargo test -p data-builder -- brasfoot_save` -- expected: decodificação de fixture `.info`/`.sb19` e validação do pack/save resultante passam
- `cargo run --release -p data-builder -- brasfoot-save --input /caminho/para/brasfoot --save <nome>` -- expected: gera `.uaipack` e `.uaifoot` carregáveis pela CLI e pela UI
