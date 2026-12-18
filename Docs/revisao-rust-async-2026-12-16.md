# Revisão Rust: async e concorrência (16/12/2026)

Seção 5.1, item 3 de `Docs/pendencias.md`. Feita com a skill `rust-async-patterns`, somente leitura: nenhum código foi alterado.

## Resumo

O projeto **quase não usa async, e isso está certo**. Não há Tokio, `async fn` própria, `AsyncComputeTaskPool`/`IoTaskPool` do Bevy, `Mutex` nem canais. A concorrência que existe é pouca e localizada:

| Onde | O quê | Situação |
|---|---|---|
| `crates/core/src/parallel.rs` | `par_map_sorted` (rayon atrás da feature `parallel`, AD-10) | Bom: ordem de saída fixa, determinismo coberto por `tests/determinism.rs` (1 x N threads) |
| `crates/cli` (`cmd_sim`, `cmd_bench`, `cmd_calibrate`) | `rayon::ThreadPool` + `pool.install` | Bom: `--threads` validado, todo o trabalho dentro do pool |
| `game/src/editor.rs:99` | `std::thread::spawn` para importar a base do Brasfoot (subprocesso `data-builder`) | Bom: sondado por quadro com `is_finished()`, panic vira erro na tela, `cfg` desliga no wasm |
| `game/src/audio.rs:154` | uma thread por efeito sonoro, esperando o tocador externo | Aceitável (sons só em eventos da partida) |
| `game/src/web.rs` | IndexedDB por callbacks + um `spawn_local` para ler arquivos escolhidos | Bom no desenho (cache em memória, erros por fila), com dois furos de tratamento de erro (achados 2 e 3) |
| `crates/web` | host antigo em Web Worker | Sai junto com o `app/` (seção 6); não revisado a fundo |

O `uaifoot-core` continua sem threads, clocks nem travas (só o rayon opcional do AD-10). Nenhuma sugestão abaixo mexe nisso: tudo fica nos hosts.

**Async não faz sentido introduzir** no jogo: o motor é síncrono e determinístico, o I/O de save é pequeno (0,4 a 1,5 MB) e, no navegador, o GitHub Pages não manda os cabeçalhos COOP/COEP, então não há `SharedArrayBuffer` nem threads no wasm. Uma `AsyncComputeTaskPool` no wasm roda no próprio thread principal, ou seja, não tira nada do quadro.

## Achados, por impacto

### 1. Erro do autosave descartado no avanço de dias (médio-alto)

- **Onde:** `game/src/career.rs:1416-1418`
  ```rust
  if step.autosave_due {
      // ponytail: autosave sincrono no frame; mover para uma thread se pesar
      let _ = self.write(true);
  }
  ```
- **Problema:** se o autosave falha (disco cheio, permissão, pasta removida; no wasm, "saves ainda abrindo" ou erro ao criar a transação), o erro some. O jogador segue achando que está salvo. Em `main.rs:1654` o mesmo caso, depois da partida, já mostra "O jogo continua, mas o autosave falhou". Aqui não.
- **Por que importa:** perda de progresso silenciosa; o motor até desfaz o contador (`session.rs:497`), então o próximo dia tenta de novo e falha de novo, sem aviso.
- **Menor correção:** guardar o erro e mostrá-lo como no pós-jogo, sem parar o avanço. Por exemplo, um campo `autosave_err: Option<String>` em `Career`, preenchido aqui e lido em `Game::step_day` (`main.rs:836`) com `self.fail(trf!("O jogo continua, mas o autosave falhou: {}", e))`. Outra saída é `advance_day` devolver o aviso junto do `Stop`.

### 2. A gravação no IndexedDB só escuta `error`, não `abort` (médio)

