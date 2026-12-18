# Revisão Rust: boas práticas (16/12/2026)

Seção 5.1, item 2 de `Docs/pendencias.md`. Revisão somente leitura de `crates/*` e `game/`, feita com a skill `rust-best-practices` (handbook da Apollo). Nenhum código foi alterado.

**Como os dados foram coletados**

- Clippy com lints extras, sem `--fix`:
  - workspace (sem `uaifoot-web`): `-W clippy::pedantic -W clippy::nursery`;
  - `game/`: os mesmos, mais `unwrap_used`, `expect_used`, `panic` e `indexing_slicing`.
- Contagem de avisos (sem duplicatas): cerca de 1.700 no workspace e 580 no `game/`. Quase todos são de estilo ou de documentação (`missing_errors_doc`, `must_use_candidate`, `single_char_names`). Abaixo entram só os que importam.
- Leitura dirigida dos pontos em que um erro é descartado (`let _ =`, `.ok()`, `unwrap_or`), das conversões numéricas e dos módulos grandes.

Todas as sugestões respeitam o AD-1, o determinismo (nada de float, relógio ou `HashMap` no core, pack, save e engine) e os `#[allow]` estreitos na borda dos hosts.

---

## O que já está bom (manter)

- **Lints de workspace fortes.** `unwrap_used`, `expect_used`, `panic`, `todo`, `dbg_macro`, `print_*`, `disallowed_*` em `deny` (`Cargo.toml:68`) e `unsafe_code = "forbid"`. Isso vai além do `-D warnings` que o handbook sugere.
- **Determinismo garantido por ferramenta.** `clippy.toml` mais `tests/architecture_lints.rs`. As liberações são estreitas e justificadas: `cli/src/main.rs:3`, `cmd_bench.rs:5`, e o `#![allow]` do engine está só no módulo de testes (`engine/src/lib.rs:83`).
- **Erros tipados nas bibliotecas.** Cada crate tem um enum `thiserror` (`core/src/error.rs`, `engine/src/error.rs`, `pack/src/error.rs`, `save/src/error.rs`), com `#[from]` para compor e motivos em `&'static str`. `anyhow` só aparece nos binários (`cli` e `data-builder`), como o capítulo 4 recomenda.
- **Nenhum `unwrap`, `expect` ou `panic!` em código de produção.** Isso vale também para o `game/`: os 30 que aparecem estão em `jornadas.rs` (`#[cfg(test)]` em `main.rs:10`) e nos testes de `pitch.rs` e `i18n.rs`.
- **Conversões numéricas no core sempre limitadas antes do `as`.** Os `clamp(..) as u8` levam comentário ("o clamp garante que cabe em u8", `apply.rs:66-80`). Os `cast_sign_loss` e `cast_possible_truncation` do pedantic são, na maioria, falsos positivos.
- **Escrita atômica e durável na CLI** (`cli/src/main.rs:160-212`): `create_new`, `sync_all`, `rename`, sync do diretório e cuidado com links simbólicos. É o modelo a seguir (achado 3).
- **Catálogo de i18n com teste que verifica as chaves** (`game/src/i18n.rs`). O uso de `AtomicU8` em produção e de idioma por thread nos testes é uma solução limpa.
- **Atalhos deliberados marcados.** São 69 comentários `ponytail:` e não há nenhum `TODO` sem dono.

---

## Achados, por impacto

### A. Correção

**1. Falha do autosave periódico é engolida em silêncio**

- **Onde:** `game/src/career.rs:1418`, `let _ = self.write(true);` dentro de `advance_day`.
- **Problema:** o autosave a cada N dias descarta o erro. Só o save do pós-jogo avisa o usuário (`main.rs:1654-1656`). A pendência "aviso quando o autosave falha" está cumprida só pela metade: com o disco cheio ou o IndexedDB recusando, o jogador avança semanas achando que está salvo.
- **Por que importa:** o resultado é perda de progresso sem nenhum aviso.
- **Menor correção:** devolver o erro junto com o `Stop`, por exemplo `Res<(Stop, Option<String>)>`, ou guardar `self.autosave_err: Option<String>`. O `main.rs` então chama `self.fail(trf!("O jogo continua, mas o autosave falhou: {}", e))`, como já faz no pós-jogo.

**2. A cópia `.bak` pode ser sobrescrita por um save estragado**

- **Onde:** `game/src/career.rs:696-698`.

  ```rust
  if let Ok(old) = store.read(&name, MAX_FILE_BYTES) {
      let _ = store.write(&bak_name(&self.slot), &old);
  }
  ```

