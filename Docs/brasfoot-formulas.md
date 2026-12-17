# Fórmulas do Brasfoot e o formato real (frente BF)

Decisão do usuário em 16/12/2026: usar os dados do Brasfoot, traduzidos para seguir o campeonato real, em todos os campeonatos.

A tradução fica em `crates/data-builder/src/formulas.rs`; as janelas do calendário, em `competitions.rs`. Os testes estão em `formulas/tests.rs` e em `tests/brasfoot_fixtures.rs`. Eles usam fixtures escritas à mão, e nada do Brasfoot entra no repositório.

## Evidência

O Brasfoot não documenta os números de fórmula. Eles saem do próprio jogo: o `bf 26-27.exe` da instalação (`~/Downloads/Brasfoot/AP/`) é um JAR. As classes foram lidas com `javap -c`, sem executar nada:

| Classe | O que mostra |
|---|---|
| `best.aq` (`sL`) | A tabela das fórmulas do estadual: `int[11][5]` |
| `best.w` | A montagem dos estaduais: clubes por divisão, mínimo de 6 clubes, `doisTurnos`, rebaixados, `jogosDentroGrupo = false` nas fórmulas 7 e 10, grupos padrão do Paulista |
| `est.ConfigEstadualType` | `getFinaisIdaVoltaFormatado`: o valor 2 vira ida e volta, por rodada |
| `best.Z` | O `.cfg` vira `LoadLigaOptions`. A `formula` vira `numeroTurnos`; o `nRebaixados` passa a 2 com até 10 clubes; `rebaixadosDireto` |
| `f.s` | O motor de liga: turnos pelo tamanho, códigos especiais 1020 e 1068, classificados por grupo e melhores terceiros (`yR`), confronto contra os outros grupos (`best.t`) |
| `f.B` (`BQ`, `BK`, `setVagasSobemPeloMataMata`) | O playoff de acesso: 4 clubes logo abaixo do acesso direto; com 1 vaga, semifinal e final; com 2, só a semifinal. Valores fora de 0 a 2 viram 0. Só nas divisões abaixo da elite |
| `f.B` | A 2ª fase da Série C (1020): 8 clubes em 2 grupos, 1 por grupo à final |
| `f.z` | O mata-mata: `duasVoltasMataMata[0]` é a **primeira** rodada |

O Mega-Patch (`Brasfoot-Mega-Patch-2026.6.40-linux-x64`) é só um atualizador. Ele baixa o patch do GitHub e não traz documentação das fórmulas. Não foi executado.

## Estaduais (`conf_estadual/<UF>.ces`)

Campos: `id` (estado), e por divisão `divisao`, `formula`, `desempate`, `nRebaixados` e `finaisIdaVolta`. Os campos do `.ces` têm este significado:

- `finaisIdaVolta`: um valor por rodada do mata-mata, da primeira à final. O valor 2 é ida e volta; os outros, jogo único.
- `nRebaixados`: o Brasfoot **ignora**. Os rebaixados saem da fórmula (`sL[f][4]`).
- `desempate`: 0 põe as vitórias antes do saldo e 1 põe o saldo antes das vitórias. Essa interpretação já existia no importador e não foi conferida no bytecode.

A montagem segue `best.w`. Os clubes do estado, do mais forte ao mais fraco, enchem as divisões na ordem, cada uma com os clubes da sua fórmula. A divisão só existe se sobram **6 clubes ou mais**. Se o estado tem menos clubes que a fórmula pede, o Brasfoot usa a de 6 clubes: turno e returno e final.

