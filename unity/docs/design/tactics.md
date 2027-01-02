# Tática e vestiário

summary: desenho de E03, com jeitos de jogar, posturas que decidem, foco da semana, personalidades, promessas, telas e 22 acontecimentos

Decisões do responsável pelo jogo em 01/01/2027. Números de partida, em `Resources/Data/tactics.json`. Código: `technical/tactics.md`. Base: `season.md`.

## Em uma frase
Antes do jogo, quem joga lê o adversário e escolhe entre o jeito que o time sabe e o jeito que ganha deste adversário.

## O problema, medido
Simulação fora do projeto em 01/01/2027, cópia do motor atual, 4.000 partidas por casa da tabela, clubes de verdade das três séries, metade em casa. "Diferença" é a força do time menos a do outro. Pontos por jogo:

| Diferença | Retranca | Defensiva | Equilibrada | Ofensiva | Tudo ao ataque |
|---|---|---|---|---|---|
| -6 | 0,91 | 0,97 | **1,03** | 1,02 | 0,93 |
| 0 | 1,24 | 1,33 | **1,40** | 1,39 | 1,32 |
| +6 | 1,55 | 1,65 | 1,73 | **1,74** | 1,65 |

É pior do que "importa pouco": a Equilibrada ganha ou empata sempre. Perdendo por 1 aos 70 minutos, atacar também não ajuda (0,33 nas três últimas).

**Por quê:** a postura troca ataque por defesa na mesma medida, e a chance de gol usa a razão linear entre os dois (`ScaleLinear`). Mexer 10% no setor mexe 5% na chance, igual dos dois lados. O número de lances não muda, e é o número de lances que separa quem quer empate de quem precisa de gol.

## A solução
Três mudanças, todas na conta de **uma chance por minuto** (`ChanceBase`, 26%). O resto do motor fica igual.

### 1. Postura muda quantas chances o jogo tem
Os pesos de setor das posturas deixam de valer. No lugar, dois multiplicadores:

| Postura | Minhas chances | Chances do outro | Peso do jeito | É a melhor quando |
|---|---|---|---|---|
| Retranca | 43% | 43% | 50% | O outro é bem mais forte, o jeito dele ganha do meu, ou estou segurando a vitória |
| Defensiva | 76% | 74,5% | 85% | O outro é um pouco mais forte |
| Equilibrada | 100% | 100% | 100% | Times parecidos e o meu jeito ganha do dele |
| Ofensiva | 122% | 121% | 85% | Sou mais forte |
| Tudo ao ataque | 145% | 156% | 50% | Estou perdendo e o tempo acaba |

### 2. Cinco jeitos de jogar
Cada jeito ganha de dois e perde de dois. A tela mostra; ninguém precisa decorar.

| Jeito | Ganha de | Porque | Perde de |
|---|---|---|---|
| Toque curto | Bola longa, Contra-ataque | Fica com a bola: o outro não tem o que lançar nem do que contra-atacar | Pressão alta, Pelas pontas |
| Pressão alta | Toque curto, Pelas pontas | Rouba a bola antes de ela chegar lá na frente | Contra-ataque, Bola longa |
| Contra-ataque | Pressão alta, Pelas pontas | Corre no espaço que o outro deixou nas costas | Toque curto, Bola longa |
| Bola longa | Pressão alta, Contra-ataque | Passa por cima de quem sobe e empurra para trás quem espera | Toque curto, Pelas pontas |
| Pelas pontas | Toque curto, Bola longa | Abre o campo e cruza antes de o outro se arrumar | Pressão alta, Contra-ataque |

Ganhou o duelo: minhas chances x (1 + 11% x ensaio x peso da minha postura x peso da postura dele), e as dele x (1 - a mesma conta). "Ensaio" é o de quem ganha, de 0 a 1. Mesmo jeito dos dois lados: nada.

### 3. Jeito se ensaia
Cada clube tem um **ensaio** de 10 a 100 para cada jeito. É o que cria a escolha: o jeito certo mal ensaiado vale menos que o jeito da casa.

| Regra | Valor | Faixa |
|---|---|---|
| Começo: o que mais combina com o elenco, o segundo, os outros | 60, 40, 20 | |
| Usou no jogo | +5 | 3 a 8 |
| Dia de treino tático nesse jeito | +2 | 1 a 3 |
| Domingo sem ter usado nem treinado na semana | -2 | 1 a 3 |
| Clubes da máquina | 70 no principal, 45 no segundo, fixo | 60 a 80 |
| Combina com o elenco | minhas chances +4% a -4% | |

