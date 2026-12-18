# Revisão de testes do Rust (`/rust-testing`), 16/12/2026

Item 1 da seção 5.1 de `Docs/pendencias.md`. Revisão **somente leitura** de `crates/*` e `game/`: nada foi alterado. As correções sugeridas respeitam o AD-1 e as regras de determinismo do `CLAUDE.md` (sem float, `HashMap`, relógio nem `std::fs` no `core`).

## Como foi medido

- `cargo test --workspace --exclude uaifoot-web --no-fail-fast` (debug, `CARGO_INCREMENTAL=0`): **tudo verde, 6 min 53 s** de parede (compilação incluída).
- `cargo test --manifest-path game/Cargo.toml`: **tudo verde, 48 s** (36 testes de unidade e a `probe`).
- Contagem de `#[test]`: core 359, engine 198 (src e tests/), testes da raiz (`tests/*.rs`) 110, pack 44, cli 26, data-builder 23, save 17, web 14, game 37, **rules 0**. `proptest!` aparece em 3 lugares, todos no `core`.

Tempo dos binários mais lentos (debug):

| Binário | Tempo | Observação |
|---|---|---|
| `crates/engine/tests/national.rs` | **225 s** | 2 testes, 3 e 4 temporadas inteiras |
| `crates/engine/tests/multi_pais.rs` | 75 s | `brasil_e_iberia_viram_cada_um_na_sua_data` passa de 60 s |
| `tests/uj_core.rs` | 42 s | |
| `tests/determinism.rs` | 31 s | |
| `game` (unidade) | 30 s | o `game/` compila com `opt-level = 1` |
| `uaifoot_core` (unidade) | 18 s | |

---

## Achados, por impacto

### 1. As simulações longas rodam em `opt-level = 0` e dominam o `cargo test` (alto: ciclo de feedback)

- **Onde:** `Cargo.toml:81-85` (`[profile.dev]` sem `opt-level`); `crates/engine/tests/national.rs:277` (`the_national_sample_pack_plays_three_seasons`) e `:441` (`the_sample_pack_plays_a_world_cup_cycle`); `crates/engine/tests/multi_pais.rs:447`.
- **Problema:** só `national.rs` leva 225 s, mais da metade da execução dos testes. O mesmo motor, no `game/` (`game/Cargo.toml:83-89`, `opt-level = 1` e dependências em 2), joga uma temporada inteira em `plays_a_full_season` e a suíte inteira leva 30 s.
- **Por que importa:** cada `./scripts/gates.sh` e cada job `check` do CI (Linux e Windows) paga esses minutos. Teste lento acaba sendo pulado, e é ele que cobre virada de temporada e ciclo de Copa.
- **Menor correção:** no `Cargo.toml` da raiz,
  ```toml
  [profile.dev.package."*"]
  opt-level = 2
  [profile.test]
  opt-level = 1
  ```
  `debug-assertions` e `overflow-checks` continuam ligados, então os testes seguem pegando estouro. O hash não muda com o `opt-level`, porque o motor é todo inteiro e o `tests/determinism.rs` confere. Se ainda ficar lento, marque o ciclo de Copa com `#[ignore = "4 temporadas: job semanal"]`, como já se faz em `ten_seasons.rs`, e rode no `perf.yml`.

### 2. Testes do `game/` dividem a mesma pasta de saves e o mesmo slot "teste" (alto: risco de teste intermitente)

- **Onde:** `game/src/career.rs:89-91` (`data_dir()` em teste é `temp_dir()/uaifoot-testes-{pid}`, a mesma para todas as threads do binário); `game/src/career.rs:266-275` (`free_slot`: confere se o arquivo existe e só grava depois); `Career::new(_, "Teste")` em 10 testes (`career.rs:1521, 1689, 1721, 1769, 1816, 1837, 1870, 1911, 1993, 2082`); autosave em `career.rs:1416-1418`.
- **Problema:** os testes rodam em paralelo no mesmo processo. Dois `Career::new(.., "Teste")` simultâneos podem ver o slot `teste` livre ao mesmo tempo e gravar por cima um do outro, pelo autosave ou pelo `.bak`. Os testes que recarregam (`Career::load(&c.slot)` em `career.rs:1663` e `jornadas.rs`) podem então ler o save de outro teste. A pasta nunca é apagada: há 65 pastas `/tmp/uaifoot-testes-*` nesta máquina, com cerca de 250 MB.
- **Por que importa:** a falha dependeria da ordem das threads, e um teste que falha de vez em quando passa a ser ignorado.
- **Menor correção:** um nome de técnico único por teste (`Career::new(7, "plays_a_full_season")` etc.) elimina a colisão sem mexer no código de produção. Para a sujeira em `/tmp`, um `Drop` de limpeza no `#[cfg(test)]` ou apagar a pasta no fim dos testes que gravam. Se um dia houver mais casos, injetar o `Storage` em `Career`; hoje é exagero.

