# Meu clube

summary: desenho de E06, com obras que mudam a cena do estádio, patrocinador com exigência, base e peneira, telas e 20 acontecimentos

Decisões do responsável pelo jogo em 01/01/2027. Números de partida, em `Resources/Data/club.json`. Depende do caixa de E04 (`market.md`). Referência: `../crates/rules/src/club_rules.rs`, `../crates/core/src/gestao/estadio.rs`, `patrocinio.rs` e `living_world/peneira.rs`.

## Em uma frase
Uma obra por vez, um patrocinador e uma garotada: quem joga deixa no clube uma marca que se vê na tela e continua lá quando vai embora.

## O que ficou de fora do jogo antigo
| No Rust | Aqui | Motivo |
|---|---|---|
| Quatro setores, preço por setor e por competição, sócios | Um estádio, um preço, bilheteria automática | Preço de ingresso vira planilha |
| Oito tipos de obra, iluminação obrigatória, estádio emprestado | Cinco obras de 3 níveis | Cada uma muda um desenho e um número |
| Quatro cotas de patrocínio, metas por competição, multa | Um patrocinador com uma exigência | Uma decisão boa no lugar de quatro mornas |
| Show, gramado de 0 a 100, clima, altitude | Gramado é uma obra; o resto sai | Não se decide nada com eles |

## Ritmo
**Uma decisão por mês.** A cada 4 rodadas chega a "Conversa do mês" do Astolfo, no máximo 5 por ano, sempre com uma destas, nesta ordem: patrocinador vencendo, obra pronta, base, obra parada por falta de escolha, sobra de caixa. É um aviso com o botão "Ver o clube". Ignorar não custa nada: a proposta de patrocínio espera 2 rodadas, e a obra espera sempre.

## Obras
Uma por vez. Paga metade no começo e metade na entrega. Prazo em rodadas; dias sem jogo fora da temporada contam 1 rodada por semana.

| Obra | Nível 1, 2, 3: custo em mil (Série C) | Rodadas | Muda no jogo | Muda na cena |
|---|---|---|---|---|
| Arquibancada | 300, 700, 1.500 | 5, 8, 12 | Bilheteria +12% por nível | Tábuas, cimento, anel coberto |
| Gramado | 120, 260, 500 | 2, 3, 4 | Risco de lesão em casa -10% por nível | Terra, remendo, listras |
| Centro de treino | 200, 450, 900 | 4, 6, 9 | Foco tático: +1 de ensaio a cada 2 dias no nível 1, e +1 por dia no 2 e no 3. Nível 3: +1 de condição por dia sem jogo | Campinho, galpão, academia |
| Casa da base | 180, 400, 800 | 4, 6, 9 | Peneira com +1 candidato por nível; talento +1 por nível | Varal, beliche, biblioteca |
| Vestiário | 100, 220, 400 | 2, 3, 4 | Moral volta para +1 por nível (56, 57, 58) | A cena do vestiário ganha pintura, ventilador, sofá |

- Custo x 1,2 na B e x 1,6 na A.
- Cada clube começa com níveis pela divisão e pela força: soma 1 a 3 na C, 4 a 7 na B, 7 a 11 na A. Os níveis são do clube e ficam quando você sai. Voltou anos depois? Estão lá, com uma placa: "Obra do tempo de (seu nome)".
- **Efeito só no clube de quem joga.** Os outros 59 têm níveis para mostrar na cena quando alguém assume, tirados da divisão, da força e do ano. Assim a economia de `market.md` não muda para eles.
- Os níveis dos outros sobem um a cada 3 anos, em média. Não simulam obra.
- Durante a obra da arquibancada, bilheteria -15%. Nas outras, nenhum prejuízo.
- Falta dinheiro na entrega: a obra para, com lona, até haver. Não se perde o que foi pago.

## Patrocinador
No começo do ano, ou quando o contrato acaba, chegam **3 propostas**. Contrato de 1 ano.