- **Problema:** os bytes do save principal são copiados para o `.bak` sem verificar se decodificam. Um cenário possível:
  1. O principal se corrompe (por exemplo, o arquivo truncado do achado 3).
  2. `Career::load` (`career.rs:674-677`) cai no `.bak`, que está bom, e o jogo segue.
  3. No primeiro save seguinte, o principal corrompido vai para cima do `.bak` bom.
  4. Se a gravação do novo principal também falhar, não sobra nenhum save válido.
- **Por que importa:** o `.bak` existe justamente para esse caso (FR-20, story 16-2).
- **Menor correção:** copiar só o que decodifica, com `if read_save(store, &name).is_ok()` antes da cópia. Como alternativa mais barata, guardar em `Career` um `loaded_from_bak: bool` e não copiar quando ele for verdadeiro.

**3. `FileStorage::write` não faz `fsync` antes do `rename`**

- **Onde:** `crates/engine/src/storage.rs:60-66`, com `fs::write(&tmp)` seguido de `fs::rename`.
- **Problema:** sem `sync_all`, uma queda de energia logo depois do `rename` pode deixar o save com tamanho zero ou truncado. Depende do sistema de arquivos: o ext4 com `auto_da_alloc` costuma proteger, o NTFS e outros não. Para o save do jogo esse é o caminho principal no desktop. A CLI já faz certo (`cli/src/main.rs:198`).
- **Menor correção:** trocar `fs::write` por `File::create` + `write_all` + `sync_all`. Não exige criar um módulo compartilhado: são três linhas.

**4. Fatias por byte em textos traduzidos**

- **Onde:** `game/src/screens.rs:1798`, `&wiz_steps()[usize::from(w.step) + 1][3..]`.
- **Problema:** o código corta os 3 primeiros bytes de uma string que vem do catálogo, contando com o prefixo `"1. "`. Hoje os três idiomas o mantêm (`i18n/telas.tsv:118-121`). Se uma tradução mudar o prefixo, ou se o terceiro byte cair no meio de um caractere acentuado, o jogo entra em pânico ao abrir o assistente. Esse risco não aparece no `-D warnings` porque o `game/` não ativa `indexing_slicing` (achado 5).
- **Menor correção:** `wiz_steps()[..].split_once(". ").map_or(s, |(_, t)| t)`. Melhor ainda: ter os títulos sem número no catálogo (a chave `Mundo e seed` já existe em `telas.tsv:160`) e montar o número com `format!`.

### B. Design e lints

**5. O `game/` não herda os lints do workspace**

- **Onde:** `game/Cargo.toml:91-96`. O workspace é separado, então não há `lints.workspace = true`.
- **Problema:** `unwrap_used`, `expect_used`, `panic`, `todo`, `dbg_macro` e os demais estão em `deny` em `crates/`, mas não no host Bevy. Hoje o código está limpo por disciplina, não por ferramenta: nada impede um `unwrap()` novo em `screens.rs`. O clippy com esses lints aponta 139 indexações que podem entrar em pânico no código de produção do `game/`. A maioria é segura, como `UFS[self.uf]` e `meses()[mes.clamp(1, 12) - 1]`. Algumas dependem de invariantes não óbvias, como `mercado.rs:755`, `paises[prox.max(5).min(paises.len() - 1)]`, protegido apenas pelo `if paises.len() > 5` três linhas acima.
- **Menor correção:** copiar para `[lints.clippy]` do `game/Cargo.toml` as linhas `unwrap_used`, `expect_used`, `panic`, `todo`, `dbg_macro` e `unimplemented` em `deny`. Os testes continuam livres com `#![cfg_attr(test, allow(...))]` em `jornadas.rs`, como os crates já fazem. Deixar `indexing_slicing` de fora: o custo é alto e os índices são de UI.

**6. Erros de view viram `None` e telas vazias no host**

- **Onde:** `game/src/career.rs`, com 34 ocorrências de `.ok()` ou `.ok().flatten()`. Por exemplo, `club_sheet` (linha 961) e `live_table` (linhas 968-972).
- **Problema:** quando um `EngineError` aparece numa view (clube inexistente, liga sem registro), a tela mostra vazio, sem toast e sem log. Isso contraria o pedido da seção 5 ("toda ação gera uma notificação... erro com o motivo") e torna esses bugs invisíveis no playtest.
- **Menor correção:** manter `Option` onde "não existe" é um estado válido, mas trocar a assinatura por `Res<Option<_>>` nas views em que o erro é um bug. O mínimo é registrar o erro com `bevy::log::warn!` antes do `.ok()`, numa função `fn ok_or_log<T>(r: Result<T, EngineError>) -> Option<T>`.

