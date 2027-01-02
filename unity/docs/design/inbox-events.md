# Acontecimentos da caixa de entrada

summary: 36 decisões da temporada com textos em português, gatilhos, opções, chances e efeitos, mais os avisos; fonte de Resources/Data/events.json

Textos propostos em 01/01/2027 **(sugestão)**, ainda sem a leitura da `game-story-editor`. Regras de frequência e prazo: `season.md`, "Semana". Este arquivo é a fonte; `events.json` copia os textos sem mudar.

## Quem escreve
| Código | Quem | Voz |
|---|---|---|
| TIAO | Tião, auxiliar, mineiro | Come quieto. Diminui problema grande e aumenta problema pequeno. "Trem" e "uai" com parcimônia: no máximo um por recado |
| CIDA | Dona Cida, da cozinha | Manda em todo mundo com carinho. Frase curta, ordem no fim |
| PACHECO | Pacheco, do departamento médico | Exato, seco, sempre com um número |
| PRESI | Astolfo, da presidência | Importante e avarento. Fala de si |
| JUCA | Juca da Corneta, da torcida | Exagera, ama o time, cobra |
| KATIA | Kátia Prado, do rádio | Pergunta com a resposta dentro |
| ZE | Zé, do roupeiro | Fala de chuteira como se fosse gente |

**Respeito:** a graça está na situação e nunca em corpo, origem, fé, gênero, sexualidade, doença ou pobreza de alguém. Ninguém é burro por falar com sotaque, e o sotaque não é escrito letra por letra. Lesão não é piada: Pacheco é sério.

## Como ler
`{p}` é o jogador, `{club}` o clube, `{opp}` o próximo adversário. O texto trata quem joga por "chefe", sem gênero. A opção com `*` é a padrão quando o prazo vence. Cada opção tem um ou mais resultados, com a chance em por cento, a resposta e os efeitos.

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

Sem ninguém que caiba no sujeito, o acontecimento não entra no sorteio. Limites: título 34 letras, texto 170, opção 24, resposta 120.

## Acontecimentos

### churrasco · Churrasco de sábado
quando: AfterWin | sujeito: None | peso: 10
TIAO: O pessoal quer fazer um churrasquinho para comemorar. Falaram que é coisa pouca. Já encomendaram quarenta quilos.
- A Liberar geral => 70: Teve viola até tarde. O grupo está mais unido e mais pesado. [Squad+5, FitAll-6] / 30: Sobrou até pão de alho. Ninguém passou do ponto. [Squad+5]
- B* Só até as nove => 100: Às nove em ponto apagaram a brasa. Às nove e dez, acenderam de novo. [Squad+2, FitAll-2]
- C Nada de churrasco => 100: Comeram salada olhando para a churrasqueira. Silêncio pesado. [Squad-4, Board+2]

### vaca · Tem uma vaca no campo
quando: Any | sujeito: None | peso: 8
TIAO: Chefe, entrou uma vaca no campo de treino. Ela está na lateral esquerda e, sendo justo, está marcando bem.
- A Treinar com ela ali => 60: A vaca não deixou passar ninguém. O treino mais alegre do ano. [Squad+4] / 40: Ela não gostou do apito. Todo mundo correu mais do que devia. [Squad+2, FitAll-4]
- B* Trocar de campo => 100: Treino no campo de cima, com subida. A vaca ficou com a vaga. [FitAll-2, Team+1]
- C Dar folga => 100: Folga por motivo de vaca. O Astolfo pediu isso por escrito. [FitAll+5, Board-3]

### feijao · O feijão da Dona Cida
quando: Any | sujeito: None | peso: 9
CIDA: O nutricionista novo quer tirar meu feijão tropeiro do cardápio. Ou ele ou o tropeiro. Almoço é meio-dia.
- A* Fica o tropeiro => 100: O elenco aplaudiu de pé. Depois precisou sentar. [Squad+4, FitAll-3]
- B Seguir a nutrição => 100: Frango grelhado e um olhar da Dona Cida que não se esquece. [Squad-3, FitAll+5]
- C Tropeiro só na sexta => 50: Acordo histórico. Os dois lados dizem que ganharam. [Squad+2, FitAll+2] / 50: Ela fez escondido na quinta. E na quarta. [Squad+3, FitAll-2]