**Combina:** média de dois atributos dos 10 de linha menos a média geral deles, comparada com a dos 60 clubes. Toque curto: Passe e Decisão. Pressão alta: Resistência e Desarme. Contra-ataque: Velocidade e Posicionamento. Bola longa: Cabeceio e Força. Pelas pontas: Cruzamento e Drible. A tela diz "leva jeito", "dá conta" ou "sofre". Nos 60 clubes de hoje o jeito que mais combina se divide em 8, 15, 13, 13 e 11: nenhum domina.

### O que muda, medido
Mesma simulação, com os números acima, meu ensaio em 80 e o do outro em 70, 10.000 partidas por casa (erro de 0,01):

| Diferença | Jeito | Retranca | Defensiva | Equilibrada | Ofensiva | Tudo ao ataque |
|---|---|---|---|---|---|---|
| -4 | ganha | 1,20 | 1,25 | **1,27** | 1,24 | 1,07 |
| -4 | igual | **1,15** | **1,15** | 1,13 | 1,10 | 0,99 |
| -4 | perde | **1,12** | 1,06 | 1,00 | 0,99 | 0,91 |
| 0 | ganha | 1,35 | 1,45 | **1,48** | 1,47 | 1,34 |
| 0 | igual | 1,31 | **1,34** | 1,32 | 1,33 | 1,24 |
| 0 | perde | **1,27** | 1,25 | 1,19 | 1,21 | 1,16 |
| +4 | ganha | 1,49 | 1,65 | 1,72 | **1,74** | 1,64 |
| +4 | igual | 1,45 | 1,54 | 1,56 | **1,60** | 1,54 |
| +4 | perde | 1,41 | 1,43 | 1,42 | **1,48** | 1,46 |

Com 8.000 partidas, a partir do placar: perdendo por 1 aos 70, de Retranca a Tudo ao ataque, 0,14, 0,20, 0,24, 0,28 e **0,30**. Ganhando por 1 aos 70: **2,64**, 2,50, 2,39, 2,33 e 2,22.

**Lê-se assim:** jeito certo contra jeito errado vale 0,29 ponto por jogo entre iguais (o marco pede de 0,2 a 0,4), e cada postura é a melhor em alguma linha. Errou o jeito? Fechar o time salva parte do estrago.

### O que impede uma resposta sempre certa
| Abuso | Freio |
|---|---|
| Um jeito só o ano inteiro | 4 jogos seguidos com ele: "manjado". O adversário usa, entre os dois que sabe, o que ganha do seu |
| Trocar de jeito durante o jogo para sempre ganhar | Uma troca por tempo, mais o intervalo. Vale depois de 5 minutos. O ensaio baixo continua baixo |
| Retranca sempre que estiver na frente | Em casa e mais forte que o outro por 3 ou mais, terminar em Retranca custa 2 da torcida, mesmo vencendo |
| Treinar tático o ano inteiro | 10 dias seguidos do mesmo foco: metade do efeito, até passar 3 dias em outro |

## O outro time
- **Jeito:** principal e segundo são os dois que mais combinam com o elenco. Usa o principal em 75% dos jogos, por sorteio da seed. Manjado manda mais que o sorteio.
- **Postura de saída:** diferença de força mais 3 em casa ou menos 3 fora. Até -7, Retranca; -6 a -3, Defensiva; -2 a +3, Equilibrada; +4 ou mais, Ofensiva. Hoje todos os 345 clubes começam na Equilibrada.
- **Durante o jogo:** a reação ao placar que já existe (`AiPosture`) continua, e agora faz diferença.

## Relatório do adversário
Aparece na tela de tática e no pré-jogo. Uma força, uma fraqueza, e mais nada.

- **Força:** o jeito principal. "Jogam pelas pontas e cruzam cedo."
- **Fraqueza:** os dois jeitos que ganham dele. "Sofrem com pressão alta e com contra-ataque."
- **Setor mais fraco**, em relação à média da divisão: meio, ataque, defesa ou gol.
- **"Às vezes trocam para bola longa"**, quando o segundo jeito existe. Honesto: a pessoa sabe o risco.
- O Tião dá um palpite pronto, com um toque para aceitar, só nas 3 primeiras partidas da carreira e depois de 2 derrotas seguidas. Ajuda quem está perdido sem jogar por ninguém.