| Tipo | Paga por rodada, Série C | Exigência | Se falhar |
|---|---|---|---|
| Tranquilo | 15 | Nenhuma | |
| Com meta | 24 | Uma, conferida na data | Paga metade dali em diante |
| Ousado | 36 | Uma difícil, e um pedido estranho pela caixa de entrada | Vai embora na hora, diretoria -4 |

x 1,3 na B e x 2 na A, e +1% por ponto de reputação acima de 20. Exigências possíveis: estar até a posição da meta na rodada 10; 3 vitórias seguidas em algum momento; 20 gols até a rodada 12; começar 3 jogos em casa na Ofensiva ou acima; ter alguém da base em 5 jogos; não receber vermelho por 5 rodadas; passar da 1ª fase da copa.

As marcas são inventadas e engraçadas, com logotipo de 2 cores: Guaraná do Bigode, Colchões Soneca, Funerária Boa Viagem, Parafusos Aperta Mais, Rádio Roça, Supermercado Leve Dois, Tratores Devagar, Pão de Queijo da Cida (o favorito do elenco: +2 de moral ao assinar). Nenhuma parecida com marca de verdade, e **nenhuma casa de aposta**.

A marca aparece na camisa da cena do clube, na placa do campo e no jornal.

## Base
- **Peneira:** uma por ano, na semana depois da rodada 6. Vêm de 3 a 6 garotos de 16 a 18 anos. Cada um faz uma cena curta (drible, chute, defesa) e tem um comentário do Tião. Escolhem-se até 2.
- O comentário acerta o talento em 75% dos casos: "nunca vi igual", "promete", "esforçado". Quem joga aposta.
- **Casa da base:** até 6 garotos. Crescem na virada como os outros, com +1 por nível da casa. São do clube: quem sai não leva.
- **Subir ao profissional:** qualquer hora, um toque. Salário de 1 mil por rodada, contrato de 3 anos. Aos 19 anos, sobe ou vai embora.
- **Estreia:** na primeira vez em campo, a partida para 2 s: nome, idade, "da casa" e a mãe na arquibancada. Gol na estreia vira capa do jornal.
- Quem veio da base tem um ícone de casa para sempre, e a torcida aceita pior a venda dele (-5).

## Economia
| Entra | Sai |
|---|---|
| Patrocínio; bilheteria maior com a arquibancada; venda de garotos | Obra; salário dos garotos |

Na Série C, um clube do meio sobra perto de zero por ano. Com patrocínio "com meta", sobram cerca de 450 mil: uma obra de nível 1 ou 2 por ano, **ou** um reforço. Arquibancada nível 1 rende perto de 200 mil por ano e se paga em 18 meses. É a única que dá dinheiro, por isso é a mais cara e atrapalha enquanto sobe.

## O que torna cada decisão interessante
| Decisão | Um lado | O outro |
|---|---|---|
| Obra ou reforço | Fica para sempre, demora | Joga domingo |
| Arquibancada ou gramado | Dinheiro para depois | Menos gente no médico agora |
| Patrocínio ousado | Mais que o dobro | Uma exigência que mexe na tática |
| Garoto "esforçado" ou vaga guardada | Talvez o Tião tenha errado | Só cabem 6 |
| Subir aos 17 | Joga, cresce e ganha a torcida | Erra agora |

## Casos difíceis
| Caso | Regra |
|---|---|
| Sair do clube com obra no meio | O clube termina. Você vê se voltar |
| Cair de divisão | Patrocinador fica até o fim do ano; a seguinte vem com o valor da divisão nova |
| Exigência impossível por lesão ou calendário | A exigência de base só é oferecida se houver garoto; a de copa, se a copa ainda vem |
| Casa da base cheia na peneira | A escolha pede quem sai, com despedida curta e sem humilhar |
| Garoto sobe e o elenco tem 30 | Recusa com o motivo |
| Nível máximo em tudo | A conversa do mês passa a oferecer só patrocínio e base. Aparece a placa "Aqui não cabe mais nada" |
| Caixa negativo | Nenhuma obra começa. As que estão no meio param |
| Save de E05 aberto em E06 | Níveis pela divisão e força; patrocinador na próxima conversa |
| Clube pequeno que chega à Série A com nível 1 | Joga no mesmo estádio. Ninguém é proibido de jogar em casa |