- **Onde:** `game/src/web.rs:166-170` (`persist`)
- **Problema:** a cota estourada pode chegar como `QuotaExceededError` no **commit** da transação. Nesse caso o navegador dispara `abort` na transação e não `error` (o Firefox costuma fazer assim; o Chrome em geral falha já no request). Só `set_onerror` está ligado.
- **Por que importa:** é justamente o caso que o comentário `ponytail:` do topo do arquivo promete avisar ("um erro (cota cheia) chega um quadro depois"). Se ele cai no `abort`, o cache em memória diz que o save existe, a lista mostra o save, e depois de recarregar a página ele sumiu.
- **Menor correção:** ligar o mesmo callback também em `tx.set_onabort(...)` (um `report` por transação basta; o `abort` sempre vem depois de um `error` não tratado, então dá para ligar só no `abort`). Conferir no Firefox com uma cota pequena.

### 3. A leitura inicial do IndexedDB pode deixar `READY` falso para sempre (médio-baixo)

- **Onde:** `game/src/web.rs:100-126` (`load_all`)
- **Problema:** só `set_oncomplete` está ligado. Se a transação de leitura aborta (banco corrompido, modo privado de alguns navegadores, cota), `READY` nunca vira `true` e nada é reportado.
- **Por que importa:** `take_ready` nunca dispara, então `has_save` não é recalculado e "Continuar" não aparece. O jogo roda, mas sem os saves e sem explicação. Os outros caminhos (`try_open`, `onerror` do open) já tratam isso direito.
- **Menor correção:** `tx.set_onabort(Some(&once(|| { report("IndexedDB: leitura dos saves abortada".into()); READY.set(true); })))`.

### 4. Um dia cheio passa do orçamento do quadro, e o jogo de desktop não liga o `parallel` (médio, desempenho)

- **Onde:** `game/src/main.rs:2056-2093` (`advance_days`/`advance_frame`, orçamento de 12 ms) e `game/Cargo.toml:20` (`uaifoot-engine` sem features).
- **Problema:** o orçamento de 12 ms só é conferido **entre** dias. Um `advance_day` é atômico: num dia com ~200 partidas ele leva o que o `bench` permite, até 100 ms no desktop e 500 ms no wasm (`crates/cli/src/cmd_bench.rs:25-38`). Esse dia trava o quadro inteiro. Além disso, o orçamento de 100 ms do desktop é medido com 8 threads (`cmd_bench.rs:146`), mas o `game/` nativo não liga `uaifoot-engine/parallel`, então roda as partidas do dia numa thread só. O número medido não é o que o jogador vê.
- **Por que importa:** solavancos de 0,1 a 0,5 s no modal "Avançando…" e na animação. É tolerável (o modal está aberto e a seção 5 até pede que ele fique mais lento), mas o desktop está deixando desempenho de lado sem motivo.
- **Menor correção (desktop):** no `game/Cargo.toml`,
  ```toml
  [target.'cfg(not(target_arch = "wasm32"))'.dependencies]
  uaifoot-engine = { path = "../crates/engine", features = ["parallel"] }
  ```
  É determinístico por construção (`par_map_sorted`, testado de 1 a N threads) e não muda o core. Medir antes e depois com `uaifoot bench`.
- **O que NÃO fazer:** mover a `Career` para uma thread ou task. Seria preciso tirar a sessão do `Game`, sincronizar a tela com um estado que muda em outra thread e tratar cancelamento, e no wasm nada disso ajuda. Se um dia o wasm precisar de quadros sem travar, o caminho é o motor expor o dia em pedaços (por exemplo, simular N partidas por chamada), ainda síncrono e determinístico, e não async.

### 5. Autosave síncrono no quadro (baixo, já marcado como `ponytail:`)

- **Onde:** `game/src/career.rs:692-707` (`write`): lê o save antigo, grava o `.bak`, codifica e comprime o save, grava, grava o `.meta`.
- **Problema:** tudo no thread principal. No wasm são três transações independentes no IndexedDB, sem atomicidade entre elas (o `.bak` pode ficar de uma versão e o save de outra se a aba fechar no meio).
- **Por que importa:** pouco hoje. A gravação nativa já é atômica (`tmp` + `rename`, `crates/engine/src/storage.rs:61-67`), o save tem no máximo 1,5 MB e o autosave sai a cada N dias. O `.bak` existe exatamente para o caso da aba fechar no meio.
- **Menor correção:** nenhuma agora. Se medir mais que ~16 ms no desktop, o motor já tem `GameSession::autosave_snapshot` (`crates/engine/src/session.rs:508`) para codificar e gravar numa thread do host. No wasm, juntar save e `.meta` numa só transação resolveria a atomicidade, se algum dia importar.