### radio · Pergunta no ar
quando: AfterLoss | sujeito: None | peso: 10
KATIA: Estamos ao vivo! O time jogou mal ou jogou muito mal? Pode escolher, a gente tem dois minutos.
- A* A culpa é minha => 100: O grupo ouviu no ônibus e agradeceu. Astolfo anotou. [Squad+4, Board-3]
- B Faltou vontade => 50: O vestiário ouviu. Alguns concordaram, e bem quietos. [Squad-5, Crowd+4] / 50: Doeu, mas acordou gente. [Squad+2, Crowd+3]
- C Foi o gramado => 100: O gramado não quis comentar. A torcida quis. [Crowd-4, Squad+2]

### joelho-frio · Dor de leve
quando: Any | sujeito: Starter | peso: 10
PACHECO: {p} sentiu a coxa. Exame limpo. Se treinar, a chance de piorar é de 25%. Se descansar, perde ritmo com o grupo.
- A* Dois dias de descanso => 100: Coxa boa. Voltou perguntando se perdeu a vaga. [Out:2, Fit+6]
- B Treinar normal => 75: Não sentiu nada. Pacheco respirou. [Player+3, Team+1] / 25: Sentiu. Agora é fisioterapia. [Out:12, Player-5]
- C Treino leve à parte => 100: Correu em volta do campo e cumprimentou a mesma árvore trinta vezes. [Fit+2, Team-1]

### banco · Conversa com o banco
quando: Any | sujeito: Benched | peso: 12
TIAO: {p} veio reclamar que o banco está gasto do lado dele. Acho que não é do banco que ele está falando.
- A Prometer uma chance => 100: Saiu sorrindo e já avisou a família inteira. [Player+12, Next:promessa:12]
- B* Pedir paciência => 60: Balançou a cabeça. Não era bem um sim. [Player-3] / 40: Entendeu e treinou dobrado. [Player+4, Fit-3]
- C Falar que é por mérito => 100: O resto do grupo gostou da regra clara. Ele, menos. [Player-8, Squad+2]

### promessa · A promessa
quando: Chain | sujeito: Any | peso: 1
TIAO: {p} veio lembrar daquela conversa. Trouxe a data anotada, a hora e o que você estava vestindo.
- A Ele entra no próximo => 100: Agora é com a sua escalação. Ele vai conferir. [Player+6]
- B* Ainda não deu => 100: A notícia correu. Promessa aqui vale até o café esfriar. [Player-10, Squad-3]

### chuteira · Chuteira da sorte
quando: Any | sujeito: Scorer | peso: 8
ZE: {p} só quer jogar com a chuteira do último gol. Ela não tem mais sola, chefe. Estou falando com ela, mas ela não reage.
- A* Remendar mais uma vez => 60: Ficou firme. Zé chorou um pouco. [Player+6] / 40: Abriu no aquecimento. Ele entendeu como sinal. [Player-5]
- B Par novo, e pronto => 100: O par novo fez bolha. A velha foi para uma moldura. [Player-3, Fit-3]
- C Enterrar com honras => 100: Teve minuto de silêncio. O grupo inteiro foi. [Squad+2]

### corneta · Corneta às seis da manhã
quando: LossStreak | sujeito: None | peso: 12
JUCA: Chefe, é o Juca. Vamos tocar corneta na porta do hotel até o time ganhar. É apoio. Apoio bravo.
- A Descer e conversar => 60: Saiu de lá com um abraço e uma lista de reforços. [Crowd+6, FitAll-2] / 40: Era para ser conversa. Virou plenária. [Crowd+2, FitAll-4]
- B* Trocar de hotel => 100: Dormiram bem. A corneta também achou o novo endereço, mas tarde. [FitAll+3, Crowd-4]
- C Chamar para o treino => 100: Duzentas pessoas no treino. O time correu o que não corria. [Crowd+5, FitAll-5, Squad+2]

### sobrinho · O sobrinho do presidente
quando: Any | sujeito: None | peso: 9
PRESI: Meu sobrinho joga muito. No videogame, mas joga. Queria que ele treinasse um dia com o elenco. Um dia ou um mês.
- A Um dia só => 70: Ele buscou as bolas e levou autógrafo. Todo mundo feliz. [Board+4, Team-1] / 30: Ele quis bater os pênaltis. Todos. [Board+4, Squad-3]
- B* Dizer que não dá => 100: Astolfo ficou de pensar. Ele pensa alto. [Board-4, Squad+3]
- C Analista de videogame => 50: O moço achou um furo na defesa do próximo rival. Quem diria. [Board+3, Team+3] / 50: Ele fez um relatório de doze páginas sobre o lanche. [Board+3]