| Fórmula | Brasfoot (`sL`) | Fases no UaiFoot | Onde está no `.ces` |
|---|---|---|---|
| 0 | 6 clubes, turno e returno, final dos 2 primeiros, 2 caem | `L6r F2` | AC1–4, divisões de baixo de quase todos |
| 1 | 8 clubes, turno e returno, semifinal e final, 2 caem | `L8r K4` | AL1 AM1 AP1 MA1 PE1 PI1 RN1 RO1 TO1… |
| 2 | 10 clubes, turno único, semifinal e final, 2 caem | `L10u K4` | BA1 CE1 DF1 ES1 MS1 MT1 PB1 RR1 SE1… |
| 3 | 11 clubes, turno único (1 de folga por rodada), semi e final | `L11u K4` | MT2 SE4 |
| 4 | 12 clubes, turno único, semifinal e final, 2 caem | `L12u K4` | GO1 MG1 PA1 PR1 RJ1 RS1 SC1… |
| 5 | 12 clubes, turno único, quartas, semi e final | `L12u K8` | MG4 PE4 |
| 6 | 14 clubes, turno único, quartas, semi e final | `L14u K8` | (não usada) |
| 7 | 16 clubes em 4 grupos de 4; cada um enfrenta os 12 dos outros grupos; 2 por grupo às quartas | `G4x4o` (contra os outros grupos, 12 rodadas), `K8` | (SP1 pelo formato real) |
| 8 | 16 clubes, turno único, semifinal e final | `L16u K4` | (não usada) |
| 9 | 16 clubes, turno único, quartas, semi e final | `L16u K8` | RJ3 RS2 SP1–4 |
| 10 | 20 clubes em 4 grupos de 5, contra os outros grupos, 2 por grupo às quartas, **4 caem** | `G4x5o` (15 rodadas), `K8` | RJ4 |
| 100 (do UaiFoot) | 12 clubes em 3 grupos de 4, contra os outros grupos (8 jogos); os 3 líderes e o melhor 2º à semifinal, 2 caem | `G3x4o`, `K4` | (MG1 pelo formato real) |

`L12u` é uma liga de 12 em turno único, `L8r` uma liga com returno, `G4x4` 4 grupos de 4 (`o`: contra os outros grupos), `K8` um mata-mata de 8 e `F2` uma final.

### Contra os outros grupos (`Pairing::OtherGroups`, frente FC)

O clube enfrenta uma vez (ou duas, com returno) cada clube dos **outros** grupos e nenhum do próprio. A classificação continua por grupo. O pareamento, em `crates/core/src/competitions/groups.rs`, é um rodízio pelo método do círculo:

- com número par de grupos, os grupos são as unidades do círculo: `g - 1` blocos de `n` rodadas, e ninguém folga (Paulista: 3 × 4 = 12 rodadas);
- com número ímpar de grupos e tamanho par, as unidades são as metades dos grupos, e sai a rodada do círculo que junta as metades do mesmo grupo: `(g - 1) × n` rodadas, sem folga (Mineiro: 8 rodadas);
- com grupos e tamanho ímpares, os grupos e uma unidade fantasma: `g × n` rodadas, e quem cai com a fantasma folga (pede `folga_prevista`).

Cada encontro de duas unidades de `m` clubes vira `m` rodadas em que o `i`-ésimo de uma enfrenta o `(i + s)`-ésimo da outra. O mando alterna a cada rodada dentro do encontro, o lado troca a cada bloco e um sorteio da fase inverte tudo. Com tamanho par, cada clube tem tantos jogos em casa quanto fora, com diferença de no máximo 1. O número de rodadas sai de `GroupsDef::rodadas`, e o alocador do calendário o usa como as outras fases.

### Grupos dos estaduais (frente S7)

O Brasfoot não sorteia os grupos. O `f.s.j` recebe os clubes do mais forte ao mais fraco e põe o `k`-ésimo no grupo `k mod g`, como potes. O UaiFoot faz o mesmo com `GroupConstraint::potes`, pela ordem dos participantes, nas fórmulas 7, 10 e 100.

O Paulista tem os grupos padrão (`best.w.z`, ligado por padrão em `est.Options.usaGrupoPadraoEstadual`): uma lista fixa de 16 clubes (`best.aq.sO`), os grupos A a D em blocos de 4, que só vale quando os 16 estão em SP. Nesse caso, eles são a 1ª divisão, seja qual for a força. O importador procura os 16 pelo nome do `.ban` (`PAULISTA_GRUPOS` em `formulas.rs`) e põe os participantes numa ordem em que os potes dão os mesmos grupos. Nas temporadas seguintes, com acesso e rebaixamento, os participantes vêm da classificação, e os grupos saem por potes pela campanha.

