# Acontecimentos da caixa de entrada

summary: 48 decisões da temporada com textos em português, gatilhos, opções, chances e efeitos, mais 11 avisos, elenco de personagens e piadas que voltam; fonte de Resources/Data/events.json

Textos propostos em 01/01/2027 **(sugestão)** e reescritos no mesmo dia pela `game-story-editor`. Falta ler em voz alta com gente: só isso diz se tem graça. Regras de frequência e prazo: `season.md`, "Semana". Este arquivo é a fonte; `events.json` copia os textos sem mudar.

## Quem escreve
| Código | Quem | Voz | Aparência, em uma linha |
|---|---|---|---|
| TIAO | Tião, auxiliar, mineiro | Come quieto. Diminui problema grande e aumenta problema pequeno. "Trem" e "uai" só de vez em quando | Boné gasto, apito no pescoço, garrafa térmica debaixo do braço |
| CIDA | Dona Cida, da cozinha | Manda em todo mundo com carinho. Frase curta, ordem no fim | Avental xadrez, lenço no cabelo, colher de pau apontada para quem lê |
| PACHECO | Pacheco, do departamento médico | Exato, seco, sempre com um número. Nunca brinca com lesão | Jaleco impecável, prancheta, três canetas no bolso |
| PRESI | Astolfo, da presidência | Importante e avarento. Fala de si e da vaga dele na garagem | Terno azul, lenço no bolso, molho de chaves enorme |
| ZE | Zé, do roupeiro | Fala de chuteira como se fosse gente | Agulha atrás da orelha, pano no ombro, uma chuteira no colo |
| JUCA | Juca da Corneta, da torcida | Exagera, ama o time, cobra. Promete em nome dos outros | Corneta na mão, camisa de muitos anos, tinta até o cotovelo |
| KATIA | Kátia Prado, do rádio | Pergunta com a resposta dentro. Está sempre no ar | Fone enorme, microfone com espuma vermelha, sobrancelha erguida |
| LOURDES | Dona Lourdes, da Associação das Mães do Elenco | Doce e firme. Avisa o que já foi decidido | Óculos na corrente, bolsa grande, agulhas de tricô |
| BIA | Bia, 9 anos, torcedora | Pergunta simples que ninguém sabe responder | Camisa do time até o joelho, caderno, lápis atrás da orelha |
| PREFEITO | Hermínio, da prefeitura | Inaugura tudo. Discursa até em recado | Faixa no peito, tesoura de inauguração na mão |

Não escrevem, mas aparecem: **Ventania**, o jabuti mascote, com uma fita da cor do clube no casco; **Mimosa**, a vaca, malhada e séria; e Seu Nonô, dono dela.

**Respeito:** a graça está na situação e nunca em corpo, origem, fé, gênero, sexualidade, doença ou pobreza de alguém. Ninguém é burro por falar com sotaque, e o sotaque não é escrito letra por letra. Lesão não é piada: Pacheco é sério. A mascote é um jabuti porque não lembra apelido nem provocação de clube conhecido.

## Piadas que voltam
Só a da Mimosa depende de ordem, e por isso usa `Next`. As outras funcionam em qualquer sequência.

| Piada | Como cresce | Onde |
|---|---|---|
| A fuga do Ventania | O jabuti vive fugindo, devagar. Quem joga o conhece no primeiro recado e o reencontra em lugares piores | bem-vindo, jabuti, vaga, casaquinho, bebe, cobranca-classico, volta-antes, sequencia |
| A vaga do Astolfo | Ele cuida mais da vaga do que do clube, e perde a vaga para o jabuti | churrasqueira-nova, vaga, demissao |
| O pano do Juca | A torcida só tem um pano. Toda faixa é pintada por cima da anterior, e sempre falta alguma coisa | classico, cobranca-classico, faixa-torta, protesto |
| A Mimosa | Entra no treino, marca bem e, 14 dias depois, o dono vem buscar | vaca, e depois vaca-volta |

## Como ler
`{p}` é o jogador, `{club}` o clube, `{opp}` o próximo adversário. O texto trata quem joga por "chefe", sem gênero. A opção com `*` é a padrão quando o prazo vence. Cada opção tem um ou mais resultados, com a chance em por cento, a resposta e os efeitos. A opção é a fala de quem treina, do jeito que sairia da boca.

| Efeito | Mexe em |
|---|---|
| Board, Crowd | Confiança da diretoria e da torcida |
| Squad, Player | Moral do elenco todo, moral de `{p}` |
| FitAll, Fit | Condição do elenco todo, condição de `{p}` |
| Team | Entrosamento |
| Out:n | `{p}` fica fora por n dias |
| Next:id:n | Chama outro acontecimento daqui a n dias |

| Gatilho (`quando`) | Vale se |
|---|---|
| Any | Sempre |
| Preseason | Antes da primeira rodada |
| AfterWin, AfterLoss, AfterBigLoss | Último jogo, há até 3 dias; goleada é 3 ou mais |
| WinStreak, LossStreak | 3 ou mais seguidas |
| DerbyWeek | O próximo jogo é clássico |
| TopFour, BottomFour | Depois da 5ª rodada |
| LowBoard, LowCrowd, HighCrowd | Diretoria abaixo de 40; torcida abaixo de 35; torcida acima de 70 |
| Chain | Só entra por `Next` |