**7. Funções gigantes de despacho**

| Onde | Tamanho |
|---|---|
| `game/src/main.rs:925` (`act`) | 731 linhas |
| `crates/core/src/apply.rs:58` (`apply`) | 511 linhas |
| `crates/data-builder/src/convert.rs:72` | 390 linhas |
| `crates/pack/src/loader.rs:280` | 234 linhas |
| `game/src/screens.rs` (arquivo) | 7.345 linhas, 151 funções |

- **Problema:** um `match` sobre `Action` ou `Command` é o idioma certo, mas quando cada braço tem 10 a 40 linhas de lógica fica difícil revisar, e o diff de qualquer story toca o mesmo bloco. `screens.rs` ainda guarda telas que já têm submódulo de irmão (`screens/browse.rs`, `gestao.rs` etc.).
- **Menor correção:** não reescrever. Ao mexer numa tela, mover os braços longos para `fn on_<acao>(&mut self, ..)` e mover a tela para `screens/<tela>.rs`, como já foi feito com `mercado`, `gestao` e `browse`. Candidatos naturais em `screens.rs`: o assistente de novo jogo (aprox. linhas 1661-2300), a partida ao vivo (aprox. 5469-6300) e as configurações (aprox. 7158).

**8. A tabela ao vivo clona o `SimState` inteiro a cada redesenho**

- **Onde:** `crates/engine/src/views/competitions.rs:599`, `let mut agora = state.clone();`.
- **Problema:** durante a partida ao vivo, `play_live` marca `dirty` a cada tique (`game/src/main.rs:2130`). O `rebuild` (`main.rs:2144`) recria a UI e chama `live_table` (`screens.rs:5879`), que clona o mundo todo (todos os jogadores, clubes e históricos) só para somar alguns resultados no registro de uma liga.
- **Por que importa:** o custo cresce com o tamanho do pack. Com a base completa do Brasfoot (seção 7) pode pesar no wasm.
- **Menor correção:** clonar só o `LeagueRecord` da fase (`state.world.ligas[&fase].registro.clone()`) e calcular a tabela sobre ele, sem clonar o `SimState`. Medir antes com o pack grande. Se não pesar, registrar com um `ponytail:`.

**9. Dois formatadores de dinheiro divergentes**

- **Onde:** `crates/engine/src/views/mercado.rs:256` (`reais`, pt-BR fixo, "R$ 270 mil") e `game/src/ui.rs:467` (`money`, traduzido, "R$ 270,9 mil").
- **Problema:** o mesmo valor aparece de dois jeitos (feed contra telas). O do engine também gera texto de interface dentro do motor, que não passa pelo catálogo da story 21.4.
- **Menor correção:** o engine devolve `Money` nos sujeitos do evento e o `game/` formata com `ui::money`. Depois, apagar `reais`.

**10. `Res<T> = Result<T, String>` no host**

- **Onde:** `game/src/career.rs:23` e outros 16 `Result<_, String>` (`web.rs`, `main.rs`).
- **Problema:** num binário, erro em `String` é aceitável (o handbook aceita `anyhow` nesse caso), mas perde o tipo. Por exemplo, não dá para distinguir "há partida aberta" de "I/O falhou" para decidir se tenta de novo. O nome `Res` também colide com o `bevy::prelude::Res` usado no `main.rs`.
- **Menor correção:** só renomear para `GameResult<T>`. Um enum de erro só se aparecer um caso real que precise distinguir os erros (YAGNI).

### C. Estilo e manutenção

**11. Clones redundantes**

O clippy `redundant_clone` aponta `data-builder/src/patch.rs:249` (`pack_id.clone()` antes do fim do uso de `pack`) e `cli/src/cmd_bindings.rs:188`. Os outros 16 estão em testes. Correção: remover o `.clone()`.

**12. Mapa com valor `()` usado como conjunto**

Em `crates/pack/src/recorte.rs:196-203`, `jogadores_novos` e `tecnicos_novos` são `BTreeMap<_, ()>`. Correção: usar `BTreeSet` com `into_iter()` no lugar de `into_keys()`. Fica determinístico do mesmo jeito.