### churrasqueira-nova · Obra no vestiário
quando: Any | sujeito: None | peso: 6
PRESI: Sobrou uma verbinha. Posso consertar o chuveiro quente ou pintar minha vaga na garagem. Pesei e estou em dúvida.
- A* O chuveiro, por favor => 100: Banho quente pela primeira vez desde a inauguração. [Squad+4, Board-2]
- B A vaga ficou bonita => 100: Azul-royal, com o nome dele. O chuveiro segue de surpresa. [Board+4, Squad-4]

### noite · Foto de madrugada
quando: Any | sujeito: Starter | peso: 9
TIAO: Saiu uma foto de {p} num forró às três da manhã. Ele diz que é antiga. Está com o uniforme novo.
- A Multa e conversa => 100: Pagou em cesta básica e pediu desculpa. [Player-6, Board+3]
- B* Resolver entre nós => 60: Ele ficou devendo uma, e sabe disso. [Player+4] / 40: A foto chegou ao Astolfo. Com legenda. [Board-4, Player+2]
- C Perguntar se foi bom => 100: Foi. O grupo agora quer o endereço. [Squad+3, FitAll-3, Board-2]

### capitao · A faixa de capitão
quando: Preseason | sujeito: Veteran | peso: 14
TIAO: {p} acha que a faixa é dele por tempo de casa. Os mais novos querem votar. Eu quero almoçar.
- A* Faixa pela experiência => 100: Ele recebeu a faixa como quem recebe uma escritura. [Player+8, Squad+1]
- B Deixar votarem => 60: Votaram nele do mesmo jeito. Só que agora com ata. [Player+5, Squad+3] / 40: Ganhou outro, por um voto. A recontagem durou a tarde. [Player-7, Squad+3]

### amistoso-vila · Jogo contra a cidade
quando: Preseason | sujeito: None | peso: 14
JUCA: O povo quer um jogo-treino contra o time da rua. Tem padeiro, tem carteiro e um goleiro de bigode que nunca levou gol.
- A* Aceitar o convite => 65: Ganhamos por pouco. O bigode pegou dois. [Team+4, Crowd+4, FitAll-4] / 35: Empate. A cidade vai falar disso por vinte anos. [Crowd+7, Squad-3, FitAll-4]
- B Só treino fechado => 100: Treino sério, portão fechado e um padeiro magoado. [Team+5, Crowd-3]

### pre-temporada · Semana de preparação
quando: Preseason | sujeito: None | peso: 16
PACHECO: Há uma semana até a estreia. Carga forte rende entrosamento e tira 8 pontos de condição. Carga leve, o contrário.
- A Carga forte => 100: Ninguém sobe escada sem reclamar. Mas já se acham de olho fechado. [Team+7, FitAll-8]
- B* Meio-termo => 100: Ninguém reclamou, o que preocupou o Tião. [Team+3, FitAll-3]
- C Carga leve => 100: Time descansado e ainda se apresentando. [FitAll+5, Squad+2]

### classico · Semana de clássico
quando: DerbyWeek | sujeito: None | peso: 20
JUCA: Domingo é contra o {opp}. Não durmo desde terça. Diga alguma coisa para a torcida, nem que seja bom dia.
- A Prometer a vitória => 100: A faixa já foi pintada, com a sua assinatura. [Crowd+7, Next:cobranca-classico:7]
- B* Prometer luta => 100: Frase de sempre. Funciona sempre. [Crowd+3, Squad+1]
- C Elogiar o rival => 100: Educação não enche arquibancada, mas acalmou o grupo. [Crowd-5, Squad+3]

### cobranca-classico · A faixa da promessa
quando: Chain | sujeito: None | peso: 1
JUCA: Guardamos a faixa com a sua promessa. Dependendo do resultado, ela serve para o bar ou para o portão.
- A* Agradecer o apoio => 100: Juca dobrou a faixa com cuidado de bandeira. [Crowd+2]
- B Pedir a faixa => 50: Está na sala do café. Todo mundo lê antes do treino. [Squad+3] / 50: Ele quer ficar com ela. É a letra dele. [Crowd-2]