| Sujeito | Quem é |
|---|---|
| None | Ninguém |
| Any, Starter, Keeper | Qualquer um; titular; goleiro titular |
| Tired, Injured, Booked | Condição abaixo de 75; machucado; com 2 amarelos |
| Benched, Scorer, LowMorale | Sem jogar há 3 partidas; fez gol no último jogo; moral abaixo de 40 |
| Veteran, Youngster | 32 anos ou mais; 21 ou menos |

Sem ninguém que caiba no sujeito, o acontecimento não entra no sorteio. Limites: título 34 letras, texto 170, opção 24, resposta 120. Com `{p}` trocado por um nome de 24 letras, o texto fica em até 180.

## Acontecimentos

### churrasco · Churrasco de sábado
quando: AfterWin | sujeito: None | peso: 10
CIDA: O elenco quer churrasco para comemorar. Falaram que é coisa pouca. O açougue ligou perguntando de quem é o casamento.
- A Pode acender a brasa => 70: Teve viola até tarde. O grupo está mais unido e bem mais devagar. [Squad+5, FitAll-6] / 30: Comeram direito e foram dormir cedo. Dona Cida mediu a febre de três. [Squad+5]
- B* Só até as nove, hein => 100: Às nove em ponto apagaram a brasa. Às nove e dez, ela acendeu sozinha. [Squad+2, FitAll-2]
- C Hoje é salada, pessoal => 100: Comeram alface olhando para a churrasqueira. Astolfo adorou a conta. [Squad-4, Board+2]

### vaca · Tem uma vaca no campo
quando: Any | sujeito: None | peso: 8
TIAO: Entrou uma vaca no treino, chefe. Parou na lateral esquerda e, sendo justo, hoje ninguém passou por ali.
- A Deixa, ela marca bem => 60: Não passou ninguém. O lateral titular pediu uma conversa em particular. [Squad+4, Next:vaca-volta:14] / 40: Ela não gostou do apito. Foi o melhor treino de velocidade do ano. [Squad+2, FitAll-6, Next:vaca-volta:14]
- B* Bora para o outro campo => 100: O campo de cima tem subida. A vaca assistiu a tudo, sem dar opinião. [FitAll-2, Team+2, Next:vaca-volta:14]
- C Então hoje é folga => 100: Folga por motivo de vaca. Astolfo pediu isso por escrito e assinado por ela. [FitAll+5, Board-3]

### vaca-volta · Vieram buscar a Mimosa
quando: Chain | sujeito: None | peso: 1
TIAO: Seu Nonô veio buscar a Mimosa, aquela vaca do treino. Ela deitou na linha do impedimento e não sai. Ele deixou a decisão com você.
- A Ela fica mais uns dias => 100: Ganhou colete e crachá. O crachá, ela comeu. Astolfo quer saber quem autorizou. [Squad+4, Board-3]
- B* Mimosa vai para casa => 100: O grupo foi até a porteira dar tchau. Seu Nonô mandou queijo para a cidade toda. [Squad-2, Crowd+4]
- C Então treino no pasto => 60: O pasto ensina a olhar onde pisa. Nunca trataram a bola com tanto cuidado. [Team+4, FitAll-3] / 40: Perderam a bola no brejo. Depois, uma chuteira. Depois, o Tião, por vinte minutos. [Squad+2, FitAll-5]

### feijao · O feijão da Dona Cida
quando: Any | sujeito: None | peso: 9
CIDA: O nutricionista novo quer trocar meu feijão tropeiro por quinoa. Perguntei quem é essa moça. O almoço é meio-dia. Resolve.
- A* O tropeiro é titular => 100: Aplaudiram de pé. Depois precisaram sentar, e ninguém levantou mais. [Squad+4, FitAll-3]
- B Vamos de quinoa => 100: O elenco está leve. O olhar da Dona Cida, não. [Squad-3, FitAll+5]
- C Tropeiro só na sexta => 50: O nutricionista topou na sexta. No sábado, pediu a receita. [Squad+2, FitAll+2] / 50: Ela diz que no calendário da cozinha quarta também é sexta. [Squad+3, FitAll-2]

### radio · Pergunta no ar
quando: AfterLoss | sujeito: None | peso: 10
KATIA: Estamos ao vivo! O time jogou mal ou jogou muito mal? Fique à vontade: são dois minutos, e eu já usei um.
- A* A culpa é minha => 100: O ônibus ouviu calado e mandou um pão de queijo lá para a frente. Astolfo só anotou. [Squad+4, Board-3]
- B Faltou vontade => 50: O vestiário tem rádio. Tem três. [Squad-5, Crowd+4] / 50: Doeu, mas acordou gente. A torcida ligou até meia-noite para concordar. [Squad+2, Crowd+3]
- C Foi o gramado, Kátia => 100: O gramado pediu direito de resposta. Astolfo gostou: é o único que não recebe salário. [Crowd-4, Squad+2, Board+3]

### joelho-frio · Dor de leve
quando: Any | sujeito: Starter | peso: 10
PACHECO: {p} sentiu a coxa. Exame limpo. Com dois dias parado, zera. Treinando normal, o risco é de 25%. Ele garante que é de 0%.
- A* Dois dias parado => 100: Coxa boa. Voltou perguntando quem sentou no lugar dele no ônibus. [Out:2, Fit+6]
- B Treina normal => 75: Não sentiu nada. Pacheco voltou a respirar e anotou o horário. [Player+3, Team+1] / 25: Sentiu. Pacheco não disse que avisou. Agora é fisioterapia, com calma. [Out:12, Player-5]
- C Só uma corridinha => 100: Deu trinta voltas sozinho e cumprimentou a mesma árvore em todas. [Fit+2, Team-1]