As regras abaixo valem para todos os estaduais:

- **Mata-mata com modos diferentes por rodada.** O motor joga um só modo por fase. Cada rodada que muda de modo vira um `Playoff` de uma rodada, e o trecho final vira `Knockout` ou `Final`. Exemplo: quartas em jogo único e semifinal e final em ida e volta dão `P8u K4v`.
- **Acesso e rebaixamento entre as divisões do estado.** Valem a `renovacao` e as zonas de rebaixamento. Caem os últimos da tabela e sobem os primeiros da tabela da divisão de baixo.
- **Nome real.** "Campeonato Mineiro", "Campeonato Paulista", "Campeonato Carioca", "Campeonato Gaúcho", "Campeonato Potiguar" e assim por diante, pelo gentílico. As divisões de baixo ficam como "Campeonato Mineiro - 2ª Divisão".
- **Janela.** Do dia 15/01 ao 29/03, antes da 1ª data nacional (01/04). As janelas são da frente CA.

### Formato real que substitui o arquivo

| Estado | Arquivo | Real (aplicado) | Por quê |
|---|---|---|---|
| SP, 1ª divisão | fórmula 9: 16 clubes em tabela única, quartas, semi e final em ida e volta | fórmula 7: 4 grupos de 4 contra os outros grupos (12 jogos), 2 por grupo; quartas e semifinal em jogo único, final em ida e volta | É o Paulistão. O próprio Brasfoot tem a fórmula 7 com os grupos padrão do Paulista (`isUsaGrupoPadraoEstadual`) |
| MG, 1ª divisão | fórmula 4: 12 clubes em tabela única, semi e final | fórmula 100: 3 grupos de 4 contra os outros grupos (8 jogos), os líderes e o melhor 2º à semifinal; semi e final em ida e volta | É o Mineiro real. O Brasfoot não tem a fórmula; o UaiFoot a define (`FORMULA_MINEIRO`) |

### Comparação com o real (2025/2026)

| Campeonato | Brasfoot | UaiFoot agora | Real | Diferença que fica |
|---|---|---|---|---|
| Paulista | 9 (16, tabela única) | 4 grupos de 4 contra os outros grupos (12 jogos), quartas, semi e final | 16 clubes em 4 grupos, 12 jogos contra os outros grupos, quartas e semi em jogo único, final em ida e volta | Bate. Os grupos são os padrão do Brasfoot (`best.aq.sO`) quando os 16 clubes estão no estado; senão, por potes |
| Mineiro | 4 (12, tabela única, top 4) | `G3x4o K4` | 12 clubes em 3 grupos de 4, 8 jogos contra os outros grupos; os líderes e o melhor 2º vão à semifinal; semi e final em ida e volta | Bate. Os grupos saem por potes (do mais forte ao mais fraco), como no Brasfoot |
| Carioca | 4 | `L12u K4` | 12 clubes; Taça Guanabara em turno único; os 4 primeiros à semifinal, depois a final | Bate na estrutura |
| Gaúcho | 4 | `L12u K4` | 12 clubes, turno único e mata-mata | Bate na estrutura. **Ambíguo:** o número de classificados mudou entre os anos (4 ou 8) |
| Paranaense, Catarinense, Goiano | 4 | `L12u K4` | 12 clubes, turno único e mata-mata (em alguns anos, com quartas) | **Ambíguo** pela mesma razão. Fica o do Brasfoot |
| Baiano, Cearense e outros de 10 | 2 | `L10u K4` | 10 clubes, turno único, semi e final | Bate |

O Paulista e o Mineiro usam o pareamento contra os outros grupos (frente FC, 17/12/2026), que muda o formato do save (variante nova de `Pairing`).

## Ligas nacionais (`conf_ligas_nacionais/<PAIS>.cfg`)

Campos e o que fazem no Brasfoot (`best.Z`, `f.s`):

