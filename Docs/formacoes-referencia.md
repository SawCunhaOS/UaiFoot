# Formações: referência real e conferência do campo

Pesquisa pedida pelo usuário: como o 4-3-3 e as demais formações do jogo ficam de verdade no campo, e se o que a UI desenha está certo. São comparadas três fontes: o desenho atual (`feat/ui-bevy`, `game/src/pitch.rs` e `game/src/screens/lineup.rs`), a frente F em curso (`77f996b` e o `wip` `0a5f196` da `worktree-agent-a1aaacea96c40dc3c`) e o protótipo (`Docs/prototipo-telas/gerador/screens.py` e os PNGs).

## 1. Convenções

- **Grade normalizada (referencial de quem ataca):** `x` vai de 0 a 100, da própria linha de fundo até a do adversário. `y` vai de 0 a 100, da lateral esquerda até a direita, vistas por quem ataca. LE, PE e o ALA da coluna 0 ficam com `y < 50`; LD, PD e o ALA da coluna 4, com `y > 50`.
- **Campo:** IFAB, Lei 1 ([The Field of Play](https://www.theifab.com/laws/latest/the-field-of-play/)): comprimento de 90 a 120 m (100 a 110 m em jogo internacional), largura de 45 a 90 m (64 a 75 m), grande área com 16,5 m de profundidade e 40,32 m de largura, pequena área com 5,5 m e marca do pênalti a 11 m. A FIFA recomenda 105 x 68 m ([Stadium Guidelines 5.3](https://inside.fifa.com/en/innovation/stadium-guidelines/technical-guidelines/stadiums-guidelines/pitch-dimensions-and-surrounding-areas)). Em 105 x 68, a grande área vai até `x` = 15,7 e ocupa `y` de 20,4 a 79,6. A marca do pênalti fica em `x` = 89,5, e a pequena área começa em `x` = 94,8.
- **Grade do pack** (`data/sample/regras/padrao.ron`, igual em `data/mini`): `grade[row][col]` tem 6 linhas (`row` 0 junto ao próprio gol) e 5 colunas (`col` 0 à esquerda de quem ataca). A linha 0 repete a 1 (`LE ZAG ZAG ZAG LD`) e nenhuma formação a usa. O goleiro fica fora da grade. Nesta nota, as células vêm escritas como `(col,row)`.

```
row 5: PE  CA  CA  CA  PD
row 4: PE  SA  MEI SA  PD
row 3: ALA MC  MC  MC  ALA
row 2: ALA VOL VOL VOL ALA
row 1: LE  ZAG ZAG ZAG LD
row 0: LE  ZAG ZAG ZAG LD
```

## 2. As formações do jogo

O jogo tem as mesmas 8 formações no pack de exemplo e no mini. O `core` não inventa outras: `tactics.rs` só lê `regras.tatica.formacoes`, e a primeira da lista, o 4-3-3, é a da escalação automática. A postura existe (`Retranca`, `Defensiva`, `Equilibrada`, `Ofensiva`, `TudoAoAtaque`). No motor ela só muda pesos de setor (`posturas` em `padrao.ron`); no campo ao vivo ela empurra o bloco (`posture_shift`: −8, −4, 0, +4, +8 em `x`).

| Formação | Defesa | Meio | Ataque | Variante real que a grade representa |
|---|---|---|---|---|
| 4-3-3 | LE(0,1) ZAG(1,1) ZAG(3,1) LD(4,1) | VOL(2,2) MC(1,3) MEI(2,4) | PE(0,5) CA(2,5) PD(4,5) | **Assimétrica.** Um volante, um meia central pela esquerda e um meia ofensivo **no corredor central**, logo atrás do CA. Não é o 4-1-2-3 clássico (volante e dois "8" simétricos) nem o 4-2-1-3 (dois volantes e um "10"). O meio-direito fica vazio. Ver §5.1. |
| 4-4-2 | 4 em linha | ALA(0,3) MC(1,3) MC(3,3) ALA(4,3) | CA(1,5) CA(3,5) | 4-4-2 em linha, com os meias abertos marcados como ALA (o jogo não tem ME/MD). |
| 4-2-3-1 | 4 em linha | VOL(1,2) VOL(3,2) / PE(0,4) MEI(2,4) PD(4,4) | CA(2,5) | 4-2-3-1 clássico: dupla de volantes, um "10" e dois pontas. |
| 3-5-2 | ZAG(1,1) ZAG(2,1) ZAG(3,1) | ALA(0,2) VOL(2,2) ALA(4,2) / MC(1,3) MC(3,3) | CA(1,5) CA(3,5) | 3-5-2 com um volante e dois "8". Os alas ficam na linha do volante. |
| 5-3-2 | LE(0,1) ZAG×3 LD(4,1) | MC(1,3) MC(2,3) MC(3,3) | CA(1,5) CA(3,5) | Linha de 5 com laterais (não alas) e meio em linha. É o 3-5-2 sem a bola. |
| 4-5-1 | 4 em linha | VOL(2,2) / ALA(0,3) MC(1,3) MC(3,3) ALA(4,3) | CA(2,5) | Na prática é um 4-1-4-1 com os abertos na linha dos meias. |
| 4-1-4-1 | 4 em linha | VOL(2,2) / PE(0,4) MC(1,3) MC(3,3) PD(4,4) | CA(2,5) | 4-1-4-1 com pontas um pouco à frente dos meias. |
| 3-4-3 | ZAG×3 | ALA(0,3) MC(1,3) MC(3,3) ALA(4,3) | PE(0,5) CA(2,5) PD(4,5) | 3-4-3 com alas e dois pontas. |

## 3. Pesquisa: como ficam no campo

### 3.1 Fontes táticas (linhas, corredores, variantes, com e sem a bola)

- **4-3-3.** Três meias, em geral um volante ("pivô único") atrás de dois "8", e um trio na frente. Os pontas dão a largura no último terço e prendem a linha de 4. Os laterais sobem para criar superioridade. Os meias se escalonam em alturas diferentes, e sem a bola o trio desliza de um lado para o outro. Fontes: [Coaches' Voice, formações](https://learning.coachesvoice.com/cv/formations-football-tactics-explained-best-most-used/), [Coaches' Voice, 4-3-3](https://learning.coachesvoice.com/cv/4-3-3-formation-klopp-arteta-xavi/) e [Premier League, 4-3-3: five key points](https://www.premierleague.com/en/news/4243812). A variante com dois volantes e um "10" é o 4-2-1-3, que na prática é o 4-2-3-1 ([FourFourTwo, double pivot](https://www.fourfourtwo.com/us/features/football-tactics-double-pivot-midfield)). **A definição do jogo não é nenhuma das duas** (ver §5.1). O protótipo (telas 08 e 47) desenha o 4-1-2-3 clássico.
- **4-4-2.** Duas linhas de 4 compactas que deslizam juntas e dois atacantes que recuam para fechar o meio ([Coaches' Voice](https://learning.coachesvoice.com/cv/formations-football-tactics-explained-best-most-used/)). Os dois centrais e os dois atacantes jogam próximos do eixo (ver dados).
- **4-2-3-1.** Dupla de volantes, um "10" que recua para o meio e laterais que sobem juntos ([Coaches' Voice](https://learning.coachesvoice.com/cv/formations-football-tactics-explained-best-most-used/)).
- **3-5-2 e 5-3-2.** Três zagueiros, alas que dão toda a largura e dois atacantes. Sem a bola, os alas recuam e a linha de 3 vira de 5 ([Coaches' Voice](https://learning.coachesvoice.com/cv/formations-football-tactics-explained-best-most-used/)). Assim, o 5-3-2 é o mesmo time sem a bola.
- **3-4-3.** Alas no corredor e pontas que podem fechar como "10" pelos lados; sem a bola, linha de 5 ([Coaches' Voice](https://learning.coachesvoice.com/cv/formations-football-tactics-explained-best-most-used/), [Premier League, 3-4-3](https://www.premierleague.com/en/news/4244194)).
- **4-1-4-1 e 4-5-1.** Um volante fixo protege a zaga e quatro jogadores formam a linha do meio. As duas são o mesmo sistema com alturas um pouco diferentes ([Premier League, 4-1-4-1](https://www.premierleague.com/en/news/4243851), [Premier League, 4-5-1](https://www.premierleague.com/en/news/4244158)). Os dados abaixo confirmam isso: os provedores rotulam as duas quase igual.
- **Compactação.** Times profissionais jogam com cerca de 37 a 38 m de comprimento (do último defensor ao jogador mais avançado) e 44 a 48 m de largura ([Gonçalves et al., PLoS One 2019](https://pmc.ncbi.nlm.nih.gov/articles/PMC6705862)). Em 105 x 68, isso dá cerca de 36 unidades de `x` e 65 a 70 de `y`.

Não consultei diretamente "Inverting the Pyramid" (J. Wilson, 2008) nem a Spielverlagerung. As faixas numéricas abaixo vêm dos dados, não desses textos.

### 3.2 Mapas médios de posição (dados abertos StatsBomb)

As faixas numéricas foram medidas nos **dados abertos da StatsBomb** ([github.com/statsbomb/open-data](https://github.com/statsbomb/open-data); *data provided by StatsBomb*): 708 jogos (Premier League 2015/16, Copas de 2018 e 2022, Euros de 2020 e 2024, Copa América 2024, Bundesliga 2023/24 e Ligue 1 2022/23). O método:

1. A formação e a função de cada titular vêm do evento `Starting XI`.
2. Para cada time, usei os eventos com local de cada jogador **até a primeira troca, mudança tática ou expulsão**, nos dois tempos. A StatsBomb já normaliza tudo para "ataca da esquerda para a direita" em 120 x 80, com `y` 0 na esquerda de quem ataca. Converti com `x/1,2` e `y/0,8`.
3. Tirei a média por jogador e por jogo (mínimo de 15 eventos). A faixa aceitável é o intervalo **p10 a p90** dessas médias. "n" é o número de jogador-jogo.
4. Correspondência com o jogo: LE↔Left Back, ZAG↔Center Backs, VOL↔Defensive Midfield, MC↔Center Midfield, MEI↔Attacking Midfield, PE/PD↔Left/Right Wing (ou Midfield no 4-1-4-1), ALA↔Wing Back (ou Left/Right Midfield no 4-4-2 e no 4-5-1), CA↔Forward. O 4-5-1 soma as amostras do `451` e do `4141`, porque os rótulos são os mesmos. O 5-3-2 não tem amostra própria (a StatsBomb rotula linha de 5 com alas como `352`) e usa o 3-5-2.

**Limitação:** a média é tirada de eventos com a bola, como os "average position" da Opta, e não de rastreamento contínuo. Ela puxa um pouco para a frente quem toca na bola avançado (laterais, alas). A distância entre o zagueiro e o centroavante, cerca de 33 unidades ≈ 35 m, confere com o comprimento de time medido por rastreamento (37 a 38 m), então a escala serve.

**Resultado geral (média das funções):** GOL `x` 8 [5 a 11]. Zagueiros 31 a 37. Laterais e alas 46 a 52, **à frente dos zagueiros, na altura do volante**. Volante 43 a 48, meias 47 a 54, abertos e pontas 57 a 62, CA 64 a 67. No corredor: laterais `y` 13 a 16 (e 84 a 87); **pontas e meias abertos 26 a 33 (e 67 a 75), por dentro do lateral**; dupla de zaga 32 a 34 (66 a 68); zaga de 3 em 24, 51 e 77; dupla de centrais do 4-4-2 em 45 e 55; **dupla de atacantes em 43 a 48 e 52 a 58, quase no eixo**.

**Postura (placar):** quando o time está vencendo, o `x` médio de todos os eventos de linha cai 2,5 em relação ao empate (mediana −2,3; n = 673 jogos-time). Quando está perdendo, sobe 3,0 (mediana +2,9; n = 685). Um nível de postura vale, portanto, cerca de ±3 no bloco. O `posture_shift` do jogo (±4 por nível, ±8 no extremo) fica na ordem certa. Na vida real a defesa sobe e desce mais que o ataque; aceitar de 2 a 5 por nível.

## 4. Comparação por formação

Cada célula traz o `(x, y)` normalizado da fonte, seguido do resultado: `ok`; `x -N` ou `y +N` (fora da faixa, e por quanto); `LADO TROCADO`; `SOBREPOSTO`. Os critérios de sobreposição são os da frente F. Ao vivo, discos de 26 px a menos de 29 px num campo de 720 x 410. Na Tática, etiquetas de 80 x 62 px que se cobrem num campo de 470 x 680. As fontes são lidas assim:

- **atual vivo:** `pitch.rs` (`feat/ui-bevy`): `x = 14 + 9·row`, `y = (col+0,5)·20`, GOL em `x` 5.
- **atual Tática:** `lineup.rs`: `top = (5,5 − row)/7`, logo `x = (1,5 + row)/7·100`; `y` como acima; GOL em 7.
- **F vivo:** `Spread LIVE`: GOL em 5, linhas de 12 a 64 (passo 10,4), corredores de 20 a 80 (passo 15).
- **F Tática:** `Spread TACTICS`: GOL em 10, linhas de 14 a 80 (passo 13,2), corredores de 15 a 85 (passo 17,5).
- **protótipo Tática (08 e 47):** `P` e `FIT_POS` de `screens.py`. **protótipo vivo (26 e 64):** `home_p` e `hp`. Só existe protótipo do 4-3-3.

Nas colunas de **Tática**, `x` é só informativo: a prancheta vertical é esquemática e estica as linhas, como no protótipo. Ali só se cobra `y`, o lado e a ordem das linhas (§6.2). Nas colunas **ao vivo**, `x` e `y` são cobrados.

#### 4-3-3

| Função (col,row) | Real: x médio [faixa] | Real: y médio [faixa] | n | atual vivo | atual Tática | F vivo | F Tática | protótipo Tática | protótipo vivo |
|---|---|---|---|---|---|---|---|---|---|
| ZAG (1,1) | 34 [26-42] | 32 [25-38] | 168 | (23, 30) x -3 | (36, 30) ok | (22, 35) x -4 | (27, 32) ok | (22, 38) ok | (18, 42) x -8, y +4 |
| ZAG (3,1) | 34 [26-41] | 66 [59-74] | 167 | (23, 70) x -3 | (36, 70) ok | (22, 65) x -4 | (27, 68) ok | (22, 62) ok | (18, 60) x -8 |
| LD (4,1) | 49 [39-61] | 86 [81-91] | 168 | (23, 90) x -16 | (36, 90) ok | (22, 80) x -17, y -1 | (27, 85) ok | (26, 85) ok | (20, 82) x -19 |
| LE (0,1) | 50 [38-62] | 14 [9-18] | 166 | (23, 10) x -15 | (36, 10) ok | (22, 20) x -16, y +2 | (27, 15) ok | (26, 15) ok | (20, 20) x -18, y +2 |
| VOL (2,2) | 45 [37-53] | 50 [41-59] | 161 | (32, 50) x -5 | (50, 50) ok | (33, 50) x -4 | (40, 50) ok | (40, 50) ok | (32, 50) x -5 |
| MC (1,3) | 53 [45-61] | 35 [25-46] | 163 | (41, 30) x -4 | (64, 30) ok | (43, 35) x -2 | (54, 32) ok | (53, 27) ok | (42, 32) x -3 |
| MEI (2,4) | 54 [45-63] | 64 [48-75] | 162 | (50, 50) ok | (79, 50) ok | (54, 50) ok | (67, 50) ok | (53, 73) ok | (42, 68) x -3 |
| PD (4,5) | 62 [50-71] | 73 [59-86] | 162 | (59, 90) y +4 | (93, 90) y +4 | (64, 80) ok | (80, 85) ok | (74, 85) ok | (60, 80) ok |
| PE (0,5) | 62 [53-71] | 28 [16-45] | 165 | (59, 10) y -6 | (93, 10) y -6 | (64, 20) ok | (80, 15) y -1 | (74, 15) y -1 | (60, 20) ok |
| CA (2,5) | 65 [57-73] | 49 [38-59] | 163 | (59, 50) ok | (93, 50) ok | (64, 50) ok | (80, 50) ok | (80, 50) ok | (66, 50) ok |

#### 4-4-2

| Função (col,row) | Real: x médio [faixa] | Real: y médio [faixa] | n | atual vivo | atual Tática | F vivo | F Tática |
|---|---|---|---|---|---|---|---|
| ZAG (1,1) | 32 [25-41] | 34 [27-41] | 180 | (23, 30) x -2 | (36, 30) ok | (22, 35) x -3 | (27, 32) ok |
| ZAG (3,1) | 33 [27-40] | 66 [58-73] | 180 | (23, 70) x -4 | (36, 70) ok | (22, 65) x -5 | (27, 68) ok |
| LD (4,1) | 47 [38-56] | 86 [81-91] | 179 | (23, 90) x -15 | (36, 90) ok | (22, 80) x -16, y -1 | (27, 85) ok |
| LE (0,1) | 46 [36-55] | 15 [10-19] | 181 | (23, 10) x -13 | (36, 10) ok | (22, 20) x -14, y +1 | (27, 15) ok |
| ALA (0,3) | 57 [48-65] | 26 [15-39] | 174 | (41, 10) x -7, y -5 | (64, 10) y -5 | (43, 20) x -5 | (54, 15) ok |
| MC (1,3) | 47 [39-54] | 45 [35-58] | 181 | (41, 30) y -5 | (64, 30) y -5 | (43, 35) ok | (54, 32) y -2 |
| MC (3,3) | 48 [41-54] | 55 [44-68] | 181 | (41, 70) y +2 | (64, 70) y +2 | (43, 65) ok | (54, 68) ok |
| ALA (4,3) | 58 [49-67] | 74 [65-84] | 172 | (41, 90) x -8, y +6 | (64, 90) y +6 | (43, 80) x -6 | (54, 85) y +1 |
| CA (1,5) | 64 [57-72] | 48 [38-59] | 179 | (59, 30) y -8 | (93, 30) y -8 | (64, 35) y -3 | (80, 32) y -6 |
| CA (3,5) | 64 [57-71] | 52 [41-63] | 182 | (59, 70) y +7 | (93, 70) y +7 | (64, 65) y +2 | (80, 68) y +4 |

#### 4-2-3-1

| Função (col,row) | Real: x médio [faixa] | Real: y médio [faixa] | n | atual vivo | atual Tática | F vivo | F Tática |
|---|---|---|---|---|---|---|---|
| ZAG (1,1) | 33 [27-40] | 33 [26-41] | 534 | (23, 30) x -4 | (36, 30) ok | (22, 35) x -5 | (27, 32) ok |
| ZAG (3,1) | 34 [27-41] | 67 [60-75] | 532 | (23, 70) x -4 | (36, 70) ok | (22, 65) x -5 | (27, 68) ok |
| LD (4,1) | 50 [40-58] | 86 [81-91] | 533 | (23, 90) x -17 | (36, 90) ok | (22, 80) x -18, y -1 | (27, 85) ok |
| LE (0,1) | 49 [40-59] | 14 [10-19] | 533 | (23, 10) x -17 | (36, 10) ok | (22, 20) x -18, y +1 | (27, 15) ok |
| VOL (1,2) | 48 [41-55] | 44 [33-55] | 399 | (32, 30) x -9, y -3 | (50, 30) y -3 | (33, 35) x -8 | (40, 32) y -0 |
| VOL (3,2) | 48 [41-56] | 55 [44-67] | 399 | (32, 70) x -9, y +3 | (50, 70) y +3 | (33, 65) x -8 | (40, 68) y +0 |
| PE (0,4) | 61 [53-69] | 27 [15-41] | 531 | (50, 10) x -3, y -5 | (79, 10) y -5 | (54, 20) ok | (67, 15) ok |
| MEI (2,4) | 60 [52-67] | 48 [35-62] | 533 | (50, 50) x -2 | (79, 50) ok | (54, 50) ok | (67, 50) ok |
| PD (4,4) | 61 [53-69] | 73 [60-85] | 528 | (50, 90) x -3, y +5 | (79, 90) y +5 | (54, 80) ok | (67, 85) ok |
| CA (2,5) | 67 [59-74] | 50 [39-61] | 526 | (59, 50) ok | (93, 50) ok | (64, 50) ok | (80, 50) ok |

#### 3-5-2

| Função (col,row) | Real: x médio [faixa] | Real: y médio [faixa] | n | atual vivo | atual Tática | F vivo | F Tática |
|---|---|---|---|---|---|---|---|
| ZAG (1,1) | 35 [26-44] | 24 [16-32] | 76 | (23, 30) x -3 | (36, 30) ok | (22, 35) x -4, y +3 | (27, 32) y +0 |
| ZAG (2,1) | 31 [21-39] | 51 [42-59] | 73 | (23, 50) ok | (36, 50) ok | (22, 50) ok | (27, 50) ok |
| ZAG (3,1) | 36 [27-45] | 77 [69-86] | 75 | (23, 70) x -4 | (36, 70) ok | (22, 65) x -5, y -4 | (27, 68) y -2 |
| ALA (0,2) | 49 [37-63] | 13 [9-19] | 70 | (32, 10) x -5 | (50, 10) ok | (33, 20) x -4, y +1 | (40, 15) ok |
| ALA (4,2) | 50 [39-63] | 87 [83-91] | 70 | (32, 90) x -7 | (50, 90) ok | (33, 80) x -6, y -3 | (40, 85) ok |
| VOL (2,2) | 44 [36-53] | 50 [41-59] | 75 | (32, 50) x -4 | (50, 50) ok | (33, 50) x -3 | (40, 50) ok |
| MC (1,3) | 50 [41-60] | 35 [25-48] | 73 | (41, 30) ok | (64, 30) ok | (43, 35) ok | (54, 32) ok |
| MC (3,3) | 51 [43-62] | 65 [52-77] | 73 | (41, 70) x -2 | (64, 70) ok | (43, 65) ok | (54, 68) ok |
| CA (1,5) | 61 [51-70] | 43 [29-55] | 76 | (59, 30) ok | (93, 30) ok | (64, 35) ok | (80, 32) ok |
| CA (3,5) | 62 [51-72] | 54 [40-69] | 77 | (59, 70) y +1 | (93, 70) y +1 | (64, 65) ok | (80, 68) ok |

#### 5-3-2

| Função (col,row) | Real: x médio [faixa] | Real: y médio [faixa] | n | atual vivo | atual Tática | F vivo | F Tática |
|---|---|---|---|---|---|---|---|
| LE (0,1) | 49 [37-63] | 13 [9-19] | 70 | (23, 10) x -14 | (36, 10) ok | (22, 20) x -15, y +1 | (27, 15) ok |
| ZAG (1,1) | 35 [26-44] | 24 [16-32] | 76 | (23, 30) x -3 | (36, 30) ok | (22, 35) x -4, y +3 | (27, 32) y +0 |
| ZAG (2,1) | 31 [21-39] | 51 [42-59] | 73 | (23, 50) ok | (36, 50) ok | (22, 50) ok | (27, 50) ok |
| ZAG (3,1) | 36 [27-45] | 77 [69-86] | 75 | (23, 70) x -4 | (36, 70) ok | (22, 65) x -5, y -4 | (27, 68) y -2 |
| LD (4,1) | 50 [39-63] | 87 [83-91] | 70 | (23, 90) x -16 | (36, 90) ok | (22, 80) x -17, y -3 | (27, 85) ok |
| MC (1,3) | 50 [41-60] | 35 [25-48] | 73 | (41, 30) ok | (64, 30) ok | (43, 35) ok | (54, 32) ok |
| MC (2,3) | 44 [36-53] | 50 [41-59] | 75 | (41, 50) ok | (64, 50) ok | (43, 50) ok | (54, 50) ok |
| MC (3,3) | 51 [43-62] | 65 [52-77] | 73 | (41, 70) x -2 | (64, 70) ok | (43, 65) ok | (54, 68) ok |
| CA (1,5) | 61 [51-70] | 43 [29-55] | 76 | (59, 30) ok | (93, 30) ok | (64, 35) ok | (80, 32) ok |
| CA (3,5) | 62 [51-72] | 54 [40-69] | 77 | (59, 70) y +1 | (93, 70) y +1 | (64, 65) ok | (80, 68) ok |

#### 4-5-1

| Função (col,row) | Real: x médio [faixa] | Real: y médio [faixa] | n | atual vivo | atual Tática | F vivo | F Tática |
|---|---|---|---|---|---|---|---|
| ZAG (1,1) | 31 [23-37] | 32 [26-39] | 121 | (23, 30) ok | (36, 30) ok | (22, 35) x -1 | (27, 32) ok |
| ZAG (3,1) | 31 [23-38] | 68 [60-76] | 121 | (23, 70) ok | (36, 70) ok | (22, 65) x -1 | (27, 68) ok |
| LD (4,1) | 47 [34-58] | 86 [79-91] | 123 | (23, 90) x -11 | (36, 90) ok | (22, 80) x -12 | (27, 85) ok |
| LE (0,1) | 47 [37-57] | 15 [10-21] | 124 | (23, 10) x -14 | (36, 10) ok | (22, 20) x -15 | (27, 15) ok |
| VOL (2,2) | 43 [36-51] | 50 [41-59] | 118 | (32, 50) x -4 | (50, 50) ok | (33, 50) x -3 | (40, 50) ok |
| ALA (0,3) | 59 [50-67] | 27 [15-40] | 118 | (41, 10) x -9, y -5 | (64, 10) y -5 | (43, 20) x -7 | (54, 15) ok |
| MC (1,3) | 52 [44-60] | 39 [30-50] | 121 | (41, 30) x -3 | (64, 30) ok | (43, 35) x -1 | (54, 32) ok |
| MC (3,3) | 53 [43-62] | 60 [44-72] | 122 | (41, 70) x -2 | (64, 70) ok | (43, 65) ok | (54, 68) ok |
| ALA (4,3) | 60 [51-70] | 75 [60-85] | 119 | (41, 90) x -10, y +5 | (64, 90) y +5 | (43, 80) x -8 | (54, 85) ok |
| CA (2,5) | 65 [57-73] | 49 [39-59] | 124 | (59, 50) ok | (93, 50) ok | (64, 50) ok | (80, 50) ok |

#### 4-1-4-1

| Função (col,row) | Real: x médio [faixa] | Real: y médio [faixa] | n | atual vivo | atual Tática | F vivo | F Tática |
|---|---|---|---|---|---|---|---|
| ZAG (1,1) | 31 [24-37] | 33 [26-39] | 103 | (23, 30) x -1 | (36, 30) ok | (22, 35) x -2 | (27, 32) ok |
| ZAG (3,1) | 31 [23-38] | 68 [60-76] | 102 | (23, 70) ok | (36, 70) ok | (22, 65) x -1 | (27, 68) ok |
| LD (4,1) | 48 [35-58] | 86 [80-91] | 104 | (23, 90) x -12 | (36, 90) ok | (22, 80) x -13 | (27, 85) ok |
| LE (0,1) | 47 [37-56] | 16 [10-21] | 104 | (23, 10) x -14 | (36, 10) ok | (22, 20) x -15 | (27, 15) ok |
| VOL (2,2) | 43 [36-51] | 50 [42-59] | 103 | (32, 50) x -4 | (50, 50) ok | (33, 50) x -3 | (40, 50) ok |
| PE (0,4) | 59 [49-68] | 26 [15-40] | 98 | (50, 10) y -5 | (79, 10) y -5 | (54, 20) ok | (67, 15) ok |
| MC (1,3) | 53 [46-60] | 39 [29-50] | 101 | (41, 30) x -5 | (64, 30) ok | (43, 35) x -3 | (54, 32) ok |
| MC (3,3) | 53 [43-62] | 61 [46-72] | 102 | (41, 70) x -2 | (64, 70) ok | (43, 65) ok | (54, 68) ok |
| PD (4,4) | 61 [51-70] | 75 [63-86] | 99 | (50, 90) x -1, y +4 | (79, 90) y +4 | (54, 80) ok | (67, 85) ok |
| CA (2,5) | 65 [57-74] | 49 [39-58] | 104 | (59, 50) ok | (93, 50) ok | (64, 50) ok | (80, 50) ok |

#### 3-4-3

| Função (col,row) | Real: x médio [faixa] | Real: y médio [faixa] | n | atual vivo | atual Tática | F vivo | F Tática |
|---|---|---|---|---|---|---|---|
| ZAG (1,1) | 36 [27-46] | 24 [16-32] | 69 | (23, 30) x -4 | (36, 30) ok | (22, 35) x -5, y +3 | (27, 32) y +0 |
| ZAG (2,1) | 32 [24-40] | 52 [39-63] | 68 | (23, 50) x -1 | (36, 50) ok | (22, 50) x -2 | (27, 50) ok |
| ZAG (3,1) | 37 [26-49] | 76 [69-83] | 68 | (23, 70) x -3 | (36, 70) ok | (22, 65) x -4, y -4 | (27, 68) y -2 |
| ALA (0,3) | 51 [39-61] | 13 [8-20] | 62 | (41, 10) ok | (64, 10) ok | (43, 20) ok | (54, 15) ok |
| MC (1,3) | 48 [42-57] | 44 [35-58] | 69 | (41, 30) x -1, y -5 | (64, 30) y -5 | (43, 35) ok | (54, 32) y -2 |
| MC (3,3) | 48 [40-57] | 57 [44-69] | 69 | (41, 70) y +1 | (64, 70) y +1 | (43, 65) ok | (54, 68) ok |
| ALA (4,3) | 52 [40-65] | 86 [80-91] | 64 | (41, 90) ok | (64, 90) ok | (43, 80) ok | (54, 85) ok |
| PE (0,5) | 60 [49-71] | 33 [21-49] | 67 | (59, 10) y -11 | (93, 10) y -11 | (64, 20) y -1 | (80, 15) y -6 |
| CA (2,5) | 64 [54-73] | 51 [41-61] | 68 | (59, 50) ok | (93, 50) ok | (64, 50) ok | (80, 50) ok |
| PD (4,5) | 59 [50-67] | 66 [54-80] | 67 | (59, 90) y +10 | (93, 90) y +10 | (64, 80) ok | (80, 85) y +5 |
GOL (todas as formações, n = 1316): `x` 8 [5 a 11], `y` 51 [47 a 55]. O atual vivo e o F vivo põem o goleiro em 5 (limite inferior). A Tática atual o põe em 7, a F Tática em 10 e o protótipo em 10 (Tática) e 6 (vivo): todos ok.

### 4.1 Orientação e lado entre as telas

| Tela | Fonte | Para onde ataca | Esquerda de quem ataca | Situação |
|---|---|---|---|---|
| Tática, substituição (`lineup::pitch`) | atual, F, protótipo 08/37/47/49/53/63 | para cima (próprio gol embaixo) | à esquerda da tela | correto e coerente. O comentário de `lineup.rs` ("linha 0 = ataque, em cima") está **errado**: o código põe a `row` 0 embaixo. |
| Ao vivo, horizontal | atual e F `pitch.rs`, protótipo 26 | mandante para a direita, visitante para a esquerda | mandante em cima, visitante embaixo | correto. É a Tática girada 90° no sentido horário (cima→direita, esquerda→cima), o que mantém o LE do usuário no mesmo lado relativo. O teste de F confere os dois lados. |
| Ao vivo, vertical (celular) | protótipo 64 | mandante para cima, visitante para baixo | mandante à esquerda, visitante à direita | correto no protótipo. O jogo ainda não tem campo vertical ao vivo: quando tiver, deve espelhar os **dois** eixos para o visitante. |

Não há lado trocado em nenhuma fonte. Os times não trocam de campo no intervalo (na vida real trocam). É convenção de TV e não pede correção.

## 5. Desvios encontrados

### 5.1 Pack e motor

1. **O 4-3-3 do pack é assimétrico** (grave, de fidelidade e de realismo). As células `VOL(2,2) MC(1,3) MEI(2,4)` põem VOL, MEI e CA na mesma coluna central e deixam o meio-direito vazio. O 4-3-3 real e o protótipo (08 e 47: "Mivel" e "Brubassu" em `(53, 27)` e `(53, 73)`) têm dois meias simétricos nos meios-espaços. Hoje a F Tática desenha o MEI em `(67, 50)` e o protótipo em `(53, 73)`. **Correção no pack** (`data/sample` e `data/mini`): trocar a célula `(col: 2, row: 4)` do 4-3-3 por `(col: 3, row: 3)`, que é MC. Fica volante e dois MC, o 4-1-2-3 da referência. No protótipo, o rótulo da vaga "MEI" de `FIT_XI` (telas 47 e 49) passa a "MC". É a primeira formação, a da escalação automática, então a mudança altera escalações gravadas: pela regra do `CLAUDE.md`, sobe `FORMAT_VERSION` uma vez e regenera os saves dourados. **Precisa da decisão do usuário.** Se ele preferir o 4-3-3 com "10", o protótipo é que muda.
2. Nos 4-4-2 e 4-5-1, os **meias abertos são ALA** (o jogo não tem ME/MD). Isso não afeta o desenho, só a compatibilidade de posição. Prioridade baixa.
3. No **5-3-2**, os laterais LE/LD ficam na linha dos zagueiros: é o desenho sem a bola, e na prancheta está certo. Ao vivo, a média real deles é bem mais alta (ver 5.2).
4. A **linha 0 da grade** (repete a 1) não é usada por nenhuma formação. É inofensiva, mas o espalhamento a conta como linha, o que gasta altura de campo (§5.2).

### 5.2 Desenho atual (`feat/ui-bevy`)

- **Ao vivo:** o bloco inteiro joga fundo. A zaga fica de −2 a −5, o volante de −4 a −9 e os meias de −2 a −5. Em todas as formações com laterais, **LE e LD ficam na linha dos zagueiros**, de −11 a −17 da faixa real: é o maior desvio. Também ao vivo, os corredores das colunas 0/4 (`y` 10 e 90) servem para os laterais, mas abrem demais pontas e meias abertos (de −5 a −11). As colunas 1/3 (`y` 30 e 70) abrem demais a dupla de atacantes e os centrais do 4-4-2 (de −5 a −8) e os meias do 3-4-3 (−5).
- **Tática:** as linhas ocupam o campo inteiro. O CA fica em `x` 93, **entre a marca do pênalti e a pequena área**, e a zaga em 36. Os corredores têm os mesmos excessos do ao vivo. O comentário de orientação está errado (§4.1).
- Sem sobreposições nem lado trocado.

### 5.3 Frente F (`77f996b` e `wip` `0a5f196`)

- **Melhorou** a Tática: está fiel ao protótipo em linhas e corredores, o CA ficou em 80 e não há sobreposições. Também melhorou os corredores ao vivo (20 a 80), que eliminam quase todos os `y` fora da faixa.
- **Continua errado ao vivo:** o bloco ficou **mais fundo** ainda. A zaga vai de −1 a −5, o volante de −3 a −8 (4-2-3-1) e os abertos da linha 3 de −5 a −8. **LE e LD seguem de −12 a −18.** LE/LD a 20/80 ficam de 1 a 3 por dentro do corredor real (9 a 21).
- **Tática, desvios menores:** LE/LD na mesma altura dos zagueiros (o protótipo põe os laterais 4 acima: 26 contra 22). Pontas na linha do CA (80; o protótipo e os dados as põem cerca de 6 atrás: 74). Atacantes do 4-4-2 abertos em 32/68 (faixa real até 38 e 63). Pontas do 3-4-3 em 15/85 (faixa real a partir de 21 e até 80). MEI do 4-3-3 no eixo (efeito do pack, §5.1).
- O teste novo (`cada_funcao_no_lugar_certo_em_toda_formacao_do_pack`) confere lado, ordem das linhas e sobreposição, **mas não confere faixas**. Ele passaria com o bloco inteiro no próprio campo.

### 5.4 Protótipo

- **Tática (08 e 47):** correto. O `y` do PE em 15 fica a 1 do limite, o que é irrelevante. Ele já põe os laterais 4 acima dos zagueiros e as pontas atrás do CA, e serve de modelo.
- **Ao vivo: corrigido em 16/12/2026** (frente D2). As telas 26, 27, 33 a 39b, 49, 55 (compacto), 64 (celular) e 74 a 76 têm agora 11 jogadores nos dois times, no 4-3-3 clássico (4-1-2-3) decidido pelo usuário, nas alturas e corredores da §6 (`LIVE_433` em `gerador/screens.py`). As 11 funções caem na faixa da §7. Há dois desvios da regra da §6, para os discos dos dois times não se sobreporem: os MC ficam em `x` 55, e não em 50,5, onde ficariam em cima dos MC do adversário; PE e PD ficam no corredor 20/80, e não em 24/76, onde encostam no zagueiro adversário no celular. No celular, LE contra LD e VOL contra CA adversários ficam encostados, de 1 a 3 px.
- **Ao vivo (26 e 64), antes da correção: precisava de correção em dois pontos.**
  1. **O visitante tem só 10 jogadores** (GOL, 4 defensores, 3 meias e 2 atacantes, `away_p` e `ap`), mas o pré-jogo (tela 25) diz que ele joga 4-3-3, com PE, CA e PD. Falta um ponta, e o desenho é um 4-3-2.
  2. **Os dois blocos jogam fundo demais** para um jogo de verdade. Mandante: zaga 18 (−8), laterais 20 (−18), volante 32 (−5), meias 42 (−3). Visitante: zaga 18, laterais 20, meias 30 (−7 a −15) e atacantes 46 (−11 a −19). O efeito é cada time no seu campo. Ajuda a ler, mas não é como um jogo se distribui.
- Só há desenho do 4-3-3. As outras 7 formações não têm protótipo: a tabela de referência (§6) serve de especificação. Se o usuário quiser uma tela por formação, é desenhar pelo MCP antes (regra do protótipo fiel).

## 6. Lista priorizada de correções

| # | O quê | Onde | Gravidade |
|---|---|---|---|
| 1 | 4-3-3 assimétrico: `(2,4)` MEI → `(3,3)` MC, a decidir com o usuário; `FORMAT_VERSION` e saves dourados | pack (`padrao.ron` ×2), protótipo `FIT_XI` (MEI→MC) | alta |
| 2 | Ao vivo: laterais (LE/LD) à frente da zaga, +12 em `x` | `pitch.rs` (`place`/`Spread LIVE`) | alta |
| 3 | Ao vivo: subir o bloco. Linhas em `x = 25 + 8,5·row`, GOL em 8, ALA da linha 3 +2, PE/PD da linha 5 −4 | `pitch.rs` (`Spread LIVE`) | alta |
| 4 | Visitante com 10 jogadores no ao vivo (26 e 64): pôr o 11º (4-3-3) | protótipo `screens.py` (`away_p`, `ap`) | alta (protótipo) |
| 5 | Corredores por função, e não só por coluna (tabela abaixo), ao vivo e na Tática | `pitch.rs` (`Spread`) | média |
| 6 | Tática: laterais +4 sobre a zaga e PE/PD da linha 5 a −6 do CA, como no protótipo | `pitch.rs` (`Spread TACTICS`) | média |
| 7 | Teste de F: conferir as faixas da §7 ao vivo, e não só a ordem | `pitch.rs` (testes) | média |
| 8 | Protótipo ao vivo: blocos na altura real (se o usuário quiser realismo em vez de "cada um no seu campo") | protótipo 26 e 64 | média (decisão de design) |
| 9 | Comentário errado "linha 0 = ataque, em cima" | `lineup.rs:130` (o `wip` da F já o remove) | baixa |
| 10 | ALA como meia aberto no 4-4-2 e no 4-5-1 | pack e regras de posição | baixa |

**Corredores (`y`) recomendados por função e coluna.** Foram conferidos contra todas as faixas da §7. Com as linhas do item 3, nenhuma das 88 funções fica fora.

| Função, coluna | `y` (esquerda; direita = 100 − y) |
|---|---|
| LE/LD (col 0/4) | 14 |
| ALA (col 0/4) | 17 |
| PE/PD (col 0/4) | 24 |
| ZAG (col 1/3) | 29 |
| MC (col 1/3) | 38 |
| VOL (col 1/3) | 40 |
| CA (col 1/3) | 42 |
| qualquer função na col 2, e o GOL | 50 |

Na Tática, por fidelidade ao protótipo, a F pode manter LE/LD em 15 e as pontas do 4-3-3 em 15. Deve, porém, aproximar do eixo os pares centrais (CA do 4-4-2 e do 3-5-2 em cerca de 40/60; PE/PD do 3-4-3 em cerca de 24/76), para não sair do `y` real.

## 7. Tabela de referência para teste (Rust)

As faixas são `x` e `y` normalizados (§1), no referencial de quem ataca, com postura `Equilibrada`: aplicar o teste antes do `posture_shift`, ou com ele igual a 0. `cel` é `(row, col)`, como em `Member::cell`. **Ao vivo**, cobrar `x` e `y`. **Na Tática**, cobrar só `y`, mais a ordem GOL < zaga ≤ laterais < volante < meias < pontas ≤ CA.

```rust
/// Faixa real (p10–p90) de uma função numa formação, em % do campo no
/// referencial de quem ataca: `x` 0 = própria linha de fundo, `y` 0 = lateral
/// esquerda. Fonte: dados abertos StatsBomb, 708 jogos (Docs/formacoes-referencia.md).
pub struct Faixa {
    pub pos: &'static str,
    /// `(row, col)` da grade do pack; `None` = goleiro.
    pub cel: Option<(u8, u8)>,
    pub x: (u8, u8),
    pub y: (u8, u8),
}

pub const REFERENCIA: &[(&str, &[Faixa])] = &[
    ("4-3-3", &[
        Faixa { pos: "GOL", cel: None, x: (5, 11), y: (47, 55) },
        Faixa { pos: "ZAG", cel: Some((1, 1)), x: (26, 42), y: (25, 38) },
        Faixa { pos: "ZAG", cel: Some((1, 3)), x: (26, 41), y: (59, 74) },
        Faixa { pos: "LD", cel: Some((1, 4)), x: (39, 61), y: (81, 91) },
        Faixa { pos: "LE", cel: Some((1, 0)), x: (38, 62), y: (9, 18) },
        Faixa { pos: "VOL", cel: Some((2, 2)), x: (37, 53), y: (41, 59) },
        Faixa { pos: "MC", cel: Some((3, 1)), x: (45, 61), y: (25, 46) },
        Faixa { pos: "MEI", cel: Some((4, 2)), x: (45, 63), y: (48, 75) },
        Faixa { pos: "PD", cel: Some((5, 4)), x: (50, 71), y: (59, 86) },
        Faixa { pos: "PE", cel: Some((5, 0)), x: (53, 71), y: (16, 45) },
        Faixa { pos: "CA", cel: Some((5, 2)), x: (57, 73), y: (38, 59) },
    ]),
    ("4-4-2", &[
        Faixa { pos: "GOL", cel: None, x: (5, 11), y: (47, 55) },
        Faixa { pos: "ZAG", cel: Some((1, 1)), x: (25, 41), y: (27, 41) },
        Faixa { pos: "ZAG", cel: Some((1, 3)), x: (27, 40), y: (58, 73) },
        Faixa { pos: "LD", cel: Some((1, 4)), x: (38, 56), y: (81, 91) },
        Faixa { pos: "LE", cel: Some((1, 0)), x: (36, 55), y: (10, 19) },
        Faixa { pos: "ALA", cel: Some((3, 0)), x: (48, 65), y: (15, 39) },
        Faixa { pos: "MC", cel: Some((3, 1)), x: (39, 54), y: (35, 58) },
        Faixa { pos: "MC", cel: Some((3, 3)), x: (41, 54), y: (44, 68) },
        Faixa { pos: "ALA", cel: Some((3, 4)), x: (49, 67), y: (65, 84) },
        Faixa { pos: "CA", cel: Some((5, 1)), x: (57, 72), y: (38, 59) },
        Faixa { pos: "CA", cel: Some((5, 3)), x: (57, 71), y: (41, 63) },
    ]),
    ("4-2-3-1", &[
        Faixa { pos: "GOL", cel: None, x: (5, 11), y: (47, 55) },
        Faixa { pos: "ZAG", cel: Some((1, 1)), x: (27, 40), y: (26, 41) },
        Faixa { pos: "ZAG", cel: Some((1, 3)), x: (27, 41), y: (60, 75) },
        Faixa { pos: "LD", cel: Some((1, 4)), x: (40, 58), y: (81, 91) },
        Faixa { pos: "LE", cel: Some((1, 0)), x: (40, 59), y: (10, 19) },
        Faixa { pos: "VOL", cel: Some((2, 1)), x: (41, 55), y: (33, 55) },
        Faixa { pos: "VOL", cel: Some((2, 3)), x: (41, 56), y: (44, 67) },
        Faixa { pos: "PE", cel: Some((4, 0)), x: (53, 69), y: (15, 41) },
        Faixa { pos: "MEI", cel: Some((4, 2)), x: (52, 67), y: (35, 62) },
        Faixa { pos: "PD", cel: Some((4, 4)), x: (53, 69), y: (60, 85) },
        Faixa { pos: "CA", cel: Some((5, 2)), x: (59, 74), y: (39, 61) },
    ]),
    ("3-5-2", &[
        Faixa { pos: "GOL", cel: None, x: (5, 11), y: (47, 55) },
        Faixa { pos: "ZAG", cel: Some((1, 1)), x: (26, 44), y: (16, 32) },
        Faixa { pos: "ZAG", cel: Some((1, 2)), x: (21, 39), y: (42, 59) },
        Faixa { pos: "ZAG", cel: Some((1, 3)), x: (27, 45), y: (69, 86) },
        Faixa { pos: "ALA", cel: Some((2, 0)), x: (37, 63), y: (9, 19) },
        Faixa { pos: "ALA", cel: Some((2, 4)), x: (39, 63), y: (83, 91) },
        Faixa { pos: "VOL", cel: Some((2, 2)), x: (36, 53), y: (41, 59) },
        Faixa { pos: "MC", cel: Some((3, 1)), x: (41, 60), y: (25, 48) },
        Faixa { pos: "MC", cel: Some((3, 3)), x: (43, 62), y: (52, 77) },
        Faixa { pos: "CA", cel: Some((5, 1)), x: (51, 70), y: (29, 55) },
        Faixa { pos: "CA", cel: Some((5, 3)), x: (51, 72), y: (40, 69) },
    ]),
    ("5-3-2", &[
        Faixa { pos: "GOL", cel: None, x: (5, 11), y: (47, 55) },
        Faixa { pos: "LE", cel: Some((1, 0)), x: (37, 63), y: (9, 19) },
        Faixa { pos: "ZAG", cel: Some((1, 1)), x: (26, 44), y: (16, 32) },
        Faixa { pos: "ZAG", cel: Some((1, 2)), x: (21, 39), y: (42, 59) },
        Faixa { pos: "ZAG", cel: Some((1, 3)), x: (27, 45), y: (69, 86) },
        Faixa { pos: "LD", cel: Some((1, 4)), x: (39, 63), y: (83, 91) },
        Faixa { pos: "MC", cel: Some((3, 1)), x: (41, 60), y: (25, 48) },
        Faixa { pos: "MC", cel: Some((3, 2)), x: (36, 53), y: (41, 59) },
        Faixa { pos: "MC", cel: Some((3, 3)), x: (43, 62), y: (52, 77) },
        Faixa { pos: "CA", cel: Some((5, 1)), x: (51, 70), y: (29, 55) },
        Faixa { pos: "CA", cel: Some((5, 3)), x: (51, 72), y: (40, 69) },
    ]),
    ("4-5-1", &[
        Faixa { pos: "GOL", cel: None, x: (5, 11), y: (47, 55) },
        Faixa { pos: "ZAG", cel: Some((1, 1)), x: (23, 37), y: (26, 39) },
        Faixa { pos: "ZAG", cel: Some((1, 3)), x: (23, 38), y: (60, 76) },
        Faixa { pos: "LD", cel: Some((1, 4)), x: (34, 58), y: (79, 91) },
        Faixa { pos: "LE", cel: Some((1, 0)), x: (37, 57), y: (10, 21) },
        Faixa { pos: "VOL", cel: Some((2, 2)), x: (36, 51), y: (41, 59) },
        Faixa { pos: "ALA", cel: Some((3, 0)), x: (50, 67), y: (15, 40) },
        Faixa { pos: "MC", cel: Some((3, 1)), x: (44, 60), y: (30, 50) },
        Faixa { pos: "MC", cel: Some((3, 3)), x: (43, 62), y: (44, 72) },
        Faixa { pos: "ALA", cel: Some((3, 4)), x: (51, 70), y: (60, 85) },
        Faixa { pos: "CA", cel: Some((5, 2)), x: (57, 73), y: (39, 59) },
    ]),
    ("4-1-4-1", &[
        Faixa { pos: "GOL", cel: None, x: (5, 11), y: (47, 55) },
        Faixa { pos: "ZAG", cel: Some((1, 1)), x: (24, 37), y: (26, 39) },
        Faixa { pos: "ZAG", cel: Some((1, 3)), x: (23, 38), y: (60, 76) },
        Faixa { pos: "LD", cel: Some((1, 4)), x: (35, 58), y: (80, 91) },
        Faixa { pos: "LE", cel: Some((1, 0)), x: (37, 56), y: (10, 21) },
        Faixa { pos: "VOL", cel: Some((2, 2)), x: (36, 51), y: (42, 59) },
        Faixa { pos: "PE", cel: Some((4, 0)), x: (49, 68), y: (15, 40) },
        Faixa { pos: "MC", cel: Some((3, 1)), x: (46, 60), y: (29, 50) },
        Faixa { pos: "MC", cel: Some((3, 3)), x: (43, 62), y: (46, 72) },
        Faixa { pos: "PD", cel: Some((4, 4)), x: (51, 70), y: (63, 86) },
        Faixa { pos: "CA", cel: Some((5, 2)), x: (57, 74), y: (39, 58) },
    ]),
    ("3-4-3", &[
        Faixa { pos: "GOL", cel: None, x: (5, 11), y: (47, 55) },
        Faixa { pos: "ZAG", cel: Some((1, 1)), x: (27, 46), y: (16, 32) },
        Faixa { pos: "ZAG", cel: Some((1, 2)), x: (24, 40), y: (39, 63) },
        Faixa { pos: "ZAG", cel: Some((1, 3)), x: (26, 49), y: (69, 83) },
        Faixa { pos: "ALA", cel: Some((3, 0)), x: (39, 61), y: (8, 20) },
        Faixa { pos: "MC", cel: Some((3, 1)), x: (42, 57), y: (35, 58) },
        Faixa { pos: "MC", cel: Some((3, 3)), x: (40, 57), y: (44, 69) },
        Faixa { pos: "ALA", cel: Some((3, 4)), x: (40, 65), y: (80, 91) },
        Faixa { pos: "PE", cel: Some((5, 0)), x: (49, 71), y: (21, 49) },
        Faixa { pos: "CA", cel: Some((5, 2)), x: (54, 73), y: (41, 61) },
        Faixa { pos: "PD", cel: Some((5, 4)), x: (50, 67), y: (54, 80) },
    ]),
];```

Exemplo de uso no teste da frente F (ao vivo, mandante, postura 0):

```rust
for (id, faixas) in REFERENCIA {
    for f in *faixas {
        let v = /* LIVE.spot(f.cel, grid) com a regra de lateral/ponta */;
        assert!((f.x.0 as f32..=f.x.1 as f32).contains(&v.y), "{id} {} x={}", f.pos, v.y);
        assert!((f.y.0 as f32..=f.y.1 as f32).contains(&v.x), "{id} {} y={}", f.pos, v.x);
    }
}
```

Atenção: em `Spread`, `v.x` é o corredor e `v.y` a profundidade, ao contrário desta nota.

## 8. Fontes

- IFAB, Lei 1: https://www.theifab.com/laws/latest/the-field-of-play/
- FIFA Stadium Guidelines, 5.3: https://inside.fifa.com/en/innovation/stadium-guidelines/technical-guidelines/stadiums-guidelines/pitch-dimensions-and-surrounding-areas
- StatsBomb Open Data (eventos, `Starting XI`, coordenadas 120 x 80): https://github.com/statsbomb/open-data
- Gonçalves, Coutinho, Exel, Travassos, Lago e Sampaio, PLoS One 14(8): e0221368, 2019: https://pmc.ncbi.nlm.nih.gov/articles/PMC6705862
- Coaches' Voice, formações: https://learning.coachesvoice.com/cv/formations-football-tactics-explained-best-most-used/
- Coaches' Voice, 4-3-3: https://learning.coachesvoice.com/cv/4-3-3-formation-klopp-arteta-xavi/
- Premier League, 4-3-3: https://www.premierleague.com/en/news/4243812 ; 3-4-3: https://www.premierleague.com/en/news/4244194 ; 4-1-4-1: https://www.premierleague.com/en/news/4243851 ; 4-5-1: https://www.premierleague.com/en/news/4244158
- FourFourTwo, double pivot: https://www.fourfourtwo.com/us/features/football-tactics-double-pivot-midfield
- Ver também `Docs/regras-posicoes-taticas.md` §1.3.