### banco · Conversa com o banco
quando: Any | sujeito: Benched | peso: 12
TIAO: {p} reclamou que o banco de reservas está gasto do lado dele. Acho que não é da madeira que ele está falando.
- A Sua hora vai chegar => 100: Saiu sorrindo e avisou a família. A família está alugando uma van. [Player+12, Next:promessa:12]
- B* Tenha paciência => 60: Balançou a cabeça. Não era bem um sim. [Player-3] / 40: Entendeu e treinou dobrado. Nem passou perto do banco. [Player+4, Fit-3]
- C Joga quem treina mais => 100: O grupo gostou da regra clara. Ele perguntou se dá para treinar o dobro do resto. [Player-8, Squad+2]

### promessa · A promessa
quando: Chain | sujeito: Any | peso: 1
TIAO: {p} veio lembrar daquela conversa. Trouxe a data, a hora e uma van com a família inteira, que está no portão.
- A No próximo ele entra => 100: A van saiu buzinando até a esquina. Quem vai perder a vaga ouviu tudo. [Player+6, Team-3]
- B* Ainda não deu => 100: A van foi embora devagar. O time que já joga junto segue igual. [Player-10, Team+2]

### chuteira · Chuteira da sorte
quando: Any | sujeito: Scorer | peso: 8
ZE: {p} só quer jogar com a chuteira do último gol. Ela não tem mais sola. Conversei com ela, chefe, e ela quer parar.
- A* Remenda mais uma vez => 60: Ficou firme. Zé segurou o cadarço dela até a cola secar. [Player+6] / 40: Abriu no aquecimento. Ela tinha avisado. [Player-5]
- B Par novo e pronto => 100: Sem olhar para o próprio pé, ele descobriu os colegas. O par velho ganhou moldura. [Player-3, Team+3]
- C Enterro com honras => 100: Foi o grupo inteiro. Ele fez o discurso e parou na parte da canela. [Squad+3, Player-3]

### corneta · Corneta às seis da manhã
quando: LossStreak | sujeito: None | peso: 12
JUCA: Aqui é o Juca! Vamos tocar corneta na porta do hotel, às seis, até o time ganhar. É apoio. Apoio bravo.
- A Vou descer aí => 60: Você voltou com um abraço, um café e uma lista de reforços. O Juca está na lista. [Crowd+6, FitAll-2] / 40: Era para ser conversa. Virou assembleia, com ata e direito a réplica. [Crowd+2, FitAll-4]
- B* Muda a gente de hotel => 100: Dormiram bem. A corneta achou o endereço novo, mas só às oito. [FitAll+3, Crowd-4]
- C Venham ver o treino => 100: Vieram duzentos. O time correu o que não corria. O Juca também: uma volta. [Crowd+5, FitAll-5, Squad+2]

### sobrinho · O sobrinho do presidente
quando: Any | sujeito: None | peso: 9
PRESI: Meu sobrinho joga muito. No videogame, mas joga. Queria que ele treinasse um dia com o elenco. Um dia ou um semestre.
- A Um dia só, presidente => 70: Buscou todas as bolas e levou autógrafo. Deixou o dele também, sem ninguém pedir. [Board+4, Team-1] / 30: Quis bater os pênaltis. Todos. Quando errou, procurou o botão de reiniciar. [Board+4, Squad-3]
- B* Não vai dar => 100: Astolfo ficou de pensar. Ele pensa alto e com a porta aberta. [Board-4, Squad+3]
- C Ele analisa os rivais => 50: Achou um furo na defesa do próximo rival. Agora ninguém sabe como falar com ele. [Board+3, Team+3] / 50: Entregou doze páginas. Onze são sobre o lanche. A outra é sobre o elenco, e doeu. [Board+1, Squad-3]

### churrasqueira-nova · Obra no vestiário
quando: Any | sujeito: None | peso: 6
PRESI: Sobrou uma verbinha. Ou conserto o chuveiro quente ou pinto a minha vaga na garagem. São dois sonhos do clube.
- A* O chuveiro, por favor => 100: Banho quente, enfim. Teve gente que entrou de novo só para conferir. [Squad+4, Board-2]
- B Vaga bonita é moral => 100: Ficou dourada, com o nome dele em letra de convite. O chuveiro segue uma surpresa. [Board+4, Squad-4]

### vaga · Tem alguém na minha vaga
quando: Any | sujeito: None | peso: 8
PRESI: Pararam na minha vaga da garagem. É baixo, não tem placa e tem casco. Buzinei quarenta minutos. O Ventania piscou uma vez.
- A Agora a vaga é dele => 100: Pintaram o nome do Ventania no chão. A cidade veio ver. Astolfo estaciona na rua. [Crowd+5, Board-4]
- B* Já tiro ele daí => 100: Você o levou no colo até o jardim. O elenco, que torcia por ele, vaiou. [Board+3, Squad-2]
- C Cabem os dois => 50: Dividiram a vaga. Astolfo foi visto dando alface para ele, e negou. [Board+2, Crowd+3] / 50: Astolfo manobrou com tanto cuidado que subiu no canteiro. Era novo. [Board-3, Squad+2]

### noite · Foto de madrugada
quando: Any | sujeito: Starter | peso: 9
KATIA: Recebi uma foto de {p} num forró às três da manhã. Ele jura que é antiga. Está com o uniforme novo. Quer comentar?
- A Vai ter multa, sim => 100: Pagou em cesta básica e pediu desculpa. O sanfoneiro também pediu. [Player-6, Board+3]
- B* Resolvo com ele aqui => 60: Ele ficou devendo uma, e sabe disso. Agora chega cedo e traz biscoito. [Player+4] / 40: A foto chegou ao Astolfo. Ele reconheceu o próprio cunhado no fundo. [Board-4, Player+2]
- C E o forró, estava bom? => 100: Estava. O grupo inteiro quis o endereço, e o Tião já sabia de cor. [Squad+3, FitAll-3, Board-2]

