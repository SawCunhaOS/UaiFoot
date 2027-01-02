# Copas e estadual

summary: desenho de E05, com estadual de cinco jogos, Copa do Brasil de 64 clubes em jogo único, calendário de 2027, peso de divisão, telas e 20 acontecimentos

Decisões do responsável pelo jogo em 01/01/2027. Números de partida, em `Resources/Data/cups.json`. Referência: `../data/sample/competicoes/copa-do-brasil-2027.ron`, `estadual-*.ron` e `../crates/core/src/competitions/`.

## Em uma frase
O ano começa com um campeonato curto contra vizinhos e, no meio da liga, uma quarta-feira pode derrubar um gigante ou cansar o time para domingo.

## O que mudou em relação ao jogo antigo
| No Rust | Aqui | Motivo |
|---|---|---|
| 27 estaduais, cada um com a sua fórmula e até 11 datas | Uma fórmula só, 8 clubes, 3 a 5 jogos | Cabe em 30 minutos e se explica em uma linha |
| Copa do Brasil com 126 clubes, bye e jogos de ida e volta | 64 clubes, seis fases, jogo único | Cada quarta decide alguma coisa |
| Nordeste, Verde, Sul-Sudeste, Supercopa | Fora | Repetem a mesma emoção |

## Estadual
- **Quem joga:** os 8 clubes mais fortes do estado de quem treina; o seu entra sempre. Todos os 27 estados têm 8 ou mais clubes nos dados.
- **Fórmula:** dois grupos de 4, jogos só de ida (3 rodadas). Os 2 primeiros vão à semifinal: 1º de um grupo em casa contra o 2º do outro. Final em jogo único, na casa de quem fez mais pontos.
- **Empate** na semifinal e na final: direto para os pênaltis.
- **Grupos:** o sorteio separa os 2 mais fortes, e o resto é livre.
- **Meta:** não muda a da diretoria. Título +6 na diretoria, +10 na torcida, +4 de reputação. Cair na primeira fase: -3 na torcida.
- **Nos outros 26 estados** ninguém joga: o campeão sai de um sorteio com peso pela força, para o jornal.
- Cartões do estadual zeram no fim dele. Cansaço, moral e lesão são os da carreira.

## Copa do Brasil
- **Quem joga:** os 60 clubes das três séries e os 4 mais fortes da reserva. Potes: 32 mais fortes contra 32 outros, só na primeira fase. Depois, sorteio livre a cada fase, sem chave pronta.
- **Jogo único.** O sorteio diz quem joga em casa. Empate: prorrogação de 30 minutos e pênaltis, com a tela de pênalti.
- **Suspensão por amarelos** é separada da liga: 2 na copa. Vermelho cumpre na próxima da copa.
- **Prêmio por fase vencida,** com E04: 60, 90, 150, 250, 400 e 900 mil. Sem E04, só confiança.

| Fase | Diretoria ao passar | Torcida ao passar | Ao cair |
|---|---|---|---|
| 1ª e 2ª | +1 | +3 | Torcida -2; diretoria -2 se o outro for de divisão abaixo |
| Oitavas e quartas | +3 | +5 | Torcida -1 |
| Semifinal | +5 | +8 | Nada |
| Título | +12 | +20, e reputação +12 | |

Derrubar clube de divisão acima dobra a torcida e vira capa do jornal.

## Peso de divisão
**Medido em 01/01/2027** com o motor atual e 4.000 confrontos de verdade: um clube da Série C elimina um da Série A em **50%** das vezes em casa e **33%** fora. A força média das divisões é quase igual nos dados (71, 69 e 67), então a zebra não é zebra.

Solução, só nas copas e no estadual: **por degrau de divisão de diferença, 15% a mais nas chances do time de cima e 15% a menos nas do de baixo** (em `ChanceBase`, como a tática). A tela diz: "Eles jogam duas divisões acima". Reserva conta como degrau abaixo da C.

| Peso por degrau | C elimina A, em casa | C elimina A, fora | C elimina B, casa e fora |
|---|---|---|---|
@@EDGE@@