## Medidas
| Medida, 20 temporadas x 20 seeds | Faixa |
|---|---|
| Clubes que passam por caixa abaixo de zero em algum ano | 5 a 15% |
| Obras completas por clube de quem joga, por ano | 0,7 a 1,5 |
| Anos para chegar ao nível 3 em tudo, na Série C | 8 ou mais |
| Cada obra é a primeira escolha do piloto cuidadoso em algum caso | 5 de 5 |
| Patrocínio ousado cumprido | 35 a 60% |
| Garotos da base que viram titulares em 5 anos | 1 a 3 por clube |
| Decisões por mês | 1 |

## Telas
Conteúdo em x 288 a 1592 e y 104 a 892. "Meu clube" entra no menu, ícone `club`.

### Meu clube (E06-01)
| Peça | x, y | Tamanho | Mostra |
|---|---|---|---|
| Cena | 288, 104 | 1304x472 | O estádio inteiro, 324x117 em pixel de arte, a 4. Cinco lugares clicáveis: arquibancada ao fundo, gramado no meio, galpão do treino à esquerda, casa da base à direita, porta do vestiário embaixo. Cada um com 3 versões e tapume de obra |
| Painel "Obra" | 288, 584 | 640x308 | Sem obra: cinco linhas de 48 com nível em 3 casas, efeito do próximo e custo. Com obra: barra, rodadas que faltam e o pedreiro trabalhando |
| Painel "Patrocinador" | 936, 584 | 324x308 | Logotipo 128x64, paga por rodada, exigência e quanto falta |
| Painel "Base" | 1268, 584 | 324x308 | Até 6 rostos de 72, idade; o que o Tião acha; "Subir" |

**Anima:** nuvens, bandeira, torcida que chega conforme a confiança, pedreiro na obra, garotos jogando bola, Ventania atravessando a cena em 90 s. Passar o foco em um lugar acende a borda dele.

### Inauguração (E06-02), cena
Tela inteira, 4 s, pulável: antes e depois lado a lado com uma cortina, prefeito e tesoura, fita, aplauso. O número novo conta.

### Três propostas (E06-03), janela
1200x560 em x 200, y 170. Três cartões de 376x440: logotipo, valor em 72, exigência com ícone, camisa com a marca. Mostra a conta do ano inteiro.

### Peneira (E06-04)
Tela inteira no campinho. Cada garoto entra, faz o lance em 2 s e fica na fila: cartões de 248x296 em y 560. Embaixo, comentário do Tião e vagas. Botões "Fica" e "Boa sorte". Quem não fica ganha um aperto de mão e um lanche da Dona Cida.

### Estreia (E06-05), faixa na partida
1600x200 em y 350, 2 s: rosto, nome, idade, "da casa", e a mãe com o cartaz.

### Placa (E06-06)
Na cena, tocar na placa mostra as obras do seu tempo. Vai para a aba Clube da galeria.

## Arte
Tudo pronto em `Resources/UI16/stage2/club/`: `scene` com os cinco lugares em `layout`; `stands`, `pitch`, `training`, `house` e `door` em `-1`, `-2`, `-3` e `-work`; `lockers-1` a `-3`; `worker-hammer`, `worker-wave`; `kid-1` a `kid-4` em `-run` e `-kick`; `sponsor-` das 8 marcas; `mayor`, `ribbon`, `mother`; ícones `mini-`. Vazios: `empty/academy`, `empty/sponsor`. As peças `stadium-1` a `-5`, `icon-` e `level-pip` são da primeira versão do desenho, com 5 níveis, e ficam sem uso.

## Avisos
Mesmo formato da tabela "Avisos" de `inbox-events.md`, lida pelo mesmo script. Textos **(sugestão)**.

| id | Quando | Quem | Texto |
|---|---|---|---|
| conversa-mes | Rodadas 4, 8, 12 e 16, e primeiro dia do ano, se houver assunto | PRESI | Nossa conversa do mês está marcada. Trouxe a planta do clube, um café e uma régua que é só minha. |
| obra-pronta | Obra entregue | TIAO | A obra acabou, chefe. O pedreiro chorou, o prefeito já está a caminho e a tesoura é dele. |