### 3. 114 `assert!(x.is_err())` aceitam qualquer erro (alto: caminhos de erro sem prova)

- **Onde:** os que mais têm: `crates/engine/src/session_live_tests.rs` (14), `crates/engine/src/pack_editor.rs` (9), `crates/engine/src/views/mercado_tests.rs` (8), `crates/engine/src/views/gestao_tests.rs` (8), `crates/core/src/competitions/groups/tests.rs` (7). Exemplos concretos:
  - `mercado_tests.rs:120`: "orçamento estourado é recusado" com `Money(i64::MAX / 4)`. O teste passa também se a recusa vier de estouro aritmético ou de jogador não encontrado, e não só do orçamento.
  - `gestao_tests.rs:90`: "já é profissional: o pedido repetido é recusado". Passa também com `NotFound`.
  - `views/career.rs:1557`: quatro entradas inválidas diferentes no mesmo `assert!(r.is_err())`.
- **Por que importa:** o motivo da recusa vira o toast da seção 5 ("erro com o motivo"). Se uma validação for removida e outra recusar por acaso, o teste continua verde.
- **Menor correção:** o `CoreError::AcaoInvalida { motivo: &'static str }` já facilita: `assert!(matches!(r, Err(EngineError::Core(CoreError::AcaoInvalida { motivo: "acima do orçamento de reforços" }))))`. Comece pelos testes do mercado, da gestão e da carreira, que são os que viram texto na tela. Onde o erro é `String`, compare com `contains`.

### 4. `uaifoot-rules` não tem nenhum teste próprio, e as funções puras dele pedem proptest (médio)

- **Onde:** `crates/rules/src/finance_rules.rs:147` (`salario`, interpolação por faixa), `crates/rules/src/player_rules.rs:206-221` (`ganho_condicao_para` e `band_index`), `crates/rules/src/difficulty.rs:60-82` (`escala_bps` e `aplicar_dificuldade`), `crates/rules/src/competition.rs:419` (`EntrySource::vagas`).
- **Problema:** a cobertura é só indireta, pelo `core` e pelo `engine`. Ninguém confere as bordas: força abaixo de 40 ou acima de 95, faixas com lacunas, `Personalizado` com `bps = 0` ou `u16::MAX`, `Combined` aninhado.
- **Por que importa:** são as fórmulas do jogo, e erro nelas aparece como saldo ou fadiga errados ao longo de temporadas, difícil de rastrear por um teste de ponta a ponta.
- **Menor correção:** um `#[cfg(test)] mod tests` com `proptest`, que já é dependência do workspace:
  - `salario` é monótono em `forca` e fica entre `t[0]` e `t[11]`;
  - `ganho_condicao_para` nunca entra em pânico para qualquer `(u8, u8)`;
  - `aplicar_dificuldade(Dificuldade::default())` não muda nada (hoje só há a versão de ponta a ponta em `session_live_tests.rs:1349`), e qualquer `Dificuldade` deixa `espera_proposta_dias >= min(original, 1)` sem pânico.
  
  Tudo inteiro, sem conflito com o AD-1.

### 5. Livro-caixa e leilão sem propriedade de invariante (médio)

- **Onde:** `crates/core/src/gestao/financas.rs:129-197` (`lancar`, `fechar_mes`, `contratar`, `amortizar`); `crates/core/src/mercado/leilao.rs:36-41` (`proximo_lance`, que faz `lance_minimo.0 * bps` e `v.0 + passo` sem `checked_*`).
- **Problema:** o invariante documentado (`caixa = caixa_inicial + total_lancado`, e "estouro é erro e nada muda") só é conferido em um caminho feliz de ponta a ponta (`views/gestao_tests.rs:139` e `:164`). O `proximo_lance` estoura em debug, e dá a volta em release, com um lance mínimo próximo de `i64::MAX / 10_000`.
- **Por que importa:** dinheiro é a área em que o `financas_vinte_temporadas.rs` já precisou de um teste de 20 temporadas. Uma propriedade pequena pega o caso de borda em milissegundos.
- **Menor correção:** um `proptest` em `gestao` com uma sequência aleatória de `lancar`, `contratar`, `amortizar` e `fechar_mes`, conferindo depois de cada passo:
  1. o invariante do caixa;
  2. que um `Err` deixa `FinancasClube` igual (`clone` antes e `assert_eq!`);
  3. que `historico.len() <= MESES_HISTORICO`;
  4. que o empréstimo some quando o saldo chega a zero.

  No `leilao`, um caso com `lance_minimo` grande mostra se é preciso trocar para `saturating_mul`/`checked_add`.