Aos 15 minutos, se o outro time entrou com o segundo jeito, o Tião avisa: "Eles mudaram. Estão lançando!"

## Foco da semana
Um foco por vez, trocável em qualquer dia. Vale por dia sem jogo.

| Foco | Por dia | Preço | É o melhor quando |
|---|---|---|---|
| Físico | +1 de condição além da recuperação; com 3 dias ou mais, risco de lesão do próximo jogo x 0,75 | Ensaio parado | Dois jogos na semana |
| Tático | +2 de ensaio no jeito escolhido; +1 de entrosamento a cada 3 dias | -1 de condição | Semana cheia e um adversário para quem é preciso mudar |
| Folga | +1 de moral a cada 2 dias, o dobro para quem está abaixo de 40; +1 de condição | -1 no ensaio do jeito principal a cada 2 dias | Depois de derrotas, ou com o grupo para baixo |

Começa em Tático, no jeito que mais combina. O lucro aparece no fim de jogo em uma linha: "A semana de treino: pressão alta 48 > 58".

**Lesão de verdade:** o fator entra no risco da partida. Nunca se machuca alguém no treino: seria castigo sem escolha.

## Personalidades
Uma por jogador, para sempre, tirada dos dados sem ocupar o save. Cada uma tem **um** efeito que se explica em uma linha.

| Personalidade | Quem | Efeito |
|---|---|---|
| Líder | Os 2 com mais Liderança no elenco de origem | Com moral 70 ou mais, puxa o grupo: a moral volta para 58 em vez de 55. Com 30 ou menos, para 52 |
| Esquentado | Os 3 de menor Temperamento entre os outros | Moral por resultado em dobro, para cima e para baixo |
| Vaidoso | Sorteio pelo id, 1 em 5 dos que sobram | Gol dá +4 em vez de +2; ficar no banco tira 2 em vez de 1 |
| Caseiro | idem | Folga vale o dobro para ele |
| Festeiro | idem | Depois de vitória, +2 de moral e -3 de condição |
| Dedicado | idem | Treino tático não cansa |
| Calado | idem | Toda mudança de moral pela metade, menos promessa quebrada: -16 em vez de -12 |

Cerca de 3 ou 4 de cada por elenco. Ninguém fica "ruim" por ter uma delas.

## Promessas
Nascem de respostas da caixa de entrada. Ficam em uma lista no vestiário, com o que falta. No máximo 3 abertas; com 3, acontecimentos com promessa não entram no sorteio.

| Promessa | Cumpre se | Prazo |
|---|---|---|
| Ser titular | Começar 2 jogos | 4 rodadas |
| Jogar na posição | Começar 2 jogos em posição natural | 4 rodadas |
| Descansar | Não entrar no próximo jogo | 1 rodada |
| Renovar (só em E04) | Assinar | 30 dias |

- **Cumpriu:** moral dele +8, grupo +1, e o Zé rasga o papel (`promessa-cumprida`).
- **Quebrou:** moral dele -12, grupo -2 se ele for Líder, e `cobranca-promessa` chega de 2 a 6 dias depois. Sempre antes da quarta rodada.
- Machucado ou suspenso: o prazo para de contar. Saiu do clube, ou você saiu: a promessa some sem efeito.
- Na tela de escalação, quem tem promessa leva um ícone. Escalar contra a promessa na última rodada do prazo avisa antes, uma vez.

## Por que cada escolha é interessante
| Escolha | O que puxa para cada lado |
|---|---|
| Jeito do próximo jogo | O que ganha deste adversário contra o que o time sabe |
| Jeito a ensaiar | O próximo adversário contra os três seguintes, que aparecem na tela |
| Postura | Segurar o ponto provável contra buscar três |
| Foco | Pernas hoje, jeito amanhã ou cabeça do grupo |
| Prometer | Moral agora contra uma vaga presa por quatro rodadas |