### capitao · A faixa de capitão
quando: Preseason | sujeito: Veteran | peso: 14
TIAO: {p} acha que a faixa de capitão é dele por tempo de casa. Os mais novos querem votação. Eu só queria almoçar.
- A* A faixa é por história => 100: Ele recebeu a faixa como escritura de sítio. Os mais novos aplaudiram por educação. [Player+8, Squad-2]
- B Então vamos votar => 60: Votaram nele do mesmo jeito. Só que agora existe ata, com firma reconhecida. [Player+5, Squad+3] / 40: Perdeu por um voto. Jura que votou em si mesmo e quer conferir a letra. [Player-7, Squad+3]

### amistoso-vila · Jogo contra a cidade
quando: Preseason | sujeito: None | peso: 14
PREFEITO: A cidade quer um jogo-treino! Temos padeiro, carteiro e um goleiro que nunca levou gol. Nunca jogou também, mas é um dado.
- A* Estamos dentro => 65: Ganhamos por pouco. O carteiro entregou três bolas na área, todas no endereço certo. [Team+4, Crowd+4, FitAll-4] / 35: Empate. O prefeito já inaugurou uma placa com o placar. [Crowd+7, Squad-3, FitAll-4]
- B Só treino fechado => 100: Treino sério, portão fechado e um padeiro magoado. O pão de hoje veio de ontem. [Team+5, Crowd-3]

### pre-temporada · Semana de preparação
quando: Preseason | sujeito: None | peso: 16
PACHECO: Falta pouco para a estreia. Carga forte dá entrosamento e tira 8 pontos de condição. Carga leve descansa e não entrosa ninguém.
- A Pode apertar => 100: Ninguém sobe escada sem reclamar, mas já reclamam todos no mesmo ritmo. [Team+7, FitAll-8]
- B* Vamos no meio-termo => 100: Ninguém reclamou. O Tião desconfiou e contou os jogadores duas vezes. [Team+3, FitAll-3]
- C Leve, que o ano é longo => 100: Time descansado. Dois ainda se apresentam toda manhã, por segurança. [FitAll+5, Squad+2]

### classico · Semana de clássico
quando: DerbyWeek | sujeito: None | peso: 20
JUCA: Semana de {opp}! Não durmo desde que saiu a tabela. Diz uma frase para a faixa, nem que seja bom dia. O pincel está pingando.
- A Pode pintar: vitória => 100: Pintou na hora, no único pano que a torcida tem. A sua assinatura, ele inventou. [Crowd+7, Next:cobranca-classico:7]
- B* Prometo luta => 100: Ele pintou LUTA por cima da faixa antiga. Funciona todo ano. [Crowd+3, Squad+1]
- C O rival é muito bom => 100: Juca fechou a tinta. O grupo, sem peso nenhum, treinou assobiando. [Crowd-5, Squad+5]

### cobranca-classico · A faixa da promessa
quando: Chain | sujeito: None | peso: 1
JUCA: Sobre a faixa da sua promessa, chefe: a torcida só tem um pano. Guardo essa de lembrança ou pinto outra por cima?
- A* Guarda essa, Juca => 100: Guardou. A próxima faixa vai ser numa toalha de mesa, com mancha de molho. [Crowd+2]
- B Põe no vestiário => 50: Está na sala do café. Todo mundo lê antes do treino. O Ventania lê de passagem. [Squad+3] / 50: Ele não largou o pano. Foram três puxando de cada lado. A torcida ganhou. [Crowd-2]

### faixa-torta · Trinta metros de faixa
quando: AfterWin | sujeito: None | peso: 9
JUCA: Pintamos RUMO À GLÓRIA, trinta metros! Faltou pano no fim e ficou RUMO À GLÓ. Estende assim ou você tem ideia melhor?
- A Estende, ficou lindo => 100: O estádio gritou GLÓ. Ninguém sabe o que é, mas assusta. Astolfo marcou reunião sobre GLÓ. [Crowd+6, Board-3]
- B* Arruma mais um pano => 100: O RIA veio numa toalha florida. Agora dá para ler tudo, e o hotel deu falta da toalha. [Crowd+3, Board-1]
- C Deixa o elenco pintar => 60: Cada um pintou uma letra. Ficou RUMO À GALERIA, e estão orgulhosos. [Squad+4, FitAll-2] / 40: Pintaram a faixa, o gramado e o Zé. A faixa foi o que ficou pior. [Squad+3, Crowd-3]

### lideranca · Salto alto
quando: TopFour | sujeito: None | peso: 11
TIAO: Estamos lá em cima e já perguntaram da festa do título. Um mandou fazer terno. Combinei com ele que não vi.
- A Pé no chão, pessoal => 60: O terno voltou para a loja. O treino voltou a ser treino. [Squad-3, Team+6] / 40: O terno era para o casamento da irmã. O seu convite estava no bolso. [Squad-5]
- B* Deixa sonhar => 100: Chegam cantando. Alguns chegam tarde, mas cantando a segunda voz. [Squad+4, Team-3]