Com o mando por sorteio, a média de C contra A fica em @@AVG@@%, dentro dos 10 a 25% do marco ou no limite dele. T021 mede com 10.000 e ajusta.

## Calendário de 2027
| Data | O que é |
|---|---|
| Seg 08/02 | O ano começa: janela, elenco, "Quem mudou" |
| Dom 14/02, 21/02, 28/02 | Estadual, 3 rodadas |
| Dom 07/03 e 14/03 | Semifinal e final |
| Qua 31/03 | Copa, 1ª fase |
| Dom 04/04 a 11/07 | Liga, 19 rodadas, com as quartas 21/04, 19/05, 16/06 e 07/07 |
| Qua 14/04, 28/04, 12/05, 02/06 | Copa: 2ª fase, oitavas, quartas, semifinal |
| Dom 18/07 | Final da Copa, e depois o fim da temporada |

- Regra para qualquer ano: estadual nos 5 domingos que começam 7 semanas antes da 1ª rodada; copa na quarta anterior à rodada 1 e nas quartas depois do 2º, 4º, 6º e 9º domingos; final no domingo depois da última rodada.
- Entre dois jogos do mesmo clube há sempre 3 dias ou mais. Nenhuma quarta tem liga e copa.
- Quem não está na data vê "Folga: a copa segue sem você" e avança direto.
- **Tempo:** no máximo 5 jogos do estadual e 6 da copa. No comum, 4 e 2: perto de 40 minutos a mais. A temporada fica em 3 h 20, e em 4 h 30 para quem chega às finais.
- **Chega no meio do ano** em outro clube: assume o que o clube novo ainda disputa.

## O que torna cada decisão interessante
| Decisão | Um lado | O outro |
|---|---|---|
| Poupar na quarta | Pernas para domingo | Torcida, prêmio, e a chance da vida |
| Entrar fechado contra um gigante | Empate leva aos pênaltis, que são meio a meio | Trinta minutos a mais nas pernas |
| Ordem dos batedores | O melhor primeiro | O melhor por último, se chegar lá |
| Estadual como teste | Ensaiar um jeito novo sem perder ponto | Perder do vizinho dói o ano inteiro |
| Usar os garotos | Crescem com 10 jogos | O adversário não está testando nada |

## Casos difíceis
| Caso | Regra |
|---|---|
| Copa na véspera de decisão aberta | O prazo das decisões conta a copa como dia de jogo |
| Menos de 14 disponíveis | A mesma liberação de emergência da liga |
| Dois clubes do mesmo estado na copa | Podem se cruzar. É clássico se forem rivais |
| Clube da reserva na copa ou no estadual | Joga com o elenco de origem, condição 95 e moral 55: não tem ficha na carreira |
| Demissão no meio da copa | O clube antigo segue sozinho |
| Fim da temporada com a final da copa por jogar | O fechamento espera. Demissão por meta só depois dela |
| Empate total no grupo do estadual | Critérios da liga, depois sorteio |
| Walkover ou W.O. na copa | Passa o outro |
| Save de E04 aberto em E05 no meio do ano | Copa e estadual começam só na temporada seguinte |
| Estado com mais de 8 fortes e o seu é o mais fraco | Entra no lugar do 8º |

## Medidas
| Medida | Faixa |
|---|---|
| C elimina A, mando por sorteio | 10 a 25% |
| B elimina A | 25 a 42% |
| Confrontos que vão aos pênaltis | 4 a 12% |
| Campeão da copa de fora da Série A | 15 a 40% dos anos |
| Dias entre jogos do mesmo clube | mínimo 3 |
| Pontos na liga de quem poupa na quarta contra quem não poupa | poupar vale de 1 a 3 por temporada |
| Duração da temporada | até 5 horas |

## Telas
Conteúdo em x 288 a 1592 e y 104 a 892. "Campeonato" vira "Competições", com abas em x 288, y 104, 1304x52: Série, Copa, Estadual.