## Casos difíceis
| Caso | Regra |
|---|---|
| Sem jeito escolhido (save de E02) | Usa o que mais combina, ensaio 60, 40, 20 |
| Trocar de clube | Ensaio, foco e promessas recomeçam no clube novo |
| Virada do ano | Ensaio cai um quarto, mínimo 20; promessas abertas somem |
| Expulsão | O jeito continua. O motor já reduz os setores de quem tem menos gente |
| Troca de jeito no último minuto do tempo | Aceita, conta como a troca daquele tempo e vale no começo do seguinte |
| Jogo rápido | Mesma regra, com a troca oferecida no intervalo |
| Amistoso do menu | Usa a regra nova, ensaio 70 nos dois lados, sem foco nem promessa |
| Duas promessas que se contradizem (descansar e ser titular) | A segunda não é oferecida enquanto a primeira está aberta |
| Promessa de posição e a formação não tem a posição | O aviso diz qual formação tem |
| Todos os líderes saíram do clube | Ninguém puxa o grupo; não se cria líder |

## Como medir
`tools/dotnet/Balance` ganha o modo `--matrix`: joga cada casa da tabela acima e reprova fora da faixa. É a condição para aceitar qualquer mudança de número.

| Medida | Faixa |
|---|---|
| Jeito certo contra errado, entre iguais, Equilibrada, ensaio 80 contra 70 | 0,20 a 0,40 ponto |
| Cada jeito contra os outros quatro, na média, ensaio igual | 48 a 52% dos pontos |
| Cada postura é a melhor em pelo menos uma casa, por 0,02 ou mais | 5 de 5 |
| Uma postura é a melhor em quantas casas | no máximo 50% |
| Jeito certo com ensaio 30 contra jeito neutro com 80 | ganho menor que 0,08 |
| Faixas de `season.md` (gols, empates, pontos) | continuam valendo |

Duas mil partidas por casa têm erro de 0,03 ponto: servem para ver tendência. Para aprovar, 10.000.

## Telas
Painel de 1600x900. A moldura da carreira ocupa 0 a 280 na esquerda e 0 a 96 no alto. Conteúdo: **x 288 a 1592, y 104 a 892**. Posições em múltiplos de 4. Molduras e letras de `art.md`.

### Abas de "Elenco e tática"
Faixa em x 288, y 104, 1304x52: `Time` (a tela que já existe), `Jeito de jogar`, `Vestiário`. Aba em `tab-on` e `tab-off`, 240x48, Jersey 15 de 28. O resto da tela começa em y 160. Ao lado do menu, o item segue um só.

### Jeito de jogar (E03-01)
| Peça | x, y | Tamanho | O que mostra |
|---|---|---|---|
| Painel "O seu jeito" | 288, 160 | 428x532 | Cinco botões de 396x84, em x 304, a partir de y 224, de 92 em 92: ícone 48, nome, medidor de ensaio de 10 casas, e "leva jeito", "dá conta" ou "sofre" |
| Painel "Quem ganha de quem" | 724, 160 | 436x532 | Estrela de cinco pontas, centro em 942, 444, raio 168. Cada ponta é um ícone 64x64. Seta cheia para quem ganha. Meu jeito em siena, o deles com a cor do clube na borda |
| Painel do adversário | 1168, 160 | 424x532 | Escudo 96x112 em 1188, 232; nome; Força, Fraqueza e Setor mais fraco, uma linha de 24 cada, com ícone |
| Painel "Postura" | 288, 700 | 868x192 | Cinco botões de 160x72 em y 760; embaixo, duas barras: "Nossas chances" e "Chances deles" |
| Painel "Próximos" | 1168, 700 | 424x192 | Quatro linhas: escudo 36x40, nome e ícone do jeito deles |

Acima da estrela, uma frase grande de 36: "Contra-ataque ganha de Pressão alta". Quando perde: "Cuidado: eles ganham do seu jeito".

**Anima:** ao escolher, a seta do duelo acende em 3 quadros e os dois ícones se empurram 4 px; a barra de chances conta até o valor. Reduzir movimentos: troca direta.

**Vazio:** sem próximo jogo, o painel do adversário diz "A temporada acabou. O quadro pode descansar."