### 6. A importação do Brasfoot não tem cancelamento (baixo)

- **Onde:** `game/src/editor.rs:99` e `game/src/career.rs:541` (`cmd.output()`)
- **Problema:** não há como cancelar. Se o jogo fecha no meio, a thread morre com o processo, mas o `data-builder` filho continua até terminar e grava o `.uaipack` temporário.
- **Por que importa:** pouco. O próximo import sobrescreve o temporário, e o `bf_job.is_some()` impede dois imports ao mesmo tempo.
- **Menor correção:** só se pedirem um botão "Cancelar": trocar `output()` por `spawn()` e guardar o `Child` no `BfJob` para chamar `kill()`. Não vale fazer antes disso.

### 7. Closures `once_into_js` nunca chamadas vazam (desprezível)

- **Onde:** `game/src/web.rs:50` (`once`), usado em `persist` (`onerror`) e em `pick_files` (`onchange`).
- **Problema:** `Closure::once_into_js` só libera a memória quando é chamada. O `onerror` de uma gravação que deu certo nunca roda, então cada autosave deixa uma closure pequena (com o nome do arquivo) na memória. O mesmo vale quando o seletor de arquivos é cancelado.
- **Por que importa:** são bytes a cada N dias de jogo. Não vale mexer; fica registrado para não ser confundido com um vazamento maior se aparecer num perfil.

## O que já está bom (preservar)

- **Determinismo intacto:** o paralelismo inteiro passa por `par_map_sorted`, com ordem de saída fixa e seeds por partida. O wasm nunca liga `parallel` (`crates/web/Cargo.toml:12`, AD-10).
- **Avanço fatiado por quadro:** `advance_frame` roda dias até 12 ms e devolve o quadro, em vez de um laço até a parada. A UI continua viva em dias normais sem precisar de async.
- **Thread de importação bem feita:** `JoinHandle` sondado com `is_finished()` (nunca um `join` que bloqueia), panic da thread vira mensagem, relógio de `web_time` no lugar do `std::time` (que entra em pânico no wasm), versão wasm com mensagem clara.
- **IndexedDB com o desenho certo para um jogo por quadros:** cópia em memória na abertura, leitura síncrona pela trait `Storage` e erros assíncronos entregues por fila (`take_errors`) ao sistema do Bevy. O único `spawn_local` (`web.rs:275`) reporta o erro em vez de engolir.
- **Teto de tamanho** nos arquivos escolhidos (`MAX_PICK_BYTES`) e nos saves (`MAX_FILE_BYTES`) antes de ler para a memória.
- **CLI:** pools rayon criados com limite validado, e todo o trabalho dentro de `pool.install`, então `--threads` vale de verdade.

## Onde async faria sentido, e onde não

| Caso | Async/thread? | Por quê |
|---|---|---|
| Simulação de dias no wasm | Não | Sem threads no Pages; uma task do Bevy roda no mesmo thread. Se precisar, o motor fatia o dia. |
| Simulação de dias no desktop | Não (thread); sim ao `parallel` | O `rayon` dentro do motor já resolve, sem tirar o estado da UI (achado 4). |
| Novo jogo / carregar save (até 3 s / 2 s pelo bench) | Não, por enquanto | Acontece uma vez, atrás de uma tela de transição. Se incomodar, desenhar um quadro "Carregando…" antes de bloquear resolve mais barato que uma thread. |
| Autosave no desktop | Só se medir > 16 ms | `autosave_snapshot` já existe para isso (achado 5). |
| IndexedDB | Já é assíncrono por callbacks | Trocar por `async`/`JsFuture` não ganha nada e complica o acesso pelo `Storage` síncrono. |
| data-builder, `core`, `engine`, `pack`, `save` | Não | Lote ou núcleo determinístico; o `core` proíbe threads e clocks. |
| Tokio em qualquer lugar | Não | Não há rede nem servidor. |