### lideranca · Salto alto
quando: TopFour | sujeito: None | peso: 11
TIAO: O time está lá em cima e já tem gente perguntando da festa. Um mandou fazer terno. Combinei que não ouvi.
- A Bronca geral => 60: O terno voltou para a loja. Treino sério de novo. [Squad-3, Team+4] / 40: Acharam exagero. O terno era de um casamento. [Squad-5]
- B* Deixar sonhar => 100: Chegam cantando. Alguns chegam tarde, mas cantando. [Squad+4, Team-3]

### lanterna · Reunião no porão
quando: BottomFour | sujeito: None | peso: 14
TIAO: Os jogadores pediram uma reunião sem comissão técnica. Fizeram no porão. Eu fui levar o café e demorei bastante.
- A* Deixar conversarem => 65: Saíram calados e juntos. Gostei do calados. [Squad+5, Team+2] / 35: Saíram em dois grupos. Um pela janela. [Squad-4, Team-3]
- B Entrar e falar => 50: Você falou pouco e certo. Até o porão ficou maior. [Squad+6] / 50: Ficou todo mundo olhando para o café. [Squad-3]

### benzedeira · Um galho de arruda
quando: LossStreak | sujeito: None | peso: 9
CIDA: Pendurei arruda na porta do vestiário. Não é nada, é só planta cheirosa. Mas ninguém tira.
- A* Deixar a planta => 100: Cada um acredita no que quer, e o vestiário cheira bem. [Squad+4]
- B Pedir para tirar => 100: Ela tirou. O almoço veio sem sobremesa. [Squad-3, Board+1]
- C Regar todo dia => 100: A planta pegou. Quem rega chega mais cedo. [Squad+2, Team+2]

### febre · Meia delegação espirrando
quando: Any | sujeito: Starter | peso: 8
PACHECO: {p} está gripado: 38 graus. Isolado, perde 4 dias. Com o grupo, há 30% de chance de espalhar.
- A* Isolar => 100: Dormiu dois dias e pediu canja. Ninguém mais pegou. [Out:4]
- B Deixar com o grupo => 70: Passou em um dia. Sorte não é tratamento, disse Pacheco. [Fit-6] / 30: Agora são oito espirrando em ritmo. [Fit-10, FitAll-7]

### penalti · Quem bate o pênalti
quando: Any | sujeito: Scorer | peso: 8
TIAO: {p} quer bater todos os pênaltis. Os outros três também. Resolveram no par ou ímpar e deu confusão no par.
- A* Ele bate => 100: Treinou cinquenta. Acertou a trave em nove, de propósito, segundo ele. [Player+7, Squad-1]
- B Disputa no treino => 60: Virou torneio, com chave e juiz. Todo mundo ficou depois do horário. [Squad+4, FitAll-2] / 40: O goleiro ganhou a disputa. Ninguém sabe o que fazer com isso. [Squad+3, Player-5]

### goleiro-musica · A caixa de som
quando: Any | sujeito: Keeper | peso: 7
TIAO: {p} manda no som do vestiário e só toca a mesma música. Faz três semanas. Os zagueiros já estão marcando ele.
- A* Rodízio de quem toca => 100: Cada dia um. Terça é do Zé: moda de viola. [Squad+3, Player-3]
- B Goleiro é intocável => 100: Ele agradeceu com a mesma música. [Player+7, Squad-3]
- C Silêncio antes do jogo => 50: Ouviram a própria respiração. Concentrou. [Team+3, Squad-1] / 50: Ouviram a própria respiração. Assustou. [Squad-3]

### jovem-prova · Prova na segunda
quando: Any | sujeito: Youngster | peso: 9
CIDA: {p} tem prova na escola e está escondido estudando na minha despensa. Deixa o menino, chefe.
- A* Liberar para a prova => 80: Tirou oito. Dona Cida colou na geladeira. [Player+8, Out:2] / 20: Tirou quatro, mas caprichou no cabeçalho. [Player+3, Out:2]
- B Estudar no ônibus => 100: Aprendeu geografia pela janela. [Player+2, Fit-3]
- C Futebol primeiro => 100: Ele treinou. A despensa ficou triste. [Player-6, Team+1]