### Vestiário (E03-02)
| Peça | x, y | Tamanho | O que mostra |
|---|---|---|---|
| Cena | 288, 160 | 1304x384 | `lockers` a 4 px por pixel, com corte no meio. Até 8 jogadores sentados ou de pé, 128x128, pés em y 520, de 156 em 156 a partir de x 352. Em cima de quem importa, balão como na tela inicial |
| Painel "Foco" | 288, 552 | 512x340 | Três botões de 480x76: Físico, Tático, Folga, com efeito em uma linha. No Tático, seletor do jeito a ensaiar |
| Painel "Promessas" | 808, 552 | 384x340 | Até 3 cartões de 352x84: rosto 72, promessa e casinhas do que falta. Vazio: "Nenhuma palavra empenhada." |
| Painel "O grupo" | 1200, 552 | 392x340 | Moral média, entrosamento e líderes; lista dos 3 mais animados e 3 mais para baixo |

A cena muda com o foco: no Físico, halteres; no Tático, quadro com setas; na Folga, rádio e sanduíche. Depois de derrota, todos sentados.

### Ficha do jogador (E03-03), janela
960x640, em x 320, y 130. À esquerda, jogador 192x192 respirando sobre a cor do clube, número e personalidade com a linha do efeito. À direita, força por posição (até 4), condição, moral, jogos, gols e média. Embaixo, promessa aberta e a última resposta dele. Abre em qualquer toque longo ou no botão "Ficha"; Esc fecha.

### Faixa do pré-jogo (E03-04)
Em `PreMatch`, faixa em x 32, y 740, 1536x128: meu jeito, seta do duelo, o deles, e o botão "Mudar o jeito". Trocar aqui não sai da tela.

### Janela na partida (E03-05)
No banco da partida ao vivo, aba "Jeito": os cinco ícones com ensaio, 88x88, de 96 em 96, e o aviso "Uma troca por tempo". No intervalo, junto da fala. Faixa do Tião no topo: 720x72, 2 s, sem parar o jogo.

## Arte pedida
| Peça | Tamanho em pixel de arte | Usa |
|---|---|---|
| Ícones dos 5 jeitos | 16x16 e 32x32, brancos | Tudo |
| Ícones das 7 personalidades | 12x12 | Ficha, elenco, vestiário |
| Ícone de promessa, aberta e vencendo | 12x12 | Elenco |
| Ícones de foco, 3 | 16x16 | Início, vestiário |
| Setas do duelo, acesa e apagada | 24x12, 3 quadros | Estrela |
| Quadro tático, halteres, rádio com sanduíche | 64x48, 48x24, 48x24 | Cena |
| Postura em miniatura, 5 | 32x24, campo com pontos | Botões |

Jogadores e armários já existem (`player.png`, clipes `sit`, `breathe`, `clap`, `talk`; `lockers`).

## Acontecimentos
Mesmo formato de `inbox-events.md`, lido pelo mesmo script. Textos **(sugestão)**: falta a leitura de quem não escreveu. Efeitos novos: `Drill±n` (ensaio do jeito atual) e `Promise:starter`, `Promise:place`, `Promise:rest`. Gatilhos novos: `FocusPhysical`, `FocusTactical`, `FocusRest` (o foco de hoje), `SameStyle` (manjado), `StyleWon` e `StyleLost` (jeito certo ou errado no último jogo, há até 3 dias, com vitória ou derrota). Sujeitos novos: as sete personalidades, `Leader`, `Hothead`, `Vain`, `Homebody`, `Partygoer`, `Hardworker` e `Quiet`.

`cobranca-promessa` e `promessa-cumprida` só chegam pela regra das promessas.

### prancheta · A prancheta sumiu
quando: FocusTactical | sujeito: None | peso: 8
TIAO: Sumiu a prancheta com as jogadas. Achei uma folha dela na horta. Mastigada, mas só até a parte do escanteio.
- A O Ventania é espião => 60: O elenco riu e decorou tudo para não depender de papel. [Squad+2, Drill+6] / 40: Ele comeu também a cópia. Treinamos de memória, cada um com a sua. [Squad+2, Drill-4]
- B* Desenha outra, Tião => 100: Ele desenhou bonito. Ninguém sabe qual bolinha é quem. [Drill+2]
- C Joga sem prancheta mesmo => 100: Saiu um treino solto e alegre. A tática ficou para amanhã. [Squad+3, Drill-3]

### cone · O décimo segundo cone
quando: FocusTactical | sujeito: Starter | peso: 8
TIAO: {p} driblou onze cones e abraçou o décimo segundo. Diz que aquele ali marcou com respeito.
- A O cone fica no time => 100: Ganhou colete e nome. Ninguém conta qual, com medo de ofender. [Squad+3, Drill-2]
- B* De novo, sem abraço => 100: Fez certinho, olhando de lado para o cone. [Player-2, Drill+4]