## Acontecimentos
Formato de `inbox-events.md`. Textos **(sugestão)**. Efeitos novos: `Works±n` (rodadas a menos ou a mais na obra; positivo adianta) e `Youth±n` (pontos de evolução para um garoto da casa, sorteado, aplicados na virada). Gatilhos novos: `Building`, `BuildDone` (até 7 dias), `SponsorOn`, `NoSponsor`, `YouthTrial` (semana da peneira), `YouthUp` (garoto subiu há até 7 dias), `MonthReview` (semana da conversa). Sujeito novo: `Academy` (veio da base e está no elenco).

### obra-barulho · A britadeira das sete
quando: Building | sujeito: None | peso: 12
TIAO: A britadeira começa às sete, junto com o treino. Ninguém ouve o apito, chefe. Estou apitando com bandeira, com espelho e com fé.
- A Obra só depois do almoço => 100: Os pedreiros vêm cedo para ver o treino. Um já corrigiu a linha de impedimento. [Works-1, Drill+3, Squad+1]
- B* Treinamos no barulho => 100: Falam por mímica. O goleiro pediu a barreira e recebeu um sanduíche. [Squad+2, Drill-1]
- C Que comecem às cinco => 100: A obra andou. O alojamento também: às cinco, estavam todos de pé, sem querer. [Works+1, FitAll-4]

### obra-fossil · Acharam um osso na obra
quando: Building | sujeito: None | peso: 10
PRESI: Acharam um osso enorme embaixo da arquibancada. Ou é dinossauro, ou é o churrasco de 1998. Eu estava no churrasco e não descarto nada.
- A Chama a universidade => 40: É de bicho muito antigo! Deu fila na rua. O Juca perguntou se ele era canhoto. [Works-1, Crowd+5] / 60: Era o churrasco. A professora assinou o laudo e pediu a receita à Dona Cida. [Works-1, Squad+3]
- B* Cobre e segue a obra => 100: Cobriram. Astolfo pôs uma placa em cima: "aqui não tem nada". Agora todos perguntam. [Board+1]

### tijolo-nome · Um tijolo com o seu nome
quando: Building | sujeito: None | peso: 12
JUCA: A torcida quer comprar tijolo com nome para ajudar a obra! O meu eu já escolhi: é o torto, que combina com as minhas faixas.
- A Vende a parede inteira => 70: Foram trezentos. Tem gente que leva a família para visitar o próprio tijolo. [Cash+30, Crowd+4] / 30: Foram trezentos, e todos queriam ficar perto da porta. O pedreiro começou de novo. [Cash+30, Crowd+3, Works-1]
- B* Uma fileira só => 100: Ficou bonita, com o torto no meio. O Juca passa e cumprimenta o tijolo. [Cash+10, Crowd+2]
- C Parede não é caderno => 100: O Juca escreveu o nome a giz. Choveu. Ele escreveu de novo. [Crowd-3]

### inauguracao · A tesoura do prefeito
quando: BuildDone | sujeito: None | peso: 16
PREFEITO: Vim inaugurar! Trouxe a tesoura, a fita e o discurso. A fita tem dois metros. O discurso, se desenrolar, dá a volta no campo.
- A Corta logo, prefeito => 60: Cortou a fita, o fio do microfone e o lenço do Astolfo. A cidade pediu bis. [Crowd+4, Board-1] / 40: Cortou e não disse nada. Foi o melhor discurso dele, e Astolfo ficou com a fita. [Crowd+4, Board+2]
- B* Só no intervalo => 100: Falou até a metade do segundo tempo. Teve aplauso, mas foi para um escanteio. [Crowd+2]
- C Quem corta é a Bia => 100: Ela cortou torto e perguntou quanto custou. Astolfo foi ver uma coisa lá fora. [Crowd+6, Board-1]