### lanterna · Reunião no porão
quando: BottomFour | sujeito: None | peso: 14
TIAO: Os jogadores desceram ao porão para conversar sem a gente. Fui só levar o café e saí na terceira garrafa. Quer descer?
- A* Deixa eles conversarem => 65: Saíram calados e juntos. O Tião gostou mais do calados. [Squad+5, Team+2] / 35: Saíram em dois grupos. Um deles pela janela, por princípio. [Squad-4, Team-3]
- B Vou descer => 50: Você falou pouco e certo. Até a lâmpada parou de piscar. [Squad+6, Team+2] / 50: Ficou todo mundo olhando para o café. O café também não ajudou. [Squad-3]

### benzedeira · Um galho de arruda
quando: LossStreak | sujeito: None | peso: 9
CIDA: Pendurei arruda na porta do vestiário. Não é nada, é planta cheirosa. Mas quem tirar vai almoçar na rua.
- A* Deixa a planta aí => 100: O vestiário nunca cheirou tão bem. Astolfo achou que era obra e quis ver o recibo. [Squad+4, Board-2]
- B Melhor tirar, Cida => 100: Astolfo elogiou a porta limpa. O almoço veio sem sobremesa e sem bom-dia. [Squad-3, Board+4]
- C Rega quem chega cedo => 100: A planta cresceu, e ninguém mais se atrasa. Há briga pelo regador. [Squad+2, Team+2]

### febre · Gripe no vestiário
quando: Any | sujeito: Starter | peso: 8
PACHECO: {p} está com gripe: 38 graus. Isolado, perde 4 dias. Com o grupo, há 30% de chance de espalhar. Já separei 23 lenços.
- A* Para casa, com canja => 100: Ninguém mais pegou. Agora há oito dizendo que sentem falta de uma canja. [Out:4]
- B Fica, mas de longe => 70: Passou em um dia. Sorte não é tratamento, anotou Pacheco, e sublinhou. [Fit-6] / 30: Agora são oito. Pacheco voltou com mais lenços e nenhum comentário. [Fit-10, FitAll-7]

### penalti · Quem bate o pênalti
quando: Any | sujeito: Scorer | peso: 8
LOURDES: Aqui é a Lourdes, da Associação das Mães. Votamos, e quem bate pênalti é {p}. Cada uma votou no seu. A dele votou duas vezes.
- A* As mães decidiram => 100: Ele treinou cinquenta. Acertou nove na trave, de propósito, segundo a mãe. [Player+7, Squad-2]
- B Decide no treino => 60: Virou torneio, com chave, juiz e torcida de mãe. Ficaram até escurecer. [Squad+4, FitAll-2] / 40: Quem ganhou foi o goleiro. As mães pediram recontagem. [Squad+3, Player-5]

### goleiro-musica · A caixa de som
quando: Any | sujeito: Keeper | peso: 7
ZE: {p} manda no som do vestiário e toca a mesma música há três semanas. Os zagueiros já estão marcando ele, chefe.
- A* Cada dia é de um => 100: Terça é do Zé: moda de viola. As chuteiras adoraram. [Squad+3, Player-3]
- B No goleiro não se mexe => 100: Ele agradeceu do jeito dele: tocou a música de novo. [Player+7, Squad-3]
- C Silêncio antes do jogo => 50: Ouviram a própria respiração. Concentrou. [Team+3, Squad-1] / 50: Ouviram a própria respiração. Assustou. O Zé cantou para ajudar, e piorou. [Squad-3]

### jovem-prova · Prova na despensa
quando: Any | sujeito: Youngster | peso: 9
CIDA: {p} tem prova esta semana e está estudando escondido na minha despensa. Já sabe as capitais e a validade do arroz. Deixa ele ir.
- A* Vai fazer a prova => 80: Tirou oito. Dona Cida colou na geladeira, por cima da tabela do campeonato. [Player+8, Out:2] / 20: Tirou quatro. Dona Cida colou na geladeira do mesmo jeito. [Player+3, Out:2]
- B Estuda no ônibus => 100: Aprendeu geografia pela janela. Chegou com sono e sabendo onde estava. [Player+2, Fit-3]
- C Futebol primeiro => 100: Treinou bem e calado. Na despensa, ficou o lápis. [Player-6, Team+3]

### veterano-costas · Gelo nas costas
quando: Any | sujeito: Veteran | peso: 9
PACHECO: {p} acumula carga alta. Três dias de folga devolvem 12 pontos de condição. Ele diz que não precisa. Disse sentado, há uma hora.
- A* Folga, e é ordem => 100: Pescou três dias. Mandou a foto do peixe ao lado de uma moeda. A moeda ganhou. [Out:3, Fit+12, Player-1]
- B Ele se conhece => 70: Conhecia mesmo. Treinou feito menino e cobrou café de quem duvidou. [Player+5] / 30: Travou amarrando a chuteira. Pacheco veio com a maca e sem comentário. [Out:8, Player-3]

### onibus · O ônibus quebrou
quando: Any | sujeito: None | peso: 8
TIAO: O ônibus parou na serra. O motorista falou em cinco minutos. Só que ele já armou a cadeira e está afinando o violão.
- A Todo mundo empurra => 50: Pegou no tranco, e gritaram feito gol. O motorista quase perdeu o ônibus. [Squad+5, Team+3, FitAll-5] / 50: Empurraram dois quilômetros. Era o freio de mão. [FitAll-8, Squad+1]
- B* Toca uma aí, motorista => 100: Três horas de cantoria na serra. Ele só sabia uma música. Agora todos sabem. [Squad+3, FitAll-3]
- C Chama outro ônibus => 100: Chegaram cedo e descansados. A conta chegou antes, na mesa do Astolfo. [Board-4, FitAll+5]