### treino-aberto · Treino com plateia
quando: FocusTactical | sujeito: None | peso: 9
JUCA: A torcida quer ver o treino tático. Prometo silêncio. Trouxe só metade da bateria.
- A Podem entrar => 50: Aplaudiram até passe de dois metros. O time se soltou. [Crowd+5, Squad+2] / 50: Gritaram a jogada ensaiada antes de ela acontecer. [Crowd+5, Drill-6]
- B* Domingo vocês veem => 100: Ficaram no portão, adivinhando pelo barulho. [Crowd-2, Drill+4]

### nome-jogada · A jogada precisa de nome
quando: FocusTactical | sujeito: Hardworker | peso: 8
TIAO: {p} passou a noite criando uma jogada. Chamou de "Pão de Queijo": junta todo mundo e sai um quentinho de trás.
- A Entra no repertório => 60: Funcionou no treino. O Zé pediu a receita com recheio. [Player+6, Drill+5] / 40: Juntou todo mundo e ninguém saiu. [Player+4, Drill-2]
- B* Treina no fim do dia => 100: Ele treinou sozinho, fazendo os onze papéis. [Player+2, Fit-4]
- C Uma coisa por vez => 100: Guardou no caderno, junto com outras quarenta. [Player-4, Drill+2]

### manjado · Todo mundo já sabe
quando: SameStyle | sujeito: None | peso: 12
KATIA: Até a minha tia sabe como o seu time joga, e ela acompanha vôlei. Vai continuar tudo igual?
- A Saibam, e nos parem => 100: A frase virou cartaz. O outro lado também leu. [Squad+3, Crowd+2, Drill+2]
- B* Você vai ver domingo => 100: Ela anotou "mistério" e sublinhou duas vezes. [Crowd+1]
- C Sua tia quer vaga aqui? => 70: A tia ligou no ar e acertou três escalações. [Crowd+4, Board-2] / 30: A tia aceitou. Precisamos explicar que era brincadeira. [Board-3, Squad+2]

### receita · O adversário quer a receita
quando: StyleWon | sujeito: None | peso: 10
TIAO: O treinador deles me parou no corredor e perguntou como a gente fez aquilo. Falei que é segredo de família.
- A Conta errado para ele => 50: Ele anotou tudo. Coitado do próximo time dele. [Squad+3, Drill+2] / 50: Ele riu, trocou e ainda contou uma melhor. [Squad+2]
- B* Segredo bem guardado => 100: Você guardou tão bem que o Tião também não lembra. [Drill+2]

### padaria · A conversa da padaria
quando: StyleLost | sujeito: None | peso: 11
JUCA: A padaria montou o seu time com sachê de açúcar e ganhou do que a gente viu domingo. O sachê correu mais.
- A Quero ver esse esquema => 60: O desenho era bom. Faltava só avisar que são onze. [Crowd+4, Drill+3] / 40: O vento levou o meio de campo inteiro. [Crowd+3]
- B* Sachê não cansa, Juca => 100: Ele concordou e pediu um café para pensar. [Crowd+1]
- C Padaria faz pão => 100: O padeiro tirou a foto do time da parede. Com prego e tudo. [Crowd-4, Board+1]

### musculacao · Peso novo na academia
quando: FocusPhysical | sujeito: None | peso: 9
PACHECO: Chegou um halter de 40 quilos. Três atletas tentaram mover ao mesmo tempo. Moveram 11 centímetros.
- A Hoje ninguém força => 100: Registrei a decisão em duas vias. [FitAll+2]
- B* Com você junto, pode => 100: Contagem correta, postura correta, nenhuma foto no espelho. [FitAll+1, Squad+1]
- C Quem mover leva o almoço => 50: Moveram 3 metros. Dona Cida dobrou o feijão. [Squad+4, FitAll-4] / 50: O halter venceu. O almoço foi coletivo mesmo assim. [Squad+2, FitAll-2]