### patrocinio-estranho · Uma marca de respeito
quando: NoSponsor | sujeito: None | peso: 13
PRESI: A Funerária Boa Viagem quer patrocinar a camisa. O lema é "sem pressa, a gente espera". Pagam em dia e são muito educados. Talvez demais.
- A Dinheiro é dinheiro => 50: O elenco atravessa a rua olhando seis vezes. A torcida comprou a camisa do ano passado. [Cash+40, Squad-2, Crowd-2] / 50: O Juca adotou o lema: SEM PRESSA, MAS GANHA. O bairro inteiro já canta. [Cash+40, Crowd+3]
- B* Agradece e recusa => 100: Mandaram flores e um cartão: "até breve". Astolfo não dormiu bem. [Board-1]
- C Só na placa do fundo => 100: Ficou atrás do gol deles. O batedor do outro time lê e começa a pensar na vida. [Cash+15, Squad+1]

### patrocinio-foto · A foto do patrocinador
quando: SponsorOn | sujeito: Vain | peso: 11
PRESI: O patrocinador quer {p} numa propaganda, deitado numa rede. Ele aceitou antes de ouvir o resto. Já está treinando deitar.
- A Libera o dia inteiro => 60: Ele dormiu de verdade. Ficou tão natural que ninguém teve coragem de gritar "corta". [Cash+20, Player+6, Fit+2] / 40: Foram 140 fotos. Em 139, ele estava perguntando como tinha saído. [Cash+20, Player+5, Fit-4]
- B* Só depois do treino => 100: Ele chegou moído e caiu na rede com uma alegria que não se ensaia. [Cash+10, Player+2]
- C Manda o Tião => 100: Foi um sucesso. O elenco pediu autógrafo, e ele assinou sem levantar da rede. [Cash+20, Player-5, Squad+3]

### patrocinio-cor · Uma cor mais alegre
quando: SponsorOn | sujeito: None | peso: 11
PRESI: O patrocinador sugere uma camisa roxa com brilho. Disse "sugere" três vezes, olhando o contrato. Eu experimentei uma e acendi a garagem.
- A Só para treinar => 100: Brilha tanto que apagaram o refletor. O elenco diz que corre melhor aceso. [Cash+15, Squad+1]
- B* A nossa cor não muda => 100: O Juca abraçou o pano e saiu com a cor do clube no nariz. Astolfo devolveu a roxa. [Crowd+4, Board-2]
- C Um jogo, e só um => 100: O dinheiro entrou. A torcida também, e assistiu ao jogo inteiro de costas. [Cash+50, Crowd-7]

### menino-base · O menino da peneira
quando: YouthTrial | sujeito: None | peso: 16
TIAO: Na peneira tem um menino que dribla até a fila. Passou na frente de trinta, e os trinta aplaudiram. O que eu faço com ele, chefe?
- A Hoje treina com a gente => 70: Driblou o Tião, o horário e a salada. A base inteira quer aprender os três. [Youth+2, Squad+1] / 30: Ele dribla todo mundo e volta para driblar de novo. Falta ser apresentado ao gol. [Youth+1]
- B* Anota o nome dele => 100: Ele driblou a caneta duas vezes. Na terceira, escreveu o nome e prometeu tocar a bola. [Youth+1]

### base-almoco · Base come o dobro
quando: Any | sujeito: None | peso: 10
CIDA: Os meninos da base comem o dobro dos profissionais. Ontem um repetiu três vezes e perguntou da janta. Ou compro panela nova, ou você me dá ordem.
- A Compra a panela grande => 100: É tão grande que tem eco. Os meninos estão crescendo, e a conta também. [Cash-10, Youth+2]
- B* Um prato, bem feito => 100: Um prato para cada um, sem repetir. O tamanho do prato, ela não comentou. [Youth+1]
- C Cada um traz de casa => 100: Ela provou uma por uma e devolveu com bilhete para as mães. As mães responderam. [Cash+5, Youth-1, Crowd-2]