### 6. O dourado do save também congela o comportamento da simulação (médio: vale a partir do 1.0)

- **Onde:** `tests/golden_save.rs:517-556` (`golden_save_is_frozen` compara o hash e os bytes de uma sessão jogada agora com o arquivo `save-v{FORMAT_VERSION}`); `tests/golden/` tem 53 versões; o `CLAUDE.md` manda trocar o `FORMAT_VERSION` a cada junção.
- **Problema:** qualquer ajuste de balanceamento muda o hash da sessão e obriga a trocar o `FORMAT_VERSION`, mesmo sem mudar o layout. Antes do 1.0 isso é aceitável. Depois do 1.0, cada ajuste exigiria um degrau de migração (`crates/save/src/migration.rs:37`, hoje `PASSOS = &[]`) ou recusaria os saves dos jogadores.
- **Por que importa:** o dourado mistura duas perguntas diferentes: "o formato mudou?" e "a simulação mudou?".
- **Menor correção:** ao chegar no 1.0, separar as duas perguntas:
  - o teste de layout só faz `decode(golden)` e confere que `encode(decode(golden)) == golden`, sem jogar a sessão;
  - o comportamento fica num hash próprio, regerável, como já é o `tests/golden/virada-session.hash` (`tests/determinism.rs:2321`).

  Até lá, nada a fazer.

### 7. `brasfoot_importado_e_editado_vira_jogo` chama `cargo build` sem `--locked` dentro de um teste (médio)

- **Onde:** `game/src/career.rs:1586-1600`.
- **Problema:** o teste compila o `data-builder` do workspace da raiz com `cargo build -q -p data-builder`, sem `--locked`. No CI o job `game` roda `cargo test --locked`, mas o build de dentro pode atualizar o `Cargo.lock` da raiz. O build também disputa a trava de `target/` com outro `cargo` que esteja rodando e põe a compilação do `data-builder` dentro do tempo do teste.
- **Por que importa:** quebra a garantia de build travado e deixa o tempo do teste imprevisível, principalmente no Windows.
- **Menor correção:** acrescentar `"--locked"` aos `args`. Melhor ainda, usar a base sintética que o próprio `crates/data-builder/tests/brasfoot_fixtures.rs` já gera e deixar este teste para o binário pronto (`CARGO_BIN_EXE_*` só existe no mesmo pacote; aqui bastaria `#[ignore]` mais um passo no CI).

### 8. Asserção de tempo de relógio num teste comum (médio-baixo: intermitente no CI)

- **Onde:** `crates/engine/src/lib.rs:395-400` (`new_game_is_fast_enough`: `start.elapsed() <= 3s`, em debug).
- **Problema:** em debug, com os testes em paralelo e num runner Windows carregado, 3 s é limite de sorte. Desempenho já é medido no `perf.yml` (`cmd_bench`) e em `multi_pais.rs:584` (`#[ignore = "desempenho: so em release"]`).
- **Menor correção:** `#[ignore = "desempenho: so em release"]`, seguindo o padrão do `multi_pais.rs`, ou apagar o teste e confiar no `bench` do `perf.yml`.

### 9. `game/tests/probe.rs` é uma ferramenta e não tem nenhum `assert` (baixo)

- **Onde:** `game/tests/probe.rs:31-178`.
- **Problema:** joga uma temporada (10 s), grava JSON em `game/target/probe/` e imprime tempos, mas só falha se algo devolver `Err`. Cobre o mesmo caminho de `career.rs:1520` (`plays_a_full_season`) e de `jornadas.rs`.
- **Menor correção:** `#[ignore = "sonda: rodada à mão com --nocapture"]`. O doc do arquivo já diz que ela é rodada à mão.

### 10. Entrada do `game/` sem teste: teclado, foco e clique (baixo, mas cresce com a seção 5)