### jabuti · A mascote fugiu
quando: Any | sujeito: None | peso: 7
ZE: O Ventania fugiu de novo, chefe. Saiu faz três dias e já está quase no portão. Não tive coragem de estragar o momento.
- A* Traz ele, com jeito => 70: Voltou no colo, sob aplausos. Já está olhando para o portão de novo. [Squad+3, Crowd+2, FitAll-2] / 30: Reviraram o clube inteiro. Ele estava no mesmo lugar, a dois metros do portão. [FitAll-6, Crowd+2]
- B Deixa ele passear => 100: Foi até a rua, olhou e voltou: seis dias. Astolfo poupou alface e pôs um balde de mascote. [Crowd-3, Board+4]

### ingresso · Ingresso da criançada
quando: LowCrowd | sujeito: None | peso: 13
BIA: Oi, eu sou a Bia e tenho 9 anos. O estádio está vazio e dá eco. Criança pode entrar de graça? A gente ainda não aprendeu a vaiar.
- A* Vou pedir ao Astolfo => 60: Ele liberou, com a condição de discursar. As crianças aplaudiram quando acabou. [Crowd+7, Board-2] / 40: Ele liberou meia. A Bia perguntou qual metade dela pode entrar. [Crowd+3, Board-2]
- B Vem ver o treino, Bia => 100: Vieram cento e doze, e todas quiseram bater falta. O goleiro dormiu de luva. [Crowd+5, FitAll-3]
- C Desta vez não dá => 100: Astolfo guardou os ingressos. Ela respondeu: tudo bem. Com ponto final. [Crowd-3, Board+4]

### carta-bia · Dever de casa
quando: Any | sujeito: None | peso: 8
BIA: Tenho que entrevistar um herói. O bombeiro estava ocupado. Pergunta um: se o gol fica no meio, por que o time chuta do lado?
- A Vem perguntar ao elenco => 100: Ninguém soube responder. Passaram a tarde inteira treinando a resposta. [Team+3, FitAll-3]
- B* Respondo por carta => 100: Você escreveu duas páginas. Ela corrigiu em vermelho e deu sete. [Crowd+3]
- C O atacante explica => 50: Ele chutou uma para mostrar. Foi do lado. A Bia anotou tudo, e a cidade leu. [Crowd+4, Squad-3] / 50: Ele acertou o ângulo. Ganhou uma estrelinha e colou na testa. [Squad+4]

### musica · Virou música
quando: HighCrowd | sujeito: None | peso: 11
JUCA: Fizemos uma música com o seu nome! Não rimava com nada, então entrou uma goiabada. Canta com a gente no portão?
- A Puxa que eu canto => 100: Você desafinou com todo mundo, no mesmo tom. Lindo. Astolfo fechou a janela. [Crowd+5, Board-2]
- B* Eu fico no aceno => 100: Aceno elegante. A música ganhou uma estrofe só sobre a sua mão. [Crowd+1, Squad+1]
- C Canta para o elenco => 100: Entraram os 23 nomes, e saiu a goiabada. A torcida pede a goiabada de volta. [Squad+4, Crowd-4]

### cobranca-presi · Café com a presidência
quando: LowBoard | sujeito: None | peso: 16
PRESI: Passe aqui para um café. Sem açúcar, para combinar com o campeonato. Explique a fase em uma frase. Curta, que o café é pouco.
- A* Eu tenho um plano => 65: Ele gostou do gráfico. Estava de cabeça para baixo, mas assim subia. [Board+5] / 35: Ele pediu o plano B. Você desenhou um B. [Board-3]
- B Preciso de tempo => 100: Ele olhou o relógio. Depois, o calendário. Depois, serviu mais um dedo de café. [Board+2, Squad+1]
- C O elenco está comigo => 100: A secretária contou ao vestiário antes de você descer. Teve abraço na escada. [Board-3, Squad+6]

### goleada · O vídeo da derrota
quando: AfterBigLoss | sujeito: None | peso: 16
TIAO: Gravei a derrota inteira. São noventa minutos e parece novela, só que sem casamento no fim. Passo para o grupo ou queimo a fita?
- A Passa, e sem pausa => 60: Ninguém piscou. Acharam três erros e a tia do Tião na arquibancada. [Team+5, Squad-3] / 40: No segundo gol, pediram para apagar a luz. Já estava apagada. [Squad-5, Team+1]
- B Só os acertos => 100: Durou quarenta segundos, com abertura. Aplaudiram. Astolfo pediu para ver o resto. [Squad+4, Board-3]
- C* Queima a fita, Tião => 100: Queimou colorido. Ninguém aprendeu nada, e todo mundo dormiu. [Squad+3, Team-2]

### sequencia · Ninguém lava nada
quando: WinStreak | sujeito: None | peso: 11
ZE: O elenco proibiu lavar os meiões enquanto o time ganhar. Chefe, eu aguento. O armário é que já pediu para sair.
- A Sorte não se lava => 100: Ninguém chega perto do vestiário. Nem o rival, nem o Astolfo. [Squad+5, Board-2]
- B* Lava tudo, Zé => 70: Ficou cheiroso. A sorte passou para o sabão, e Astolfo voltou a visitar. [Squad+1, FitAll+1, Board+2] / 30: Os meiões encolheram. Servem no Ventania, e a culpa é do Zé. [Squad-3, Board+2]