### estreia-base · A rua inteira vem
quando: YouthUp | sujeito: Academy | peso: 18
LOURDES: {p} subiu para o profissional. A mãe dele reservou lugar para a rua toda: 38 pessoas e uma avó que vale por dez. Ele ainda não sabe.
- A Ele joga, e a rua vê => 100: A rua já ensaiou o apelido dele de criança. Ele ouviu e fingiu que não era com ele. [Player+10, Crowd+4, Promise:starter]
- B* Conta, mas com jeito => 100: Ele ficou branco, ficou vermelho e pediu mais dois ingressos. [Player+6]
- C Por ora, sem visita => 100: A rua pôs o rádio na calçada. Ele treinou sério, sem olhar para os lados. [Player-3, Drill+2]

### irmao-menor · O irmão é melhor
quando: Any | sujeito: Academy | peso: 11
TIAO: {p} jura que craque mesmo é o irmão mais novo. O irmão tem sete anos, veio junto hoje e já me perguntou quanto a gente paga.
- A Ele entra com o time => 100: Entrou de mão dada e arrumou a posição do lateral. A cidade quer saber quem é. [Player+5, Crowd+3]
- B* Pago em picolé => 100: Fechou em dois por semana, de uva. {p} assinou como testemunha, todo orgulhoso. [Player+4]

### busca-escola · O boletim na mesa
quando: Any | sujeito: Academy | peso: 11
LOURDES: {p} voltou a estudar à noite, e o boletim veio parar aqui. Dez em educação física. Em matemática, jogou fechado e perdeu de pouco.
- A Um dia para estudar => 100: Virou a nota no segundo tempo. Os meninos da base pediram para ver a caneta dele. [Out:1, Player+3, Youth+1, Crowd+1]
- B* A senhora ensina? => 100: Ela ensina fração com broa. A base foi ajudar, e agora sabe dividir por oito. [Player+2, Youth+1]
- C O futebol vem antes => 100: Ela dobrou o boletim e pôs na bolsa. No domingo, todas as mães já tinham lido. [Player-4, Crowd-4]

### gramado-tartaruga · Quem aparou a lateral
quando: Any | sujeito: None | peso: 9
ZE: Apareceu uma trilha aparada na lateral, certinha, de um palmo de largura. Fui seguindo. No fim dela estava o Ventania, com cara de expediente.
- A Contrata, com crachá => 100: Ele entrega a lateral em nove meses. O pedaço pronto já tem fila para pisar. [Squad+3, FitAll+1]
- B* Cerca e planta de novo => 100: Plantaram e puseram cerca. Ele agora está aparando a cerca, pelo lado de dentro. [Cash-3]

### refletor · O refletor pisca
quando: MonthReview | sujeito: None | peso: 11
PACHECO: Um refletor pisca 42 vezes por minuto. Medi com o relógio. No treino da noite, 3 zagueiros entraram no ritmo, e 1 pediu par.
- A Troca hoje mesmo => 100: Luz firme. A arquibancada descobriu um lateral que nunca tinha visto. [Cash-20, Crowd+2]
- B* Segura até o fim do mês => 100: O escanteio agora é ensaiado no compasso. A torcida pediu para ele parar de piscar. [Crowd-1, Squad+1]
- C Vende entrada de baile => 60: Encheu! O prefeito abriu a pista e só devolveu às onze. [Cash+15, Crowd+3] / 40: Veio pouca gente, mas Dona Cida tirou o Juca para dançar. Foi ela que conduziu. [Cash+10, Squad+3]

### ingresso-chuva · Goteira numerada
quando: MonthReview | sujeito: None | peso: 11
JUCA: A cadeira 14 tem goteira própria! O dono da cadeira se apegou e deu até nome: Rosângela. Agora quer saber se ela paga meia.
- A Conserta o telhado => 100: Secou. Ele guardou a última gota num vidro e já pode trazer a família. [Cash-15, Crowd+4]
- B* Dá um balde para ela => 100: O balde tem nome, número e lugar na foto oficial da torcida. [Crowd+2]
- C Ela paga inteira => 100: Ele pagou pelos dois. A arquibancada achou feio, e a Rosângela pingou mais forte. [Cash+3, Crowd-2]