### veterano-costas · Gelo nas costas
quando: Any | sujeito: Veteran | peso: 9
PACHECO: {p} acumula carga alta. Com 3 dias de folga, recupera 12 pontos de condição. Ele diz que não precisa.
- A* Folga, sem discussão => 100: Pescou três dias. Mandou foto do peixe, que era pequeno. [Out:3, Fit+12, Player-1]
- B Ele se conhece => 70: Conhecia mesmo. Treinou feito menino. [Player+5] / 30: Travou amarrando a chuteira. [Out:8, Player-3]

### onibus · O ônibus quebrou
quando: Any | sujeito: None | peso: 8
TIAO: O ônibus parou na serra. O motorista falou que é coisa de cinco minutos. Ele já tirou a cadeira e o violão.
- A Empurrar o ônibus => 50: Pegou no tranco. Melhor treino de força do mês. [Squad+5, FitAll-5] / 50: Empurraram dois quilômetros. Era o freio de mão. [FitAll-8, Squad+1]
- B* Esperar com violão => 100: Três horas de serra e cantoria. Chegaram de noite e amigos. [Squad+3, FitAll-3]
- C Pagar outro ônibus => 100: Chegaram no horário. A nota chegou antes, na mesa do Astolfo. [Board-4, FitAll+1]

### galinha · A mascote fugiu
quando: Any | sujeito: None | peso: 7
ZE: A galinha mascote fugiu de novo, chefe. Está no alambrado olhando para a rua. Acho que recebeu proposta.
- A* Todo mundo procura => 70: Achamos no gol. Ela escolheu ficar. [Squad+3, Crowd+2, FitAll-2] / 30: Voltou sozinha enquanto a gente procurava. [FitAll-4, Crowd+2]
- B Contratar outra mascote => 100: A torcida não reconheceu a nova. Ela sentiu. [Crowd-4, Board+1]

### ingresso · Ingresso da criançada
quando: LowCrowd | sujeito: None | peso: 13
JUCA: O estádio está vazio e triste. Libera a criançada de graça? Elas ainda não aprenderam a vaiar.
- A* Pedir ao Astolfo => 60: Ele liberou, com a condição de discursar. [Crowd+7, Board-2] / 40: Ele liberou meia. Para meia criançada. [Crowd+3, Board-2]
- B Treino aberto no lugar => 100: Veio todo mundo, e todo mundo quis bater falta. [Crowd+5, FitAll-3]
- C Deixar como está => 100: Dava para ouvir a corneta do Juca. Só ela. [Crowd-3, Board+2]

### musica · Virou música
quando: HighCrowd | sujeito: None | peso: 11
JUCA: Fizemos uma música com o seu nome. Não rima muito, mas é de coração. Canta com a gente no portão?
- A Cantar junto => 100: Desafinou com todo mundo no mesmo tom. Lindo. [Crowd+5, Board-2]
- B* Acenar de longe => 100: Aceno elegante. A música ganhou uma estrofe. [Crowd+1, Squad+1]
- C Música é dos jogadores => 100: Trocaram a letra e puseram o elenco inteiro. Ficou com nove minutos. [Squad+4, Crowd-1]

### cobranca-presi · Café com a presidência
quando: LowBoard | sujeito: None | peso: 16
PRESI: Passe aqui para um café. Sem açúcar, para combinar com o campeonato. Me explique a fase em uma frase.
- A* Mostrar um plano => 65: Ele gostou do gráfico. Estava de cabeça para baixo, mas subia. [Board+5] / 35: Ele pediu o plano B. Não havia plano B. [Board-3]
- B Pedir mais tempo => 100: Ele olhou o relógio. Depois o calendário. [Board+2, Squad+1]
- C Defender os jogadores => 100: A secretária contou para o vestiário antes de você descer. [Board-3, Squad+6]

### goleada · O vídeo da derrota
quando: AfterBigLoss | sujeito: None | peso: 16
TIAO: Gravei o jogo inteiro. Dura noventa minutos e parece uma novela. Passo para o grupo ou queimo a fita?
- A Passar inteiro => 60: Ninguém piscou. Três erros anotados por todos. [Team+5, Squad-3] / 40: No quarto gol pediram para abrir a janela. [Squad-5, Team+1]
- B Só os acertos => 100: O vídeo ficou com quarenta segundos. Aplaudiram. [Squad+4]
- C* Queimar a fita => 100: A fita queimou colorido. Dona Cida assou batata. [Squad+3, Team-2]