### Copa, a chave (E05-01)
| Peça | x, y | Tamanho | Mostra |
|---|---|---|---|
| Cabeçalho | 288, 160 | 1304x72 | Taça 48, fase, próxima data, prêmio |
| Chave | 288, 240 | 1304x652 | Só das oitavas em diante: 4 colunas de 300, cartões de 288x64. Linha do meu caminho em siena. Antes das oitavas, lista da fase em duas colunas, com o meu jogo no alto, 640x120 |
| Passado | dentro do cartão | | Placar, e "(5 x 4 pên.)" |

Eliminado: faixa "Paramos aqui" e a chave continua navegável. **Anima:** quando um jogo acaba, o escudo do vencedor desliza para o próximo cartão em 0,3 s.

### Sorteio (E05-02), cena
Tela inteira, 6 s, pulável. Mesa de 1120x240 em x 240, y 520; globo com bolinhas 192x192 em x 704, y 300; Astolfo à esquerda e a moça do sorteio à direita, 192x192. A bolinha roda, abre, e o escudo do adversário cresce até 288x336. Mostra mando e divisão.

### Estadual (E05-03)
Dois grupos lado a lado, painéis de 644x360 em x 288 e 948, y 160: 4 linhas de 56, os 2 primeiros marcados com ícone e "semi". Embaixo, 1304x364 em y 528: jogos da rodada à esquerda; semifinais e final à direita.

### Noite de copa (E05-04)
Variação do pré-jogo: céu escuro, refletores acesos, faixa com a fase e, se for o caso, "Eles jogam duas divisões acima". A torcida do menor aparece com papel picado.

### Fim de jogo de mata-mata (E05-05)
`FullTime` com uma faixa de 1536x96: "Classificado!" ou "Fim da linha", prêmio contando e a próxima data.

### Taça (E05-06), cena
Reaproveita a festa do título com a taça `trophy-copa-nacional` ou `trophy-estadual`, já feitas. No estadual, a taça é a jarra amassada.

### Vídeo na copa (E05-07)
A cena de revisão que já existe na partida (`DecisionReviewed`) passa a valer nas copas, da semifinal em diante. O motor já faz.

## Arte pedida
| Peça | Tamanho |
|---|---|
| Globo do sorteio, 8 quadros; bolinha abrindo, 6 | 48x48; 16x16 |
| Moça do sorteio, parada e mostrando | 48x48, 4 quadros |
| Mesa do sorteio | 280x60 |
| Céu de noite e refletor aceso | 480x120; 32x64, 2 quadros |
| Papel picado caindo, 8 quadros | 120x80 |
| Linhas da chave: reta, canto, encontro | 8x8 cada |
| Faixas "Classificado" e "Fim da linha" | 192x24 |
| Jarra amassada | 48x64 |
| Ícones: copa, estadual, sorteio, degrau de divisão | 16x16 |

Taças da copa e do estadual, acesas e apagadas, já estão em `extra/gallery`.

## Acontecimentos
Formato de `inbox-events.md`. Textos **(sugestão)**. Gatilhos novos: `CupDraw` (até 2 dias depois do sorteio), `CupWeek`, `GiantWeek` (o próximo jogo da copa é contra divisão acima), `CupWon` e `CupLost` (até 3 dias), `CupFinal`, `CupDerby`, `AwayTrip` (próximo jogo da copa fora, em outro estado), `StateWeek`, `StateFinal`, `AfterExtraTime` (até 2 dias). Cerca de um em cada três acontecimentos do período vem daqui. `Cash` e `Drill` são de E04 e E03.

### sorteio · As bolinhas do sorteio
quando: CupDraw | sujeito: None | peso: 14
PRESI: Fui ao sorteio da copa. Pedi um adversário fácil. A moça explicou que é sorteio. Pedi de novo.
- A Venha quem vier => 100: Ele repetiu a sua frase para a bolinha. [Squad+4, Crowd+2]
- B* Traz o nome e um café => 100: Trouxe os dois. O café veio antes. [Board+1]
- C Manda o Ventania => 100: O jabuti já tem crachá. A moça pediu uma foto. [Crowd+4, Board-1]