| Campo | No Brasfoot | No UaiFoot |
|---|---|---|
| `nTimes`, `divisao`, `nome`, `nomeDivisao` | Tamanho e nome | Igual (até 80 clubes). No Brasil, "Brasileiro Série A" a "D" (frente CA, `nome_nacional`) |
| `formula` | É o `numeroTurnos`. Só vale nas ligas sem grupos de 10, 12 e 14 clubes | Veja os turnos abaixo |
| `doisTurnos` | **Ignorado nas ligas nacionais**: o `f.s` recalcula os turnos pelo tamanho | Ignorado. Antes virava uma nota errada de "campeão por turno" |
| Turnos pelo tamanho | 26, 28, 30 e 36 clubes: turno único. 8 clubes: 4 turnos. 10 clubes: 4 turnos (`formula` 2 dá 2 e 3 dá 3). 12 e 14 clubes: 3 turnos (`formula` 2 dá 2). O resto: 2 turnos | 1 ou 2 turnos jogam numa fase. 3 e 4 turnos viram uma 2ª fase que soma os pontos (`zera_pontos = false`) |
| `nGrupos`, `jogosDentroGrupo` | Grupos sempre em turno e returno; `false` joga contra os outros grupos | `Groups` dentro do grupo, ou contra os outros grupos (`OtherGroups`), com qualquer número de grupos |
| `numeroTimesMataMata` | **Por grupo** quando há grupos (e não `classificaPeloGeral`). Os melhores terceiros somam +2 com 3 grupos, +4 com 6, +8 com 12 e +15 com 17 | Igual. Antes era tratado como total |
| `duasVoltasMataMata` | Ida e volta por rodada, da 1ª à final | `Playoff`/`Knockout`/`Final` por trecho de mesmo modo |
| `rebaixadosDireto`, `nRebaixados` | Quantos caem; até 10 clubes, no máximo 2 | Zonas e `renovacao` |
| `rebaixadoPeloGrupo` | Rebaixamento por grupo ou pela tabela geral | Por grupo; com `false`, nota |
| `classificaPeloGeral` | Classificação pela tabela geral | Nota; fica por grupo |
| `vagasSobemPeloMataMata`, `duasVoltasMataMataSobe` | Acesso por playoff (Championship, Serie B, Ligue 2…, 13 ligas) | Playoff de acesso: veja abaixo |
| `playoffRebaixamento`, `duasVoltasplayoffReb` | Playoff de rebaixamento | Nota (nenhum `.cfg` usa) |
| `valido`, `versaoArquivo` | Metadados do editor | Ignorados |

### Códigos especiais

| Código | Onde | Brasfoot | UaiFoot (real) |
|---|---|---|---|
| `numeroTimesMataMata = 1020` | Série C (BRA, div. 3) | 20 clubes em turno único; os 8 primeiros em 2 grupos de 4, turno e returno; os líderes vão à final | Igual ao real: `L20u`, `G2x4` com ida e volta, `F2` em ida e volta. Sobem os 2 primeiros de cada grupo; caem os 4 últimos da 1ª fase |
| `nTimes = 68` | Série D e 6 ligas de 4ª divisão (ALE, FRA, NIC, TAI, TUR, VEN) | Os 8 mais fracos jogam uma prévia em ida e volta (passam 4), e os 64 vão a 8 grupos de 8 com 4 por grupo no mata-mata | Brasil, pela Série D real: prévia, **16 grupos de 4** em turno e returno, os 2 primeiros ao mata-mata de 32 em ida e volta; **sobem os 4 semifinalistas**. Nos outros países, o do Brasfoot |

### Playoff de acesso (frente FC)

Com `vagasSobemPeloMataMata` = `v` (1 ou 2) e `s` vagas de acesso pela pirâmide, sobem `s - v` direto pela tabela, e os 4 seguintes (posições `s - v + 1` a `s - v + 4`) jogam o playoff, fases depois da tabela (e do mata-mata do título, se houver):

- `v = 1`: semifinal e final; o campeão sobe. Exemplo, o Championship (24 clubes, 3 sobem, `duasVoltasMataMataSobe = [true, false]`): `L24r P4v F2u`, com o 1º e o 2º direto e o campeão do playoff entre o 3º e o 6º;
- `v = 2`: só a semifinal (`Playoff` de 4); os 2 vencedores sobem.