- **Onde:** `game/src/main.rs:1787` (`on_click`, com o descarte do arrasto acima de 12 px), `type_text`, `focus_nav`, `hotkeys`, `wheel` (`main.rs:1929-2040`).
- **Problema:** as jornadas (`game/src/jornadas.rs`) chamam `Game::handle` direto e escrevem `g.wizard.name` à mão (`jornadas.rs:139-146`). O caminho tecla → `Action` nunca roda num teste. A seção 5 pede "atalho de teclado para toda ação frequente", e é exatamente essa camada.
- **Menor correção:** um teste headless com `App::new()`, `MinimalPlugins`, `insert_resource(Game::new())` e `add_systems(Update, type_text)`. Escreve-se um `KeyboardInput` em `Messages<KeyboardInput>`, chama-se `app.update()` e confere-se `game.wizard.name`. Vale o mesmo para `hotkeys` com `ButtonInput<KeyCode>`. Um teste por sistema basta.

### 11. Pequenos

- **`scripts/gates.sh:79`** não roda `cargo test -p uaifoot-core` isolado. No workspace a feature `parallel` fica unificada, então o ramo sequencial só é testado no CI (`ci.yml:29-30`). Basta acrescentar `step "test core seq" cargo test -p uaifoot-core`.
- **`tests/determinism.rs:573-587`** (`duplicate_order_key_panics_in_debug`): se `game()` falhar, o `if let Ok` engole o erro e o teste falha com "did not panic", uma mensagem enganosa. Trocar por `let session = game().expect("jogo")`. O pânico é outro e o `expected` não casa, então o motivo aparece.
- **Proptest com seed aleatória por execução** (`core/src/competitions/league/tests.rs:488`, `groups/tests.rs:560`, `living_world/recovery.rs:734`). Se um caso falhar, versionar o `proptest-regressions/*.txt` que o proptest gera, para o CI repetir o caso. Hoje não existe nenhum, o que é normal.
- **Doc-tests:** nenhum crate tem. Não é lacuna real, porque a API é interna (`publish = false`). Não vale criar.

---

## O que já está bom (preservar)

- **O determinismo é tratado de verdade:**
  - `reference_session_agrees_between_thread_counts` com 1 e 8 threads;
  - os hashes comparados entre Linux, Windows, Chrome e Firefox no job `determinism` do CI;
  - `virada-session.hash` congelado;
  - palavras do RNG e discriminantes de `SystemTag` congelados (`crates/core/src/lib.rs:157-296`);
  - `Date` percorrida no intervalo inteiro (`lib.rs:364`).
- **O save é testado como entrada não confiável:**
  - todo truncamento vira erro (`crates/save/src/format.rs:1071`);
  - bomba de descompressão recusada antes de alocar (`:1093`);
  - cada byte invertido nunca causa pânico (`:1144`);
  - hash e cabeçalho divergentes são recusados;
  - a cadeia de migração tem teste com passos falsos (`migration.rs:162-200`).
- **Golden saves com regra clara:** só são gerados com `UAIFOOT_GERAR_DOURADO=1` e arquivo ausente, nunca sobrescritos, e as versões antigas continuam conferidas como recusadas.
- **Pack:** 44 testes de integração cobrem quase todas as variantes de `PackError` (ciclos, slots órfãos, calendário, tar com checksum válido e conteúdo ruim, caminhos com caracteres de controle).
- **Jornadas headless no `game/`:** `jornadas.rs` monta a tela de verdade (`screens::build`) e só clica em `Action` que esteja num botão. Botão sumido quebra a jornada. A regra dos dois cliques (`:759`, `:840`) e a montagem em inglês e espanhol (`:862`) também viram teste. É o desenho certo para a seção 5.
- **Testes que devolvem `Result`** (`TestResult`/`Res<()>`) em quase todo lugar, sem `unwrap` espalhado, e `#[should_panic]` usado uma única vez, onde o pânico é o contrato.
- **Arquitetura como teste:** `tests/architecture_lints.rs` protege o AD-1 e as proibições do `core`.
- **Testes longos já separados:** 10, 20 e 30 temporadas ficam com `#[ignore]` e rodam no `perf.yml` e no `save-size.yml`. O achado 1 só pede o mesmo para os poucos que escaparam.
- **Calibragem estatística (SM-1)** com 10 mil partidas, só quando o diff toca o motor.
- **Proptest onde ele mais paga hoje:** invariantes da tabela da liga, viabilidade da distribuição de grupos e saturação de condição e moral.

## Ordem sugerida

1. Achado 1 (perfil de teste): três linhas, e a suíte cai para alguns minutos a menos.
2. Achado 2 (nomes únicos): antes que a intermitência apareça.
3. Achados 7, 8, 9 e o `gates.sh` do 11: uma linha cada.
4. Achado 3, em lotes por módulo, junto com os toasts de erro da seção 5.
5. Achados 4 e 5 (proptest em `rules` e `financas`).
6. Achado 10, quando a seção 5 mexer em atalhos.
7. Achado 6, no 1.0.