### gigante · Vem aí um gigante
quando: GiantWeek | sujeito: None | peso: 15
JUCA: O adversário da copa tem piscina aquecida. Nós temos a goteira, que no verão também é morna.
- A Aqui eles vão suar => 100: A torcida fechou a rua e ensaiou até o minuto de silêncio. [Crowd+5, Squad+4]
- B* Respeito, mas sem medo => 100: Virou frase de caderno. Da Bia, para ser exato. [Squad+3]
- C A prioridade é a liga => 100: O Juca sentou no meio-fio. Faz uma hora. [Crowd-5, FitAll+2]

### camisa-troca · Quem troca de camisa
quando: GiantWeek | sujeito: Starter | peso: 10
TIAO: {p} já pediu a camisa do craque deles. Mandou bilhete, foto e o tamanho. O jogo é daqui a três dias.
- A Só se a gente vencer => 70: Ele treinou com a pressa de quem tem encomenda. [Player+6] / 30: Está dormindo com um cabide novo. [Player+4, Fit-2]
- B* Foco, depois a gente vê => 100: Ele guardou o bilhete na chuteira. [Player-1, Drill+3]
- C Troca só se for a minha => 100: O craque aceitou. Não sabemos o que fazer. [Squad+4, Board-1]

### zebra · A cidade não dormiu
quando: CupWon | sujeito: None | peso: 14
PREFEITO: Decreto ponto facultativo pela classificação! Vale até o meio-dia. Meio-dia e meia, se você discursar.
- A Discurso de um minuto => 60: Durou quarenta. O ponto facultativo virou feriado. [Crowd+6, FitAll-4, Board+2] / 40: Foi um minuto exato. Ele discursou os outros trinta e nove. [Crowd+5, FitAll-2]
- B* Temos jogo domingo => 100: Ele inaugurou o seu recado mesmo assim. [FitAll+2, Crowd+1]
- C Trocamos por um gramado => 70: Ele assinou embaixo de aplausos. Chega em oito anos. [Crowd+3, Board+1] / 30: Chegou em dois dias. Ninguém entende. [FitAll+3, Crowd+3]

### eliminado · A mala voltou cedo
quando: CupLost | sujeito: None | peso: 13
CIDA: Fiz marmita para a próxima fase. Não tem próxima fase. Tem marmita.
- A Almoço com a torcida => 100: Comeram cento e quarenta pessoas. Faltou fase, sobrou farofa. [Crowd+5, Squad+2]
- B* Guarda para domingo => 100: Domingo ninguém cozinhou. Todo mundo correu. [FitAll+2]
- C Hoje ninguém come => 100: Ela comeu na sua frente, sem tirar os olhos. [Squad-5, Drill+2]

### viagem-longa · Catorze horas de estrada
quando: AwayTrip | sujeito: None | peso: 12
TIAO: A viagem da copa dá catorze horas. O motorista conhece um atalho de dezesseis.
- A Vamos pelo atalho => 50: Vimos uma cachoeira, duas pontes e um parente do motorista. [Squad+5, FitAll-5] / 50: O atalho era uma festa de rodeio. Chegamos de chapéu. [Squad+6, FitAll-7]
- B* Estrada com parada => 100: Cinco paradas, todas do Tião. [FitAll-3, Squad+1]
- C Aluga um avião pequeno => 100: Chegamos descansados. O pequeno era modéstia do avião. [Cash-60, FitAll+2, Squad-1]

### hotel-galo · O galo do hotel
quando: AwayTrip | sujeito: None | peso: 10
PACHECO: Há um galo no hotel. Cantou às 3h10, às 3h40 e às 4h05. O elenco dormiu 5 horas em média.
- A Troca de hotel => 100: O novo é silencioso. Silencioso demais, disse o elenco, acordado. [Cash-15, FitAll+2]
- B* Tampão de ouvido => 100: Agora não ouvem o galo nem a preleção. [FitAll-1, Drill-1]
- C Contrata o galo => 60: Viajou de volta conosco. Mora com a Mimosa. [Squad+5, FitAll-3] / 40: O galo cobrou diária. [Squad+3, FitAll-3, Cash-2]