### sala-trofeu · Espaço na prateleira
quando: MonthReview | sujeito: None | peso: 10
PRESI: Uma visita viu o espaço na sala de troféus e perguntou se era para alugar. Pus ali o meu troféu de bocha. É de vice, mas brilha.
- A Bocha também é esporte => 100: Virou o mais fotografado. Astolfo passa na frente o dia todo, sempre por acaso. [Board+3, Crowd+1]
- B* É o lugar da próxima => 100: Ficou só um papel: RESERVADO. O elenco passa para ver se ninguém mexeu. [Squad+2]
- C Põe a chuteira do Zé => 100: O Zé escolheu o melhor par e ficou de guarda. O elenco levou janta para os três. [Squad+4, Board-2]

### doacao-bairro · A horta do estádio
quando: MonthReview | sujeito: None | peso: 10
CIDA: Plantei couve atrás do gol do fundo. Cresceu tanto que o bandeirinha perdeu o escanteio de vista. Tem couve para a cidade. Me diz para onde vai.
- A Leva para o bairro => 100: A fila passou a da bilheteria. O Juca ganhou um maço e balançou feito bandeira. [Crowd+5]
- B* Fica na cozinha => 100: Couve no almoço, na janta e no suco. O elenco corre mais, talvez do suco. [FitAll+2, Crowd+1]
- C Vende na feira => 100: Astolfo cuidou da barraca e não deu desconto nem para a mãe. Voltou radiante. [Cash+6, Board+1]

### obra-atraso · O pedreiro é do rival
quando: Building | sujeito: None | peso: 11
TIAO: O pedreiro torce para o rival. Nunca errou um prumo, mas a parede nova saiu com um tijolo da cor deles. Bem no meio, chefe.
- A Deixa, e elogia o prumo => 100: Ele ficou sem graça e adiantou serviço. O tijolo virou ponto de foto, com careta. [Crowd+3, Works+1]
- B* Troca esse tijolo => 100: Ele trocou. Levou um tempão, e foi o enterro mais bonito que um tijolo já teve. [Works-1]
- C Convida para um jogo => 70: Ele veio, gostou do amendoim e, na segunda, o tijolo apareceu pintado. [Crowd+2, Works+1] / 30: Ele veio com a camisa do rival e de capacete. O elenco elogiou a prudência. [Crowd-1, Squad+2]

### obra-vaga · A obra chegou na vaga
quando: Building | sujeito: None | peso: 14
PRESI: O projeto da obra passa por cima da minha vaga. Assinei sem ler, porque a maquete era linda. Na maquete tem até um carrinho guinchado. É o meu.
- A Obra não faz curva => 100: Ele estaciona na rua, com um retrato da vaga no painel. [Works+1, Board-5]
- B* Desvia um pouquinho => 100: Ficou uma curva que ninguém explica. Vieram três arquitetos ver, e um tirou o chapéu. [Works-1, Board+4]
- C Faz a vaga no telhado => 60: Ficou pronta, com vista para a serra. Ele já subiu. O carro, estamos estudando. [Cash-20, Board+6] / 40: Na entrega, o Ventania já estava estacionado lá em cima. Ninguém sabe desde quando. [Cash-20, Board+2, Crowd+3]

### nome-estadio · O nome do estádio
quando: BuildDone | sujeito: None | peso: 12
PREFEITO: Com a obra pronta, o estádio merece nome novo! Trouxe nove sugestões, para ninguém dizer que eu imponho. Todas começam com Hermínio.
- A A torcida vota => 70: Ganhou o nome de sempre. Só um votou contra, e estava de faixa no peito. [Crowd+6] / 30: MIMOSÃO, por causa da vaca do Seu Nonô, perdeu por dois votos. O elenco fez campanha. [Crowd+5, Squad+2]
- B* O nome fica como está => 100: Ele guardou a lista no paletó. Há uma ponte que ainda não se decidiu. [Crowd+2]
- C O bebedouro está livre => 100: Bebedouro Hermínio. Ele tomou o primeiro copo de pé, com a banda tocando. [Board+2, Crowd+1]

## Fora de E06
Ingresso por setor, sócios, banco, contabilidade, clima, aluguel para show, mudar escudo ou cores, construir outro estádio, patrocínio de aposta.