O modo de cada rodada vem de `duasVoltasMataMataSobe`, como no mata-mata do título. Não há nada novo no core: o playoff é feito das fases eliminatórias que já existem. A ordem final da divisão (veja abaixo) põe o acesso direto, o campeão (ou os vencedores), os eliminados e o resto da tabela. A `renovacao` da divisão de cima recebe o campeão na virada, junto do acesso direto, e o vice e os semifinalistas eliminados ficam. Sem lugar para o playoff antes da zona de rebaixamento, a divisão sobe direto pela tabela, com nota. Na elite (sem acesso), o campo é ignorado, como no Brasfoot.

A ordem final de cada divisão é feita de peças de fases (`formulas::Peca`), e a `renovacao` sai dela. Por isso o acesso da Série C vem do quadrangular, o da Série D vem do mata-mata, e quem fica é o resto, sem repetir clube.

## Copas nacionais, regionais e continentais

O Brasfoot **não tem arquivo de configuração** para as copas. A Copa do Brasil, as copas dos outros países, a Copa do Nordeste, a Copa Verde, o Rio-São Paulo, a Libertadores, a Sul-Americana, as copas da Uefa, da Concacaf, da CAF, da AFC e da OFC, o Mundial e as supercopas estão no código (`f.s`, `var0` 1801–1805, 4005, 9001–9501, 12005, 14001–14403…). Não há fórmula para traduzir:

- **Continentais:** o importador gera uma copa por confederação com as vagas das ligas de elite (frente M2): Libertadores, Liga dos Campeões e as das outras confederações.
- **Copa do Brasil e as copas nacionais dos outros países:** **não são importadas** hoje. Ficam como pendência na seção 7 de `Docs/pendencias.md`: montar a Copa do Brasil real (com as vagas dos estaduais pelo `StateQualifiers` e do ranking) no pack importado. Ela joga no meio de semana, nas datas da frente CA.

## Troféus (`trofeus/`)

São 296 PNGs, com estes nomes:

- `tr_nacional_<PAIS>[_dN]`: a taça da liga nacional (sem sufixo ou `_d1` é a elite);
- `tr_estadual_<UF>[_dN]`: a taça do estadual;
- `tr_copa_<PAIS>` e `tr_supercopa_<PAIS>`: as copas nacionais;
- os torneios pelo nome: `tr_libertadores`, `tr_sulamericana`, `tr_ligacampeoes`, `tr_ligaeuropa`, `tr_conference`, `tr_ligaconcacaf`, `tr_ligacaf`, `tr_ligaafc`, `tr_ligaofc`, `tr_copanordeste`, `tr_copaverde`, `tr_riosaopaulo`, `tr_mundial` e as de seleções;
- os genéricos: `tr_nacionalgenerico`, `tr_estadualgenerico`, `tr_copa` e `tr_supercopa_generico`.

O importador liga cada competição à sua taça, sem diferenciar maiúsculas de minúsculas, e a grava em `assets/trofeus/<competicao>.png`. O validador do pack confere que a competição existe.

Os genéricos do Brasfoot não entram. Uma competição sem taça própria fica com o troféu padrão do jogo. O resumo da importação diz quantas competições têm taça e quantas ficaram com o padrão.

## Ambiguidades

- `desempate`: a leitura 0/1 vem de antes e não foi conferida no bytecode.
- Estaduais de 12 clubes em que o número de classificados mudou entre as temporadas reais (Gaúcho, Paranaense, Catarinense): fica o do Brasfoot.
- No Brasfoot, as divisões do estadual são remontadas todo ano pela força. No UaiFoot, há acesso e rebaixamento entre elas, pela tabela da 1ª fase.
- O rebaixamento num estadual com grupos (fórmulas 7, 10 e 100) vem dos piores de cada grupo, na ordem da campanha. O Paulista real rebaixa os 2 piores na classificação geral.
- Playoff de acesso com grupos (League Two, Tercera División, frente S7): o acesso direto, os 4 do playoff e o rebaixamento saem da tabela geral (`GroupsDef::classificacao_geral`), como no Brasfoot. A tabela fica sem faixa por grupo.
- `nome`/`nomeDivisao` trocados em alguns `.cfg` (PER div. 4, VEN div. 4): o nome sai como veio.