### poupar-copa · Dois jogos, um time só
quando: CupWeek | sujeito: None | peso: 14
TIAO: Quarta tem copa e domingo tem liga. Fiz duas escalações. Nas duas faltou gente.
- A Quarta é força máxima => 100: O elenco gostou. Os joelhos pediram reunião. [Squad+4, FitAll-2, Crowd+2]
- B* Misturo os dois => 100: Cada metade acha que é a titular. Ninguém corrigiu. [Squad+1]
- C Quarta jogam os meninos => 100: Os meninos já estão aquecendo. É segunda-feira. [Squad+1, Crowd-3, FitAll+2]

### penalti-treino · Fila na marca do pênalti
quando: CupWeek | sujeito: None | peso: 12
TIAO: Treinamos pênalti. Até o Zé bateu. Com jeito, com carinho e para fora.
- A Cem cobranças cada um => 60: No fim o goleiro já acertava o canto pelo cansaço do outro. [Drill+2, Squad+2, FitAll-3] / 40: A trave pediu substituição. [Squad+3, FitAll-3]
- B* Cinco bons e chega => 100: Cinco bons. O resto assistiu batendo palma. [Squad+2]
- C Goleiro escolhe o lado => 100: Ele escolheu. Erraram para o outro, por educação. [Squad+1, Team+1]

### estadual-vizinho · A cidade do lado
quando: StateWeek | sujeito: None | peso: 13
JUCA: Estadual é contra a cidade do lado. Meu cunhado torce para eles. O almoço de domingo está em risco.
- A Por você e pelo almoço => 100: O cunhado apostou a sobremesa. [Squad+3, Crowd+4]
- B* É só um jogo, Juca => 100: Ele traduziu a frase para a torcida como "é guerra". [Crowd+2]
- C Chama o cunhado também => 60: Vieram vestidos meio a meio, costurados no meio. [Crowd+5, Board+1] / 40: Eles brigaram pelo lugar na sombra. [Crowd+2]

### campo-torto · O campo tem subida
quando: StateWeek | sujeito: None | peso: 11
TIAO: Fui ver o campo do estadual. Um lado é mais alto. O zelador diz que o outro é que é mais baixo.
- A Treinar na ladeira => 100: Agora jogamos bem subindo. Descendo, ninguém para. [Drill+5, FitAll-3]
- B* Caprichar no sorteio => 100: Você treinou cara ou coroa por uma hora. [Squad+2]
- C Mandar nivelar => 50: Mandaram um homem com uma colher de pedreiro. [Cash-5, Board-1] / 50: O prefeito inaugurou a subida. [Crowd+3]

### taca-amassada · A taça do estadual
quando: StateFinal | sujeito: None | peso: 15
PREFEITO: A taça do estadual chegou amassada. Mandei desamassar. Agora parece uma jarra. É uma bela jarra.
- A Ganhamos e servimos suco => 100: Dona Cida já separou a laranja. [Squad+5, Crowd+2]
- B* O importante é erguer => 100: Ergueu para testar. Caiu uma tampa. [Squad+3]
- C Queremos uma nova => 100: Abriu licitação. O concorrente é a jarra. [Board+2, Crowd-1]

### final-terno · O terno da final
quando: CupFinal | sujeito: None | peso: 16
LOURDES: As mães fizeram um terno para você usar na final. Costuramos em dezoito. Cada manga tem um ponto de vista.
- A Visto com orgulho => 100: Uma manga chegou antes de você. A torcida adorou as duas. [Crowd+5, Squad+4]
- B* Uso o agasalho da sorte => 100: Elas fizeram uma colcha com o terno. É enorme. [Squad+3]
- C O Tião é do meu número => 100: Ele não tira desde quinta. Nem para dormir. [Squad+5]

### final-madrugada · Ninguém dorme na véspera
quando: CupFinal | sujeito: Leader | peso: 14
TIAO: São duas da manhã e {p} está no corredor contando os passos até o vestiário. São 212. Ele quer diminuir.
- A Conto com você => 100: Deram 208. Ele foi dormir campeão de alguma coisa. [Player+8, Squad+2, Fit-3]
- B* Chá e cama => 100: Dona Cida trouxe o chá e a autoridade. [Player+3, Fit+2]
- C Todo mundo no corredor => 50: Vinte e três pessoas contando baixinho. Foi bonito. [Squad+6, FitAll-4] / 50: Cada um chegou a um número. Discutem até agora. [Squad+2, FitAll-4]

