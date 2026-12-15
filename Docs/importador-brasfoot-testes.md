# Importador do Brasfoot: como testar

Teste de ponta a ponta: `crates/data-builder/tests/brasfoot_fixtures.rs`. Ele não usa arquivos do Brasfoot. A base é sintética, gerada por código, e o teste não depende de nada além do que já está no workspace: nenhum crate novo e nenhuma aresta nova entre crates (AD-1).

## Como rodar

```bash
cargo test -p data-builder --test brasfoot_fixtures
```

Um comando só faz tudo:
1. gera a base sintética;
2. roda `data-builder inspect` e `data-builder brasfoot` pelo binário de verdade;
3. valida o `.uaipack` com `uaifoot_pack::load_bytes`;
4. aplica um patch de exemplo, a troca dos goleiros `bf101` e `bf201` entre `bra1` e `bra2`;
5. reempacota com `uaifoot_pack::build` e valida de novo.

Além disso, o teste confere que:
- o `pack_id` muda depois do patch;
- a base fica intacta;
- importar e aplicar o patch duas vezes dá os mesmos bytes.

Para ver as lacunas conhecidas falhando, cada uma com o motivo, rode:

```bash
cargo test -p data-builder --test brasfoot_fixtures -- --ignored
```

## Como gerar dados novos

Toda a base vem de `write_base()`, no próprio teste:
- `squad()`, `team()`, `league()`, `cfg()` e `ces()` montam os objetos;
- `Writer` grava em Java serialization v5, que é o inverso de `java_ser.rs`. Ele usa o mesmo layout dos arquivos reais: classes `e.t`, `e.g`, `est.ArrayLigaType`, `est.ConfigLigaType` e `est.ConfigEstadualType`, `ArrayList` com `writeObject`, arrays `[Z` e `[I` e referências a descritores repetidos.

Para criar um caso novo, acrescente um `T { .. }` (clube) ou um arquivo em `write_base()`.

Depois de rodar o teste, as bases ficam em `target/tmp/brasfoot-fixtures/<teste>/base` e podem ser usadas à mão:

```bash
cargo run -p data-builder -- inspect --input target/tmp/brasfoot-fixtures/e2e/base
cargo run -p data-builder -- brasfoot --input target/tmp/brasfoot-fixtures/e2e/base \
  --output /tmp/teste.uaipack --dump-dir /tmp/teste-dump
```

Conteúdo da base sintética:
- BRA com 2 divisões de 4 clubes e SMR com 1 divisão de 2 (grupos e mata-mata);
- `MG.ces` e `SP.ces`;
- 8 clubes válidos no BRA e 2 no SMR.

Casos de borda:
- `vid` 184;
- elenco sem goleiro;
- `tid` repetido e `tid` 0;
- `hash` 0 e `hash` 10.

Arquivos corrompidos:
- assinatura errada;
- `.ban` truncado;
- raiz que não é objeto;
- `.cfg` com lixo;
- `.ces` truncado.

## Com a instalação real do usuário

Nunca copie arquivos do Brasfoot para o repositório: são dados de terceiros.

```bash
UAIFOOT_BRASFOOT_DIR=~/Downloads/AP cargo test -p data-builder --test brasfoot_fixtures -- --ignored base_real
# outros países: UAIFOOT_BRASFOOT_PAISES=BRA,ARG
# ou direto:
cargo run --release -p data-builder -- inspect --input ~/Downloads/AP
cargo run --release -p data-builder -- brasfoot --input ~/Downloads/AP --output /tmp/bra.uaipack --countries BRA
```

Resultado na base desta máquina (`~/Downloads/AP`, uma base da comunidade, com 8.396 `.ban`, 224 `.cfg` e 27 `.ces`):
- **`inspect`:** 1 arquivo ignorado (`forge_can.ban`, com assinatura inválida) e 4 avisos de elenco inválido, em cerca de 1,3 s;
- **`--countries BRA`:** 830 clubes, 4 competições e 35 MB, em cerca de 1,5 s;
- **todos os países com `--no-assets`:** 8.396 clubes, 518 competições e 179 MB, em cerca de 2,4 s. Os dois packs passam no validador.

## O que está validado e o que falta

| Item | Estado | Onde |
|---|---|---|
| I1: 23 campos do `.cfg` | **Falta.** A fórmula de grupos e mata-mata é descartada sem aviso | `i1_cfg_completo_vira_fases_ou_aviso` (ignorado) |
| I2: `.ces` vira estadual | **Falta.** Só gera o mapa id → UF | `i2_ces_gera_estaduais` (ignorado) |
| I3: arquivos com erro no resumo | Validado (`.ban`, `.cfg` e `.ces`, no `inspect` e no `brasfoot`) | `inspect_reporta_corrompidos_e_avisos` |
| I4: aviso de `vid` ≠ 185 e elenco 1+11 | Validado. O elenco é completado com jogadores gerados | idem |
| I5: força com divisão e país | **Falta.** Mesmo nível dá o mesmo atributo em qualquer país | `i5_forca_do_pais_pesa` (ignorado) |
| I6: `hash` como faixa de potencial e 0 como desconhecido | Validado | `importa_valida_e_aplica_patch` |
| I7: `tid` como id estável (`bf<tid>`); repetido ou 0 vira `j<seq>` | Validado | idem |
| I8: seleções só com imagens | Comportamento atual (não há o que ler) | — |
| I9: 224 países e 8.396 clubes | Confirmado na base da comunidade desta máquina. A base original tem só `BRA.cfg` e `ESP.cfg` | execução real acima |
| I10: escudos e camisas de reserva | Validado: sem PNG, gera escudo e camisa padrão | `importa_valida_e_aplica_patch` |
| 17.2: novo `pack_id`, base intacta, saída determinística | Validado no patch feito à mão do teste | idem |
| 17.2: `data-builder patch`, hash da base, cadeia e `report.json` | **Falta**, porque o subcomando não existe | `patch_pelo_data_builder` (ignorado) |
| 17.2: `export-csv`, `import-csv` e `uaifoot pack unpack` | **Falta** | `csv_ida_e_volta` (ignorado) |

O `data-builder` hoje só tem os subcomandos `sample`, `inspect` e `brasfoot`, este com a opção `--dump-dir`, que já faz as vezes de um unpack.