### corrida-morro · O morro da igreja
quando: FocusPhysical | sujeito: None | peso: 9
TIAO: Marquei corrida até a igreja do morro. Metade do time subiu, e a outra metade quis ficar para a missa.
- A Busca com o sino => 100: Desceram em tempo recorde. O padre pediu o nome do método. [FitAll+2, Squad-2]
- B* Deixa assistirem => 100: Voltaram leves. O joelho de ninguém reclamou. [Squad+4]

### soneca · A soneca do elenco
quando: FocusRest | sujeito: None | peso: 9
CIDA: Dei folga de panela e achei sete jogadores dormindo na despensa. Cobri todos. Um pediu história.
- A Conta a história, Cida => 100: Era a da galinha teimosa. Três acordaram para ouvir o fim. [Squad+4, FitAll+1]
- B* Deixa dormir => 100: Acordaram às quatro, com marca de saco de arroz no rosto. [FitAll+2]
- C Despensa não é quarto => 100: Saíram pedindo desculpa ao arroz. [Squad-3, Drill+2]

### pescaria · Folga no açude
quando: FocusRest | sujeito: Quiet | peso: 9
TIAO: {p}, que nunca fala nada, convidou o elenco para pescar. Foi a frase mais comprida dele no ano.
- A Vai todo mundo => 70: Voltaram sem peixe e com assunto para um mês. [Squad+5, Player+6] / 30: Ele contou 40 histórias de uma vez. Estão todos cansados de ouvir. [Squad+2, Player+8]
- B* Vai quem quiser => 100: Foram quatro. Em silêncio, como ele gosta. [Player+5, Squad+1]
- C Folga é em casa => 100: Ele fez que sim com a cabeça. Foi o fim da conversa. [Player-5, FitAll+1]

### capitao-fala · O discurso do líder
quando: AfterLoss | sujeito: Leader | peso: 11
TIAO: {p} quer falar com o grupo antes de você. Escreveu três folhas. A primeira é só para pedir silêncio.
- A A palavra é sua => 70: Na segunda folha já tinha gente de pé. [Squad+5, Player+4] / 30: Na terceira folha já tinha gente sentada de novo. [Squad+1, Player+2]
- B* Falamos nós dois => 100: Você abriu, ele fechou, e o Zé chorou no meio. [Squad+3, Team+1]
- C Hoje falo eu => 100: Ele dobrou as folhas em aviãozinho. Voava bem. [Player-5, Squad-1]

### esquentado · A porta do vestiário
quando: AfterLoss | sujeito: Hothead | peso: 11
ZE: {p} discutiu com a porta do vestiário, e a porta não respondeu. Foi o que deixou ele mais bravo.
- A Ele conserta, com calma => 100: Trocou a dobradiça e pediu desculpa a ela. A porta range menos. [Player+4, Board+1]
- B* Uma volta no campo => 70: Voltou rindo de si mesmo. [Player+3, Fit-3] / 30: Deu quatro voltas. Brigou com a trave na terceira. [Player-2, Fit-6]
- C Banco para esfriar => 100: Esfriou. A porta assistiu de longe. [Player-8, Squad+2]

### espelho · O dono do espelho
quando: AfterWin | sujeito: Vain | peso: 10
ZE: {p} mandou fazer um espelho para ver o próprio número nas costas. Virou de lado e perguntou se engorda.
- A Ficou ótimo em você => 100: Foi treinar penteado. Cabeceou duas vezes, por cima do penteado. [Player+7, Squad-2]
- B* Espelho é de todos => 100: Agora tem fila e senha. [Squad+2, Player-1]
- C Olha o jogo, não o vidro => 100: Ele olhou o jogo no reflexo. [Player-5, Squad+3]

### saudade · A mala do fim de semana
quando: Any | sujeito: Homebody | peso: 11
LOURDES: {p} está com saudade de casa. A mãe mandou doce, retrato e uma cadeira. Ele quer dois dias lá.
- A Pode ir, leva a cadeira => 100: Voltou de rosto novo e com doce para trinta pessoas. [Out:2, Player+10, Squad+1]
- B* A mãe vem para cá => 70: Ela chegou, arrumou o alojamento e ficou amiga da Dona Cida. [Player+7, Squad+2] / 30: Ela e a Dona Cida discordaram do feijão. Estamos em trégua. [Player+5, Squad-2]
- C Depois do jogo ele vai => 100: Ele contou os dias no quadro tático. [Player-5]