### aniversario · Aniversário esquecido
quando: Any | sujeito: LowMorale | peso: 12
CIDA: Ontem foi aniversário de {p} e ninguém lembrou. Nem o grupo, nem você. Ele trouxe brigadeiro e levou de volta. Tem bolo no forno.
- A* Festa surpresa, já => 100: Ele fingiu surpresa. Depois não precisou fingir. Do bolo, sobrou o prato. [Player+12, FitAll-4]
- B Eu ligo para ele => 100: A ligação durou um minuto. Ele agradeceu três vezes. O bolo ficou com o grupo. [Player+4, Squad+2]
- C Vai ficar com a família => 100: Voltou outro, dois dias depois. E trouxe o brigadeiro de novo. [Player+9, Out:2]

### pendurado · Dois amarelos
quando: Any | sujeito: Booked | peso: 10
TIAO: {p} está com dois amarelos. Mais um e fica fora. Ele prometeu entrar manso. Já ouvi isso dele, e de um touro.
- A Vou falar sério => 60: Agora pensa antes do carrinho. Às vezes pensa tanto que a bola já saiu. [Player-2, Team+4] / 40: Ficou com medo de falta. Hoje pediu desculpa a um cone. [Player-7, Team+1]
- B* Joga do seu jeito => 100: Ele adorou a confiança. A zaga ficou de sobreaviso, e a canela do rival também. [Player+5, Team-2]

### volta-antes · Querendo voltar antes
quando: Any | sujeito: Injured | peso: 12
PACHECO: {p} quer pular etapas da recuperação. Não recomendo. Ele precisa de 2 coisas: tempo e companhia. Eu só receito a primeira.
- A* Segue o tratamento => 100: Ele bufou e fez os exercícios. Todos. A diretoria elogiou o juízo de vocês. [Player-3, Board+2]
- B O elenco vai visitar => 100: Levaram violão, bolo e o Ventania. A visita foi até tarde, e ele riu até o fim. [Player+9, FitAll-4]

### sono · Concentração no hotel
quando: Any | sujeito: Tired | peso: 11
PACHECO: {p} está com condição abaixo de 75. Hotel para o grupo rende sono. Cama de casa rende humor. Só o sono cabe na minha planilha.
- A Hotel para todo mundo => 100: Luz apagada às dez. Jogaram truco no escuro. Alguém gritou seis dormindo. [FitAll+5, Squad-4]
- B* Só ele descansa => 100: Dormiu doze horas e acordou perguntando quanto foi o jogo. Ainda não foi. [Fit+9, Team-1]
- C Cada um na sua cama => 100: O grupo agradeceu. As olheiras chegaram ao treino primeiro. [Squad+3]

### busto · Busto em praça pública
quando: TopFour | sujeito: None | peso: 9
PREFEITO: Mandei fazer um busto seu, em bronze! Saiu com a cara do meu dentista, que também é muito querido. Inauguramos assim mesmo?
- A Corta essa fita => 100: A praça lotou, e o treino ficou vazio. O dentista chorou no discurso dele. [Crowd+5, Team-2]
- B* Só se tiver taça => 100: O busto espera num depósito, de frente para a parede. O grupo voltou ao treino. [Crowd-2, Team+3]
- C Faz um do elenco => 50: Saiu uma estátua com 23 cabeças e duas pernas. Astolfo dividiu a conta, sem querer. [Squad+5, Board-3] / 50: O bronze só deu para os pés. Cada um jura que reconhece o seu. [Squad+3, Crowd-2]

### casaquinho · Frente fria
quando: Any | sujeito: None | peso: 8
LOURDES: Vai esfriar, e as mães tricotaram um suéter para cada jogador. É para treinar com ele. A gente passa aí para conferir.
- A Todo mundo de suéter => 100: Suaram feito chaleira, e ninguém tirou. Havia uma mãe no portão, anotando. [Squad+4, FitAll-4]
- B* Só no banco, pode ser? => 100: As mães toparam. Agora tem titular pedindo para ficar no banco. [Crowd+3, Team-2]
- C Veste no Ventania => 100: Serviu, com folga. Ele saiu no jornal. As mães pararam de ligar, até para casa. [Crowd+5, Squad-3]

### escalacao · Só entre nós
quando: Any | sujeito: None | peso: 8
KATIA: Me adianta a escalação? Fica só entre nós e quarenta mil ouvintes. Se não disser, eu chuto. E eu chuto mal.
- A Anota aí, Kátia => 100: Ela leu nome por nome, com vinheta. O rival também tem rádio. [Crowd+5, Team-3]
- B* Só na hora do jogo => 100: Ela chutou. Pôs o Zé no meio e o motorista na ponta. O Zé já está aquecendo. [Crowd-2, Team+2]
- C Vão jogar onze => 50: Virou bordão. Até o padeiro responde assim quando perguntam do pão. [Crowd+3, Squad+1] / 50: Ela repetiu a frase a tarde toda, com música de suspense. O povo não riu. [Crowd-3, Squad+2]

### espiao · Um moço no pé de manga
quando: DerbyWeek | sujeito: None | peso: 11
ZE: Tem um moço no pé de manga com um binóculo, chefe. É olheiro do {opp}. Está lá desde cedo, e a Dona Cida já mandou café.
- A Treino falso para ele => 60: Treinaram com dez atacantes e sem goleiro. Ele desceu pálido e agradeceu o café. [Squad+4, Team-1] / 40: O grupo gostou tanto da tática falsa que agora quer usar. [Squad+3, Team-3]
- B* Vamos para o ginásio => 100: Ele não viu nada. No ginásio, abafado, também ninguém viu muito. [Team+3, FitAll-3]
- C Desce e vem almoçar => 100: Repetiu o tropeiro e contou tudo do time dele. O Juca viu e não perdoou. [Team+4, Crowd-4]