**13. Parâmetros que não precisam do que recebem**

- `&mut self` sem mutação em `core/src/match_sim/laws.rs:712` (`contar_reposicao`): trocar por `&self`.
- 11 parâmetros passados por valor sem consumo (`needless_pass_by_value`), por exemplo `save/src/migration.rs:149` (`Vec<u8>` que poderia ser `&[u8]`), `pack/src/loader.rs:254` e `cli/src/cmd_sim.rs:52,152,362`.

**14. `#[allow]` em vez de `#[expect]`**

São 29 `#[allow(..)]` e nenhum `#[expect(..)]`. O caso típico é `too_many_arguments` em `core/src/national/appointment.rs:137`, `gestao/treino.rs:265`, `match_sim/laws.rs:434,509` e `career/confidence.rs:153`, além do `dead_code` em `data-builder/src/brasfoot.rs:35,105` e `java_ser.rs:26,41`.

- **Por que importa:** com `#[expect]` o compilador avisa quando a supressão deixa de ser necessária, e o código morto marcado aparece sozinho quando os campos passarem a ser usados ou forem removidos.
- **Menor correção:** trocar `allow` por `expect` nesses pontos. As liberações de borda (`print_stdout` etc.) podem continuar `allow`.

**15. Padrão de clamp e cast repetido**

São cerca de 26 ocorrências de `x.clamp(a, b) as u8` (ou `u16`) no core, como `aging.rs:68,174` e `national/generation.rs:66,280`. Estão corretas, mas cada uma depende de um comentário. Opcional: uma função `fn sat_u8(v: i32, min: u8, max: u8) -> u8` em `core` (inteira, sem float), com um teste.

**16. `try_from(..).unwrap_or(0)` com valor-sentinela**

São 49 ocorrências. Quase todas ficam em views (exibição), onde 0 é aceitável. Em `pack/src/recorte.rs:200` (`ClubId(u32::try_from(len).unwrap_or(0))`) um estouro reutilizaria o id 0 sem aviso. Na prática é inalcançável (mais de 4 bilhões de clubes), mas o correto é propagar com `?` para o `PackError`, porque a função já devolve `Result`.

**17. Avisos do clippy em testes**

O nursery aponta em `engine/src/views/career.rs:1523`, dentro de um `matches!` de teste, que `id.0 == o.item_id` parece um bug. Conferido: não é. Nenhuma ação.

---

## Lints que vale ativar (além do `-D warnings`)

Por ordem de custo e benefício. Tudo vai em `[workspace.lints.clippy]` e, quando indicado, no `game/Cargo.toml`.

| Lint | Nível | Por quê | Ruído hoje |
|---|---|---|---|
| Os `deny` do workspace no `game/` | deny | Achado 5 | 0 em produção |
| `redundant_clone` | warn | Desempenho, cap. 2 do handbook | 2 em produção |
| `needless_pass_by_value` | warn | Assinaturas de API (`&[u8]` em vez de `Vec<u8>`) | 11 |
| `zero_sized_map_values` | warn | Achado 12 | 2 |
| `allow_attributes` | warn | Força `#[expect]` (achado 14) | 29 |
| `cast_possible_wrap` | warn | Conversões de `usize` e `u64` para sinalizado em dinheiro e estádio (`gestao/estadio.rs:577,629`, `mercado/satisfacao.rs:229,405`) | cerca de 15 |
| `string_slice` | warn, só no `game/` | Achado 4 | poucos |

Não ativar o `pedantic` inteiro: cerca de 1.700 avisos, a maioria `must_use_candidate`, `missing_errors_doc` e `doc_markdown`, com pouco ganho num projeto sem API publicada (`publish = false`). `cast_sign_loss` e `cast_possible_truncation` dariam cerca de 150 falsos positivos nos `clamp() as u8`. O `indexing_slicing` no `game/` também não compensa.

---

## Top 5

1. O autosave periódico engole o erro (`game/src/career.rs:1418`).
2. O `.bak` pode ser sobrescrito por um save corrompido (`game/src/career.rs:696-698`).
3. `FileStorage::write` sem `sync_all` antes do `rename` (`crates/engine/src/storage.rs:60-66`).
4. Fatia por byte `[3..]` em texto traduzido pode entrar em pânico (`game/src/screens.rs:1798`).
5. O `game/` não herda os `deny` do workspace (`unwrap_used`, `expect_used`, `panic` etc.) (`game/Cargo.toml:94`).