### festa-surpresa · A festa era surpresa
quando: AfterWin | sujeito: Partygoer | peso: 10
CIDA: {p} marcou festa surpresa para o elenco. Avisou todo mundo, menos o aniversariante, que não existe.
- A Eu levo o bolo => 60: Cantaram parabéns para o Ventania. Ele apagou a vela em seis minutos. [Squad+6, FitAll-5] / 40: Foram embora cedo, com prato de bolo na mão. [Squad+5, FitAll-2]
- B* Só até as dez => 100: Às dez e um começou a festa de despedida da festa. [Squad+3, FitAll-3]
- C Hoje não tem festa => 100: Ele foi perguntar quem faz anos amanhã. [Player-4, Squad-1]

### marcador · Sombra
quando: Any | sujeito: Hardworker | peso: 9
TIAO: {p} treinou marcação a semana toda e não parou mais. Seguiu o carteiro por dois quarteirões.
- A Marca o melhor deles => 70: No treino ninguém recebeu uma bola limpa. Nem o carteiro. [Player+6, Drill+4] / 30: Marcou tão de perto que trocaram de chuteira. [Player+4, Squad+2]
- B* Descansa essa sombra => 100: Ele foi para casa. O cachorro dele não teve sossego. [Player-1, Fit+4]

### titular-cobra · Uma conversa sobre lugar
quando: Any | sujeito: Benched | peso: 12
TIAO: {p} trouxe um caderno com os minutos que jogou. É um caderno fino.
- A Você joga. Dou a palavra => 100: Ele datou, assinou e guardou a sua cópia com o Zé. [Player+10, Promise:starter]
- B* Mostra no treino => 100: Saiu sem prometer nada. Você também não prometeu. [Player-3, Fit-2]
- C O lugar tem dono => 100: Resposta clara. O caderno virou bloco de recado. [Player-8, Squad+1]

### fora-de-lugar · Cada um no seu lugar
quando: Any | sujeito: Starter | peso: 10
TIAO: {p} diz que rende mais na posição de origem. Trouxe o testemunho da avó, do primo e de uma professora.
- A Volta para a sua posição => 100: A professora mandou um bilhete com estrelinha. [Player+8, Promise:place]
- B* O time precisa de você => 60: Aceitou, com a condição de reclamar às quintas. [Player-2, Team+1] / 40: Entendeu na hora. A avó ainda não. [Player+1, Team+2]

### pernas · As pernas pedem licença
quando: Any | sujeito: Tired | peso: 12
PACHECO: {p} correu 58 quilômetros em 20 dias. Recomendo um jogo sentado. Banco acolchoado ajuda em 0%.
- A Descansa no próximo jogo => 100: Anotado, com a sua assinatura. Ele dormiu antes de eu sair. [Player+3, Promise:rest]
- B* Vemos no dia => 100: Ver no dia não é protocolo. Vou ver também. [Player-1]
- C Preciso dele inteiro => 100: Levei gelo, maca e uma cópia do relatório. [Player+2, Fit-4]

### cobranca-promessa · Palavra é palavra
quando: Chain | sujeito: Any | peso: 1
TIAO: {p} veio falar da promessa que você fez. O Zé guardou a cópia assinada, com data e uma mancha de café.
- A Errei. Domingo eu acerto => 100: Ele apertou a sua mão e levou o Zé de testemunha. [Player+6, Squad+1, Promise:starter]
- B* As coisas mudaram => 100: Ele disse que entendeu. O armário dele disse outra coisa. [Player-6, Squad-2]
- C Aqui decido eu => 100: Decidiu. O vestiário inteiro ficou sabendo antes do almoço. [Player-12, Squad-3, Board+1]

### promessa-cumprida · O Zé rasgou o papel
quando: Chain | sujeito: Any | peso: 1
ZE: Você cumpriu o que prometeu para {p}. Rasguei o papel. Guardei um pedacinho, que papel assim a gente não acha mais.
- A* Palavra dada, Zé => 100: Ele contou para o elenco, o porteiro e uma chuteira. [Player+4, Squad+2]
- B Não precisava espalhar => 100: Ele espalhou que não era para espalhar. [Player+4, Crowd+1]

## Fora de E03
Treino por jogador, cursos, auxiliar contratado, instruções individuais, funções, marcação homem a homem, bola parada ensaiada, editor de formação. O motor já lê funções e instruções; só voltam se o teste aberto pedir.