### sequencia · A cueca da sorte
quando: WinStreak | sujeito: None | peso: 11
ZE: O time não quer que eu lave nada até perder. Chefe, são três vitórias. Eu aguento, mas o armário não.
- A Respeitar a sorte => 100: Ninguém chega perto do vestiário. Nem o adversário. [Squad+5, Board-2]
- B* Lavar tudo => 70: Limpinho. A superstição mudou para o sabão. [Squad+1, FitAll+1] / 30: Encolheu duas camisas. Agora a culpa é do Zé. [Squad-3]

### aniversario · Aniversário esquecido
quando: Any | sujeito: LowMorale | peso: 12
CIDA: Ontem foi aniversário de {p} e ninguém lembrou. Nem o grupo, nem você. Tem bolo no forno. Resolve.
- A* Festa surpresa => 100: Ele fingiu surpresa. Depois não fingiu mais nada. [Player+12, FitAll-1]
- B Parabéns por mensagem => 100: Visualizou. [Player+3]
- C Dia de folga para ele => 100: Passou com a família e voltou outro. [Player+9, Out:1]

### pendurado · Dois amarelos
quando: Any | sujeito: Booked | peso: 10
TIAO: {p} está com dois amarelos. Mais um e fica fora. Ele prometeu entrar manso. Já ouvi isso dele, e de um touro.
- A Falar sério com ele => 60: Ouviu tudo e agradeceu. Está pensando antes do carrinho. [Player-2, Team+2] / 40: Ficou com medo da própria sombra. [Player-7]
- B* Jogar do jeito dele => 100: Ele gostou da confiança. O meião do rival, nem tanto. [Player+5]

### volta-antes · Querendo voltar antes
quando: Any | sujeito: Injured | peso: 12
PACHECO: {p} quer pular etapas da recuperação. Não recomendo. O corpo dele não recebeu essa pressa.
- A* Seguir o tratamento => 100: Ele bufou e fez os exercícios. Todos. [Player-3]
- B Visita do elenco => 100: Levaram violão e um bolo. Saiu rindo da maca. [Player+9, FitAll-1]

### sono · Concentração no hotel
quando: Any | sujeito: Tired | peso: 11
PACHECO: {p} está com condição abaixo de 75. Concentrar o grupo rende sono. Dormir em casa rende humor.
- A Concentrar todo mundo => 100: Luz apagada às dez. Jogaram truco no escuro. [FitAll+5, Squad-4]
- B* Só ele descansa => 100: Dormiu dez horas e acordou sem saber o ano. [Fit+9, Team-1]
- C Cada um em casa => 100: O grupo agradeceu. As olheiras continuam. [Squad+3]

## Avisos
Sem opção, só para ler. Vão para a caixa de entrada e não contam nas 2 ou 3 decisões.

| id | Quando | Quem | Texto |
|---|---|---|---|
| bem-vindo | Ao assumir | TIAO | Sou o Tião, auxiliar. O time é bom de grupo e o café é fraco. A meta da diretoria é {goal}. O resto a gente ajeita. |
| lesao | Lesão de 3 dias ou mais | PACHECO | {p} se machucou. Previsão: {days} dias fora. |
| volta | Recuperado | PACHECO | {p} está liberado. Condição: 80. |
| suspenso | Suspensão | TIAO | {p} não joga a próxima. Falou que foi na bola. A bola discorda. |
| alerta | Diretoria abaixo de 40 | PRESI | Estou preocupado. Não com você. Com a tabela. Mas você mora nela. |
| ultimato | Ultimato | PRESI | Quatro pontos nos próximos três jogos. Se não vierem, a gente se despede com educação. |
| ultimato-ok | Cumpriu | PRESI | Eu sempre acreditei. Apague a outra mensagem. |
| demissao | Demissão | PRESI | Agradeço o trabalho. A vaga da garagem precisa ficar livre até as seis. |
| protesto | Torcida abaixo de 30 no domingo | JUCA | Viramos as faixas de cabeça para baixo. Em sinal de amor contrariado. |
| prazo | Decisão vencida | TIAO | Ninguém respondeu, então resolvi do meu jeito: {option}. |
| emergencia | Menos de 14 disponíveis | PACHECO | Liberei {p} antes da hora por falta de gente. Condição: 60. Fica registrado que avisei. |