### nome-camisa · Não cabe na camisa
quando: Any | sujeito: Youngster | peso: 8
ZE: {p} quer o apelido de casa na camisa: Pituquinho do Vô Arlindo. São 21 letras, chefe. Eu só tenho costas para onze.
- A Borda até a manga => 100: Começa nas costas e acaba no calção. Ele treina girando, para o povo ler tudo. [Player+9, Board-3]
- B* Põe só Pituquinho => 100: Coube. O Vô Arlindo ligou perguntando onde foi que ele saiu. [Player+3]
- C Nome de registro => 100: Camisa séria. O grupo só chama de Pituquinho, e ele finge que não gosta. [Player-4, Squad+3]

### chuva · O campo virou lagoa
quando: Any | sujeito: None | peso: 8
TIAO: Choveu a noite toda. O campo virou lagoa, e um sapo assumiu a grande área. Já pedi licença. Ele pediu reforço.
- A Treina na água mesmo => 60: Ninguém achava a bola, então começaram a se falar. O sapo organizou a zaga. [Team+5, FitAll-5] / 40: Barro até a orelha. O Zé viu os uniformes e precisou sentar. [Squad+3, FitAll-6]
- B* Hoje é academia => 100: Treino seco e sem graça. O sapo ganhou por abandono. [FitAll+2, Squad-1]
- C Concurso de peixinho => 100: Deram nota para cada mergulho. Astolfo também mandou uma nota: a do gramado. [Squad+5, Board-4]

### bebe · Chegou gente nova
quando: Any | sujeito: Starter | peso: 7
CIDA: Nasceu a filha de {p}! Ele veio treinar mesmo assim. Já mostrou a foto para todo mundo, e o Ventania viu duas vezes.
- A Vai para casa, pai => 100: Voltou em três dias, sem dormir e sorrindo. Veio treinar com o babador no ombro. [Player+12, Out:3, Fit-5]
- B* Treina e sai mais cedo => 100: Quando o apito tocou, ele já estava no portão. Foi o melhor pique do ano. [Player+5, Fit-2]
- C Traz a menina aqui => 100: O elenco falou baixo a tarde inteira. O goleiro segurou e não soltou. Treino, não teve. [Player+7, Squad+3, Team-3]

### ze-anos · Sem fazer alarde
quando: Any | sujeito: None | peso: 7
ZE: Hoje faço mais um ano de clube, chefe. Não precisa fazer nada, só estou avisando. Ontem também avisei. E na segunda.
- A Volta olímpica, Zé! => 100: Ele deu a volta com a chuteira preferida no colo. Aplaudiram até ele chegar: meia hora. [Squad+5, FitAll-4]
- B* Um abraço e um café => 100: Ele disse que entrou um cisco no olho. Nos dois olhos. E no café. [Squad+3]
- C Hoje a preleção é sua => 60: Falou meia hora sobre dobrar meião. Ninguém nunca ouviu o vestiário tão quieto. [Squad+2, Team+3] / 40: Ele escalou pelas chuteiras mais bem cuidadas. Ficamos sem lateral. [Squad+3, Team-3]

## Avisos
Sem opção, só para ler. Vão para a caixa de entrada e não contam nas 2 ou 3 decisões.

| id | Quando | Quem | Texto |
|---|---|---|---|
| bem-vindo | Ao assumir | TIAO | Sou o Tião, auxiliar. A meta da diretoria é {goal}. O jabuti no corredor é o Ventania, nossa mascote. Se ele passar correndo, me chama. |
| lesao | Lesão de 3 dias ou mais | PACHECO | {p} se machucou. Previsão: {days} dias fora. Está bem cuidado e já pediu para voltar. |
| volta | Recuperado | PACHECO | {p} está liberado. Condição: 80. Assinei a alta, e ele já tinha saído correndo. |
| suspenso | Suspensão | TIAO | {p} não joga a próxima. Falou que foi na bola. A bola discorda. |
| alerta | Diretoria abaixo de 40 | PRESI | Estou preocupado. Não com você. Com a tabela. Mas você mora nela. |
| ultimato | Ultimato | PRESI | Quatro pontos nos próximos três jogos. Se não vierem, a gente se despede com educação. Já comprei o cartão. |
| ultimato-ok | Cumpriu | PRESI | Eu sempre acreditei. Apague a outra mensagem. O cartão eu guardo, que foi caro. |
| demissao | Demissão | PRESI | Agradeço o trabalho, de coração. A cidade vai sentir falta. A minha vaga na garagem, aliás, nunca foi sua. |
| protesto | Torcida abaixo de 30 no domingo | JUCA | Viramos a faixa de cabeça para baixo. É amor contrariado. Só não fizemos outra porque o pano é um só. |
| prazo | Decisão vencida | TIAO | Ninguém respondeu, então falei em seu nome: "{option}". Fiz até a sua voz. |
| emergencia | Menos de 14 disponíveis | PACHECO | Liberei {p} antes da hora por falta de gente. Condição: 60. Fica registrado que avisei. |
| proposta-venceu | Proposta sem resposta | TIAO | A proposta por {p} venceu sem resposta. Quem cala, recusa: foi o que eles entenderam, chefe. |
| caixa-aperto | Três rodadas no vermelho | PRESI | O caixa está no vermelho há três rodadas. Bati em umas portas e trouxe proposta. Escolha uma. Recusar todas me magoa. |