### var-copa · O juiz da televisão
quando: CupWeek | sujeito: None | peso: 9
KATIA: Na copa tem árbitro de vídeo. O seu Nonô quer saber se ele pode rever a saída da Mimosa.
- A Foi lance legal => 100: Ele guardou a sua resposta num envelope lacrado. [Crowd+2]
- B* Pergunta para o juiz => 100: O juiz pediu as imagens. São da Mimosa mastigando. [Crowd+1, Squad+1]
- C Impedimento, claramente => 100: A Mimosa estava adiantada. A rádio fez mesa-redonda. [Crowd+3]

### reserva-heroi · O menino da quarta
quando: CupWon | sujeito: Youngster | peso: 12
BIA: Oi. {p} foi muito bem na copa. Por que ele não joga sempre? A minha professora também não soube responder.
- A Ele vai jogar mais => 100: Ela desenhou os dois times. Nos dois quem joga é ele. [Player+9, Promise:starter]
- B* Cada jogo é um time => 100: Ela escreveu "depende" e sublinhou de lápis de cor. [Player+3]
- C Porque ele tem prova => 100: Ele tinha mesmo. Foi bem nela também. [Player+2, Squad+1]

### premio-copa · O dinheiro da fase
quando: CupWon | sujeito: None | peso: 11
PRESI: Recebemos pela fase da copa. Já pensei em tudo: uma parte para o time e uma placa com o meu nome na outra parte.
- A Tudo para o time => 100: A placa saiu mesmo assim, de papelão. [Squad+5, Cash-20, Board-1]
- B* Guarda no caixa => 100: Ele guardou e foi visitar duas vezes. [Board+2]
- C Placa com todo mundo => 100: Ficou com quatro metros. O dele continua em cima. [Cash-10, Squad+4, Crowd+2]

### torcida-caravana · A caravana do Juca
quando: AwayTrip | sujeito: None | peso: 11
JUCA: Vamos em três ônibus. Um é para gente, um é para a bateria e um é para a farofa. Falta pagar o da farofa.
- A O clube paga a farofa => 100: Chegou antes de todo mundo e guardou lugar. [Cash-10, Crowd+6]
- B* Divide em dois ônibus => 100: A bateria viajou com farofa. O som ficou crocante. [Crowd+2]
- C Torçam de casa => 100: Ele ligou o rádio virado para a estrada. [Crowd-5, Board+1]

### prorrogacao-perna · Depois dos 120 minutos
quando: AfterExtraTime | sujeito: None | peso: 16
PACHECO: Foram 120 minutos. Medi 14 pares de pernas. Nenhum par concorda em ir ao treino amanhã.
- A Folga para todos => 100: Um agradeceu deitado. Os outros também, mas dormindo. [FitAll+5, Drill-3]
- B* Só piscina => 100: Não temos piscina. Usamos a caixa da Mimosa. [FitAll+3, Squad+2]
- C Treino leve => 100: Foi leve. Mesmo assim, três foram de maca por opção. [Drill+3, Squad-2]

### classico-copa · O mesmo vizinho de novo
quando: CupDerby | sujeito: None | peso: 15
JUCA: Caímos contra eles na copa também. Já repintei o pano. É o mesmo desenho, com mais raiva e menos espaço.
- A Canta mais alto => 100: O pano não tem mais fundo. É só tinta com vento. [Crowd+5, Squad+3]
- B* Guarda voz para o jogo => 100: Ele fala por bilhete desde ontem. Bilhetes com ponto de exclamação. [Crowd+2]
- C Pinta uma pomba => 50: Saiu parecendo o Ventania de asas. Ficou lindo. [Crowd+4] / 50: Acharam que era provocação. Era uma pomba. [Crowd-2, Squad+2]

## Fora de E05
Copa do Nordeste e outras regionais, Supercopa, ida e volta, gol fora, fórmula própria de cada estadual, vaga da copa pelo estadual. A Libertadores é E07.
