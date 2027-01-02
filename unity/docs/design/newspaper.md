# Jornal, apresentação, demissão e galeria

summary: textos do jornal O Coador (capas por situação, notas da cidade), da apresentação, da demissão e da galeria, com condições exatas; fonte de Resources/Data/newspaper.json

Textos propostos em 01/01/2027 **(sugestão)**. Falta a leitura de quem não escreveu e a leitura em voz alta. Este arquivo é a fonte: depois de mudar um texto, rodar `python3 tools/season-data/newspaper.py`, que confere tudo e escreve o JSON. Elenco, vozes e piadas que voltam: `inbox-events.md`.

## O jornal
O Coador circula onde o clube estiver, do mesmo jeito que o Tião e a Dona Cida. Por isso nunca diz o nome da cidade.

| Campo | Texto |
|---|---|
| nome | O Coador |
| lema | Notícia passada na hora |
| preço | Um café. Com pão de queijo, vem o caderno de esportes |
| preço | Um cafezinho. Fiado, só amanhã |
| preço | Dois dedos de prosa, e o troco é em bala |
| preço | O mesmo do ano passado, que ainda não recebemos |
| canto | Leia antes de embrulhar |
| canto | Se molhar, estende |
| canto | Contém 0% de borra |
| canto | Edição de uma folha só, frente e verso |

Os nomes são inventados. "Passada na hora" é do café e da notícia.

| Código | Quem | Voz |
|---|---|---|
| ADALGISA | Adalgisa Pauta, editora | Corta tudo. Frase de poucas palavras. Faz as manchetes e as erratas |
| VALDIVINO | Valdivino Prosa, do esporte | Conta o jogo pela arquibancada, pela padaria e pelo almoço. Faz as linhas finas |
| NONATO | Nonato Janela, do tempo | Faz a previsão olhando pela janela. Confia mais no joelho do vizinho que no satélite |
| TAVINHO | Tavinho, estagiário | Aplicado, entende tudo ao pé da letra. Faz os desenhos e é o assunto das erratas |
| VENTANIA | Ventania, o jabuti | Assina o horóscopo. Tudo nele é devagar, com folha e com portão |

## Como ler
Cada capa é uma linha: manchete `|` linha fina. Limites: manchete 46, linha fina 90, nota 110, sempre com os nomes mais compridos já trocados.

| Troca | O que é | Conta no limite |
|---|---|---|
| {club} | Clube de quem joga. O limite vale para os clubes de `season.json` | 23 |
| {opp} | Adversário da rodada | 23 |
| {score} | Gols do vencedor primeiro, nas vitórias e nas derrotas: `3 a 1` | 6 |
| {p} | O jogador que a tabela de situações indica | 24 |
| {coach} | `State.CoachName` | 24 |
| {pos} | Posição com o sinal: `12º` | 3 |
| {round} | `Fixture.Round` | 2 |
| {minute} | `87`, ou `90+3` nos acréscimos | 5 |
| {goals} | Gols de `{p}` por extenso: três, quatro, cinco | 6 |
| {speech} | `quote` da fala escolhida na apresentação | 40 |
| {year} | `SeasonRecord.Year` | 4 |
| {division} | `DivisionInfo.Name` | 7 |
| {points} | `SeasonRecord.Points` | 2 |

Há clubes no masculino e no feminino. Por isso **nunca** vem artigo antes de `{club}` ou `{opp}`, e quem treina não tem gênero: nada de "campeão" depois de `{club}` ou `{coach}`. O script recusa esses casos.

## Fatos
O que a condição usa e de onde sai. "Meu" é o clube de quem joga, guardado **antes** de `CloseRound`, porque uma demissão troca `State.ClubId` por -1. Nada aqui pede dado novo no motor.

| Fato | Como calcular |
|---|---|
| GoalsFor, GoalsAgainst | De `RoundReport.UserFixture`, pelo lado do meu clube |
| Diff | `GoalsFor - GoalsAgainst` |
| Derby | `Content.IsDerby(Home, Away)` |
| Round | `UserFixture.Round` |
| Streak | `State.ResultStreak` depois de `CloseRound` |
| Games | `State.GamesInCharge` depois de `CloseRound` |
| PosBefore, PosAfter | `RoundReport.PositionBefore`, `PositionAfter` |
| LateGoal | O último `Goal` ou `OwnGoal` de `match.Events` é um `Goal` meu, com `Minute >= 85` |
| WasBehind | Algum `MatchEvent` com placar meu menor que o do outro |
| OwnGoalFor | Há `OwnGoal` com `ClubId` do adversário |
| OwnGoalAgainst | Há `OwnGoal` com `ClubId` meu |
| SentOff | Há `RedCard` com `ClubId` meu e `PlayerId >= 0` |
| TopGoals | Maior `PlayerRating.Goals` entre os meus |
| KeeperSaves | Eventos `DifficultSave` com `ClubId` meu, do goleiro que mais tem |
| UltimatumToday | `State.Inbox` tem `ultimato` com `Created == State.Date` |
| UltimatumMetToday | `State.Inbox` tem `ultimato-ok` com `Created == State.Date` |
| Champion, Promoted, Relegated | De `SeasonSummary.Record` |

## Situações
Em cada momento sai **uma** capa: a primeira linha da tabela que valer. Dentro da situação, usar a capa usada há mais tempo; empate, sorteio pela seed.

- `AfterRound`: depois de `CloseRound`, se `RoundReport.Stop` for `None`.
- `SeasonEnd`: no lugar da capa da rodada, quando `Stop` é `SeasonOver`. Se também houve demissão, a capa `sacking` vem depois da despedida.
- `Sacked`: depois da cena de demissão. No meio do ano, substitui a capa da rodada.
- `Arrival`: depois da apresentação. `NewSeason`: em `StartNextSeason`, só para quem ficou no mesmo clube.

| id | Momento | Condição | {p} |
|---|---|---|---|
| ultimatum-met | AfterRound | UltimatumMetToday | - |
| ultimatum | AfterRound | UltimatumToday | - |
| debut-win | AfterRound | Games == 1 && Diff > 0 | - |
| debut-draw | AfterRound | Games == 1 && Diff == 0 | - |
| debut-loss | AfterRound | Games == 1 && Diff < 0 | - |
| derby-win | AfterRound | Derby && Diff > 0 | - |
| derby-draw | AfterRound | Derby && Diff == 0 | - |
| derby-loss | AfterRound | Derby && Diff < 0 | - |
| leader | AfterRound | Round >= 5 && PosAfter == 1 && PosBefore > 1 | - |
| win-streak-5 | AfterRound | Streak == 5 | - |
| loss-streak-5 | AfterRound | Streak == -5 | - |
| hat-trick | AfterRound | Diff > 0 && TopGoals >= 3 | Quem tem TopGoals |
| comeback | AfterRound | Diff > 0 && WasBehind | - |
| late-winner | AfterRound | Diff == 1 && LateGoal | Autor de LateGoal |
| own-goal-won | AfterRound | Diff == 1 && OwnGoalFor | - |
| own-goal-lost | AfterRound | Diff == -1 && OwnGoalAgainst | - |
| keeper-hero | AfterRound | Diff >= 0 && GoalsAgainst <= 1 && KeeperSaves >= 4 | O goleiro de KeeperSaves |
| out-of-zone | AfterRound | Round >= 5 && PosBefore > 16 && PosAfter <= 16 | - |
| bottom | AfterRound | Round >= 5 && PosAfter == 20 && PosBefore < 20 | - |
| win-streak-3 | AfterRound | Streak == 3 | - |
| loss-streak-3 | AfterRound | Streak == -3 | - |
| big-win | AfterRound | Diff >= 3 | - |
| big-loss | AfterRound | Diff <= -3 | - |
| red-card | AfterRound | Diff <= 0 && SentOff | Quem levou o vermelho; havendo dois, o primeiro |
| goalless | AfterRound | GoalsFor == 0 && GoalsAgainst == 0 | - |
| win | AfterRound | Diff == 2 | - |
| tight-win | AfterRound | Diff == 1 | - |
| draw | AfterRound | Diff == 0 | - |
| loss | AfterRound | Diff < 0 | - |
| title | SeasonEnd | Champion | - |
| promotion | SeasonEnd | Promoted | - |
| relegation | SeasonEnd | Relegated | - |
| season-end | SeasonEnd | sempre | - |
| presentation | Arrival | sempre | - |
| sacking | Sacked | sempre | - |
| season-opening | NewSeason | sempre | - |

**Medido em 01/01/2027**, em 847 partidas de 45 carreiras no motor atual: vermelho meu em 20% das partidas (por isso a capa só vale sem vitória), 4 ou mais defesas difíceis em 13%, virada em 8%, gol contra que decide em 7%, goleada em 9%, três gols de um jogador em 2%, gol da vitória depois dos 85 em 3%.

## Capas

### win · Vitória por dois
- {club} ganha e pede bis | Foi {score} contra {opp}. O pipoqueiro era a favor de prorrogação.
- Vitória com troco | {club} faz {score}, e a cidade inteira almoça contando o segundo gol.
- Um gol para ganhar, outro por gosto | Deu {score} contra {opp}. Há quem ache que o de sobra foi o mais bonito.
- {club} vence sem suar | O Zé, do roupeiro, nega: suaram, sim, e quem lava é ele.
- Hoje o pão saiu sorrindo | O padeiro comemorou o {score} e errou o troco a favor do freguês.
- Ganhou, e foi bonito | Fez {score} contra {opp}. Teve até passe de lado com intenção.
- A rodada {round} é nossa | {club} vence por {score}, e o sino da praça bateu sem ser hora.
- Buzinaço acaba às dez, por educação | Foi {score}. Dali em diante, comemoraram baixinho, que amanhã tem aula.

### tight-win · Vitória por um
- {club} ganha no sufoco | Deu {score} contra {opp}. A arquibancada saiu sem voz e sem unha.
- Magrinha, mas é vitória | O {score} contra {opp} não encheu os olhos. Encheu a tabela.
- Ganhou por um fio | Foi {score}. O fio vai ser exposto na prefeitura, com placa e discurso.
- {club} vence apertado | Foi {score}. Teve gente assistindo de costas, por segurança.
- Três pontos e um chá de camomila | O chá acabou antes do apito final. {club} fez {score} sem ele.
- Vitória de meia-sola | Bonita não é, mas anda. {club} faz {score} e leva os três pontos.
- Sofrido é mais gostoso | Quem diz isso não estava no estádio. Foi {score} contra {opp}.
- Cidade solta o ar | Estava presa a respiração desde o primeiro tempo. Acabou {score}.

### big-win · Goleada a favor
- {club} dá um baile | Foi {score}. O sanfoneiro não estava escalado e tocou assim mesmo.
- Choveu gol, e ninguém se abrigou | O Nonato previu tempo firme. Foi {score} para o nosso lado.
- Moço do placar pede ajudante | {club} fez {score}. Ele subiu e desceu a escada o jogo inteiro.
- Goleada com sobremesa | Dona Cida prometeu um doce por gol. Com {score}, acabou a goiabada.
- Rede vai para a costureira | Depois do {score} contra {opp}, pediram ponto duplo.
- Faltou dedo para contar | Na arquibancada, emprestaram a mão do vizinho. {club} fez {score}.

### draw · Empate com gols
- {club} empata | Ficou {score} com {opp}. Ninguém comemorou, ninguém devolveu a pipoca.
- Um ponto para cada um | Deu {score} com {opp}. Dividiram a conta, sem os dez por cento.
- Nem festa nem bronca | O {score} com {opp} deixou a praça sem saber que cara fazer.
- Empate morno, café também | Ficou {score}. O do estádio até hoje não decidiu se é quente.
- Empatou, uai | O Valdivino escreveu quatro páginas sobre o {score}. A editora deixou duas palavras.
- {club} soma um ponto | É pouco, mas não ocupa espaço e dá para guardar.
- Ficou tudo do mesmo tamanho | A redação mediu o {score} com régua. Está certo.
- Juiz apita, e ninguém levanta | Com {score} no placar, acharam que ainda tinha mais. Não tinha.

### goalless · Zero a zero
- Zero a zero, com todo o respeito | As redes de {club} e {opp} saíram sem uma ruga.
- Gol tira folga na rodada {round} | Avisou que volta no próximo jogo, se não chover.
- Placar fica como veio da loja | {club} e {opp} não quiseram estragar a pintura.
- Moço do placar termina o livro | Zero a zero com {opp}. Ele recomenda o capítulo nove.
- Teve de tudo, menos aquilo | Escanteio, lateral e uma longa conversa sobre lateral. Gol, nenhum.
- Jogo acaba como começou | Zero a zero com {opp}. A diferença é que no fim ventava.

### loss · Derrota
- {club} perde, e o café esfria | O {score} para {opp} deixou a padaria num silêncio de biblioteca.
- Hoje não era o dia | O calendário da oficina já dizia. {opp} venceu por {score}.
- A bola não quis conversa | Foi {score} para {opp}. Ela nem olhou para trás.
- Derrota para mastigar devagar | Foi {score}. Dona Cida receita feijão e nenhuma opinião até amanhã.
- {club} tropeça | Caiu por {score}, levantou e bateu a poeira do calção.
- Amanhã a gente fala disso | Hoje a redação pede licença. Foi {score} para {opp}.
- Três pontos saem de viagem | Foram com {opp}, depois do {score}. Não deixaram telefone.
- Arquibancada sai em fila e calada | Perdeu por {score}. Na rampa, só se ouvia o vendedor de amendoim.

### big-loss · Goleada contra
- Vamos virar a página | É sério: na página dois tem receita de broa. O placar foi {score}.
- {club} teve um dia ruim | Foi {score}. A editora tirou as fotos, por carinho.
- Leia depois do café | {opp} venceu por {score}. A redação não quis estragar o pão de ninguém.
- Jornal manda um abraço | Foi {score} para {opp}. Quem achar a defesa, favor entregar no estádio.
- Derrota grande, arquibancada maior | Deu {score} para {opp}. Quem ficou até o fim aplaudiu assim mesmo.
- Silêncio na volta | O {score} para {opp} veio no ônibus, sentado na janela.

### derby-win · Clássico vencido
- {club} vence o clássico | Foi {score}. Amanhã a padaria abre uma hora antes, a pedidos.
- Vizinho devolve a escada | Devolveu calado, depois do {score}. Estava com ele desde o Natal.
- Juca jura que já sabia | A faixa dizia VITÓRIA desde cedo. Deu {score}, e a tinta nem secou.
- Buzina até acabar a bateria | Com o {score} contra {opp}, três carros voltaram empurrados e felizes.
- Hoje quem conta a história é a gente | {club} faz {score}. A versão oficial já tem dois gols a mais.

### derby-draw · Clássico empatado
- Clássico acaba em aperto de mão | Ficou {score} com {opp}. A mão foi apertada com bastante força.
- Clássico empata, cunhado não | O {score} com {opp} não resolveu o almoço de ninguém.
- Ninguém ganha, todo mundo teima | Ficou {score} com {opp}. Cada lado jura que empatou melhor.
- {club} empata o clássico | O {score} rendeu meio buzinaço: só os carros do lado esquerdo.
- Faixa do Juca vale de novo | Ela diz É HOJE. Com o {score} contra {opp}, ele guardou para a próxima.

### derby-loss · Clássico perdido
- {club} perde o clássico | Foi {score}. A padaria pede que a conversa fique da porta para fora.
- Aposta paga, bigode raspado | O barbeiro fez hora extra depois do {score} para {opp}.
- Juca enrola a faixa e leva para casa | O pano é um só, e o próximo rascunho já começou. {opp} fez {score}.
- Rádio do vizinho está alto demais | Ele torce para {opp}. Foi {score}, e o botão de volume sumiu.
- Hoje a cidade vai pela outra rua | É para não passar na frente do bar. {opp} venceu por {score}.

### late-winner · Gol no fim
- {p} resolve no fim | Foi aos {minute}. Metade do estádio viu do estacionamento.
- Gol aos {minute} acorda a cidade | {p} marcou, e até o galo do Seu Nonô cantou fora de hora.
- Quem saiu antes ouviu de longe | Aos {minute}, {p} fez o da vitória. Voltaram correndo para gritar junto.
- {club} ganha no fim | Aos {minute}, {p}. O Valdivino já tinha guardado a caneta.
- Relógio pede desculpa pelo susto | Só deixou aos {minute}. {p} não reclamou e fez o gol.

### comeback · Virada
- {club} vira o jogo | Estava perdendo e fez {score}. Viraram também dois copos e uma mesa.
- Jornal joga fora a manchete pronta | Era de derrota. Deu {score} contra {opp}, e a Adalgisa sorriu, dizem.
- De trás para a frente é mais bonito | {opp} já ia longe. {club} chegou depois, com {score}.
- Estava perdido, e alguém achou | O jogo apareceu no fim, são e salvo: {score} contra {opp}.
- Virada tira avó do sofá | Ela tinha desligado o rádio. Foi {score}, e agora quer ouvir tudo de novo.

### own-goal-won · Gol contra que ajuda
- Gol contra, mas a favor | Deu {score}. A redação consultou o dicionário e manteve a frase.
- Obrigado, e desculpe qualquer coisa | {club} faz {score} com ajuda de quem não queria ajudar.
- A bola errou de endereço | O carteiro entende e manda lembranças. Foi {score} contra {opp}.
- Presente não se devolve | Veio sem laço, num desvio. {club} vence por {score}.
- {club} vence de tabela | Bateu no outro time e entrou. Foi {score}, e vale igual.

### own-goal-lost · Gol contra que atrapalha
- Gol contra, abraço a favor | Foi {score} para {opp}. O time todo correu para levantar o colega.
- A bola bateu errado | Só acontece com quem está lá para defender. {opp} venceu por {score}.
- Foi sem querer, e todo mundo viu | O {score} para {opp} saiu num desvio. Ninguém vaiou.
- Canela não tem volante | O desvio decidiu, e {opp} levou por {score}. Ninguém culpa a canela.
- Ninguém foi embora sozinho | Perdemos por {score}, num lance infeliz. O ônibus só saiu com todos.

### red-card · Expulsão
- {p} sai mais cedo | Foi o vermelho. {club} ficou com um a menos e um banho a mais.
- Chuveiro quente antes da hora | Expulso, {p} foi o único do dia a pegar água quente.
- Faltou um na foto | {p} levou o vermelho e acompanhou o resto pelo barulho da torcida.
- Juiz mostra a cor do dia | Era vermelho, e era para {p}. A bola estava perto e não comenta.
- {p} vê o vermelho | Saiu sem reclamar, o que já é notícia. Não joga a próxima.

### hat-trick · Três gols de um só
- {p} faz {goals} | Levou a bola para casa. O Zé quer a bola de volta, lavada.
- Hoje a bola tem dono | {p} marcou {goals} e pôs a bola para dormir no banco do carona.
- Um só fez {goals} | {p} pediu desculpa aos colegas por não ter dividido.
- Mãe de artilheiro não paga o café | {p} fez {goals}. Ela diz que em casa ele nem acerta o cesto.
- {p} não quis parar | Foram {goals}. O moço do placar já levantava quando ele pegava na bola.

### keeper-hero · Goleiro herói
- {p} fecha o gol | Passou o cadeado e foi para casa com a chave no meião.
- Goleiro defende até pensamento | {p} já estava no canto antes de o atacante decidir.
- {p} segura tudo | Na saída, segurou também duas sacolas e o neto do porteiro.
- Trave pede férias: não fez nada | Com {p} ali, ela só assistiu. Diz que foi o melhor lugar do estádio.
- Luvas vão dormir no gelo | Chutaram de todo jeito, e {p} pegou. A luva esquerda pediu aumento.

### win-streak-3 · Três vitórias seguidas
- {club} vence a terceira | Três seguidas. O barbeiro não deixa mais ninguém trocar de cadeira.
- Uma é sorte, três é café forte | {club} ganhou de novo. A redação também não trocou o pó.
- Ninguém mexe em nada | Com três vitórias seguidas, a praça proibiu até trocar lâmpada.
- Três em fila, sem empurrar | Foi {score} contra {opp}. As outras duas já estavam esperando.
- Torcida repete a meia | É a terceira vitória com ela. A família pede uma folga, nem que seja da meia.

### win-streak-5 · Cinco vitórias seguidas
- {club} vence cinco seguidas | O Valdivino ficou sem adjetivo e pegou emprestado o do horóscopo.
- Cinco, e a mão ficou cheia | Para contar a próxima, {club} vai precisar da outra.
- Cidade desaprende a perder | Foi {score} contra {opp}. Na escola, nota baixa agora se chama empate.
- Ninguém lembra da última derrota | Perguntamos na praça. Mudaram de assunto cinco vezes.
- Quinta vitória, mesma camisa | O dono da camisa pede compreensão a quem senta perto.

### loss-streak-3 · Três derrotas seguidas
- {club} perde a terceira | Foi {score}. O padeiro tirou a tabela da parede e pôs uma paisagem.
- Três derrotas, mil palpites | Até o carteiro tem escalação. Ele entrega na terça, com as contas.
- Alguém viu uma vitória por aí? | Ela saiu há três jogos. Quem achar ganha um café desta redação.
- Torcida troca de lugar para dar sorte | Quem sentava atrás foi para a frente. Viu o {score} mais de perto.
- Nuvem parada em cima do time | O Nonato garante que ela anda. Só não disse o dia.

### loss-streak-5 · Cinco derrotas seguidas
- {club} precisa de um domingo | Foram cinco derrotas. A cidade não sumiu: está de braço cruzado, mas está.
- Cinco, e a gente continua aqui | Foi {score} para {opp}. O portão abre no próximo jogo, e a fila também.
- Jornal procura boa notícia | Achamos uma: o pipoqueiro não aumentou o preço. O time perdeu a quinta.
- Hoje a manchete é um café | Está servido na porta da redação, para quem foi ao jogo. Foi {score}.
- Torcida leva banquinho ao treino | Depois de cinco derrotas, foram ficar perto. Levaram bolo.

### leader · Chegou à liderança
- {club} é líder | Penduraram a tabela na padaria. De cabeça para baixo ninguém olha.
- Cidade acorda em primeiro | Foi na rodada {round}. Uma senhora recortou a tabela e pôs num porta-retrato.
- Daqui se vê todo mundo | {club} sobe ao 1º lugar. O Tião levou um casaco, que lá em cima venta.
- Olha para cima: não tem ninguém | {club} lidera depois da rodada {round}. Favor não fazer barulho.
- Primeiro lugar tem vista boa | Torcedor dorme com a tabela debaixo do travesseiro e acorda em cima dela.

### bottom · Caiu para o último lugar
- Tabela vista de baixo | {club} está em {pos}. Daqui, para qualquer lado que se ande, é subida.
- {club} segura a lanterna | Pelo menos ilumina. Ainda há campeonato, e a cidade sabe contar.
- Agora é só para cima | {club} chegou ao {pos} lugar. Não há mais para onde cair, e isso descansa.
- Padaria dobra a tabela ao meio | Assim o {pos} lugar não aparece. Quem quer ver, pede.
- Fim da fila, começo da subida | Rodada {round}: {club} em {pos}. O Juca já trouxe a corneta e o banquinho.

### out-of-zone · Saiu da zona de queda
- {club} põe a cabeça para fora | Está em {pos}. Respirou, olhou em volta e gostou.
- Ufa em letra grande | A rodada {round} tirou o time da zona. A editora autorizou o tamanho da letra.
- Cidade volta a olhar a tabela | {club} subiu para {pos}. Tem gente contando em voz alta.
- Saiu do porão e bateu a poeira | {club} está em {pos}. Deixaram a luz acesa para ninguém voltar.
- Um degrau que vale a escada toda | É o {pos} lugar, fora da zona. Foi comemorado feito taça, mas sem taça.

### ultimatum · Semana de ultimato
- Diretoria quer pontos e dá prazo | Astolfo falou de relógio na mão. O relógio é do clube.
- Contagem começa no clube | {coach} tem poucos jogos para somar pontos. A cidade já fez a conta.
- Presidente perde a paciência | Procurou no terno, na gaveta e na garagem. Deu prazo enquanto não acha.
- Cadeira de {coach} balança | Dona Cida mandou pôr um calço de papelão. Por ora, segura.
- Agora cada ponto tem nome | A diretoria marcou prazo para {coach}. O Juca marcou cantoria.

### ultimatum-met · Cumpriu o ultimato
- {coach} fica | Os pontos vieram dentro do prazo. O calço da cadeira pode sair.
- Astolfo sempre acreditou, diz Astolfo | Os pontos chegaram, e a frase também. {coach} continua.
- Prazo cumprido com recibo | {club} fez os pontos. Dona Cida fez um bolo sem perguntar o resultado.
- Cartão de despedida volta à gaveta | O presidente já tinha assinado. {coach} continua, e ele vai guardar.
- Cidade desfaz a mala dos outros | Já tinham dobrado as camisas de {coach}. Voltaram para o cabide.

### debut-win · Estreia com vitória
- {coach} estreia ganhando | Fez {score}. Na saída, já tinha criança com esse nome escrito na camisa.
- Chegou, pendurou o casaco e venceu | {coach} começa com {score}. O casaco ficou: ninguém deixa tirar do gancho.
- Primeira vez já foi boa | {club} faz {score}. O padeiro batizou um pão e não conta qual.
- Estreia sem gaguejar | Foi {score} contra {opp}. O Tião disse que nem precisou do apito.
- {club} começa vida nova | Vida nova e três pontos: {score}. A cidade pede outra igual.

### debut-draw · Estreia com empate
- {coach} estreia com um ponto | Foi {score} com {opp}. Para primeiro dia, deu para decorar os nomes.
- Estreia termina no meio do caminho | Ficou {score}. Ninguém estranhou ninguém, e isso já ajuda.
- Muito prazer, empate | {coach} e a torcida se conheceram num {score}. Vão se ver de novo.
- Primeira conversa foi educada | Ficou {score} com {opp}. O café da estreia estava mais forte.
- {club} muda e empata | Foi {score}. O armário de {coach} já tem nome na porta e meia dentro.

### debut-loss · Estreia com derrota
- Primeiro dia é sempre comprido | Foi {score} para {opp}. Dona Cida esperou na saída com uma marmita.
- Estreia pede segunda chance | Foi {score} para {opp}. A cidade deu. Deu também um guarda-chuva.
- {coach} já conhece o caminho | O caminho de volta foi calado. Perdeu por {score}, e ainda nem achou a cozinha.
- Ninguém aprende o nome de todos num dia | {club} perdeu por {score}. O Tião vai fazer crachá.
- Estreia torta, aperto de mão firme | Foi {score} para {opp}. O Juca esperou no portão para dar um abraço.

### presentation · Apresentação
- “{speech}” | {coach} chega, e a cidade repete a frase na fila do pão.
- {coach} chega sorrindo | “{speech}”, disse. A camisa veio dois números maior.
- {club} tem gente nova | “{speech}”. Assinou com a caneta do Astolfo e devolveu.
- Cidade ganha mais um café | “{speech}”, disse {coach} na padaria.
- Camisa entregue, foto tremida | “{speech}”, disse. Quem tremeu foi o Tavinho.

### sacking · Demissão
- Obrigado, {coach} | {club} troca o comando. A cadeira da padaria fica guardada.
- {coach} deixa o clube | Saiu pela porta da frente, com uma caixa, e o porteiro ajudou a carregar.
- Hoje o treino começou mais tarde | {coach} se despediu. Ninguém quis apitar primeiro.
- Uma caixa, um café, um abraço | {coach} deixa o clube. Dona Cida mandou marmita para a viagem.
- A cidade acena da calçada | {coach} passou devagar. O Ventania foi até o portão e ficou olhando.

### title · Campeão
- {club} ganha o campeonato | A Adalgisa leu a manchete duas vezes e não cortou nada. Isso não acontece.
- “É NOSSA”, em letra de feira | {club} leva a taça de {year}. Nesta redação, ninguém escreveu sentado.
- Hoje não tem classificado | Ninguém quis vender nada. {club} levou a taça, e a cidade está na rua.
- A taça chegou, e cabe na padaria | Veio com {coach}, passou pela escola e vai dormir no balcão.
- Pode acordar: é verdade | O título é de {club}. O Tavinho leu a tabela três vezes para conferir.

### promotion · Acesso
- {club} sobe | A cidade foi junto, de escada: o elevador da prefeitura só inaugura amanhã.
- Subiu! Segura o chapéu | {club} termina em {pos} e muda de divisão. O Astolfo já subiu o tom.
- Ano que vem é em outro andar | {club} ganhou o acesso. O Zé pergunta se lá em cima faz frio.
- Acesso com fila na porta | O {pos} lugar vale a subida. A fila é para abraçar o porteiro.
- Cidade compra mapa novo | Na outra divisão tem estádio longe. {club} vai, e o ônibus está avisado.

### relegation · Queda
- {club} cai, e a cidade segura | Terminou em {pos}. Na saída, teve mais abraço que conversa.
- Ano que vem a gente busca | {club} caiu de divisão. A faixa do Juca já diz VOLTA, com o pano molhado.
- Dia de café sem conversa | {club} terminou em {pos} e caiu. O bar fechou cedo, e a luz ficou acesa.
- Cair também está na história | Está, na página de dentro. Na de fora a gente põe a volta.
- Arquibancada canta até apagar a luz | {club} caiu. Cantaram mais alto que no dia da melhor vitória.

### season-end · Fim de temporada sem taça, acesso ou queda
- {club} termina em {pos} | Nem taça, nem susto. O Valdivino chama isso de ano mobiliado.
- Cortina fecha, e ninguém caiu dela | {club} acaba em {pos}. O contrarregra agradece.
- Acabou o ano, sobrou pipoca | {club} fica em {pos}. O pipoqueiro já pensa no próximo.
- Foi um ano de {pos} lugar | Em dez anos, alguém vai dizer que foi melhor. Este jornal vai confirmar.
- Férias! Alguém segure o jabuti | Com o {pos} lugar garantido, abriram o portão. O Ventania notou.

### season-opening · Abertura da temporada
- Começa tudo outra vez | {club} abre o ano com zero pontos e nenhuma derrota.
- Tabela limpa, chuteira engraxada | O Zé conversou com todas. {coach} conversou com o resto.
- {club} volta das férias | Dois voltaram bronzeados, um voltou no dia errado, e o Ventania nem saiu.
- Hoje todo mundo é campeão ainda | Aproveite: dura até a primeira rodada. {coach} já tem o time na cabeça.
- Cheiro de grama e café coado | A temporada vai começar. A redação trocou o pó e a fita da máquina.

## Notas da cidade
Cada edição leva de 3 a 5 notas, de tipos diferentes, e nenhuma se repete enquanto houver outra. O texto entre parênteses nas legendas é o desenho.

`quando` diz se a nota pode sair. `sempre`: ordem livre. `evento`: `State.Inbox` tem esse `EventId` com `Created` nos últimos 10 dias. Com letra, `Chosen` é aquela opção (A = 0). Com número depois da letra, `Outcome` também (1 = 0). Nota com `evento` passa na frente das livres.

### cidade
- sempre | Roubaram a cena no teatro. A cena passa bem e estreia sexta, às oito.
- sempre | A ponte nova foi inaugurada pela terceira vez. O rio pergunta quando chega a parte do meio.
- sempre | O relógio da praça está certo duas vezes por dia. A prefeitura estuda subir para três.
- sempre | A banda ensaiou na rua. Dois vizinhos dançaram, um mudou de calçada, e o cachorro entrou no tom.
- sempre | Fila na padaria deu a volta no quarteirão. Quando chegou na porta, ninguém lembrava de quê.
- sempre | Seu Nonô informa que a Mimosa está bem, obrigado, e que ela não dá entrevista.
- sempre | O prefeito Hermínio cortou a fita do próprio embrulho. Era uma tesoura.
- sempre | Dona Lourdes comunica que domingo vai fazer frio. Não é previsão. Ela já decidiu.
- evento vaca | Vaca entra no treino e é marcada. Segundo testemunhas, foi ela quem marcou.
- evento vaca-volta:A | Mimosa ganha crachá do clube e come. O setor de pessoal emitiu a segunda via.
- evento vaga:A | A vaga da presidência agora é do Ventania. Ele estaciona em quarenta minutos, e sem bater.
- evento churrasqueira-nova:B | Vaga dourada vira ponto turístico. O chuveiro do vestiário segue sem visitas.
- evento onibus:B | Ônibus do time para na serra, e nasce um coral. Procura-se quem saiba uma segunda música.
- evento busto:A | Inaugurado o busto de quem treina o time. O dentista da cidade agradece a semelhança.
- evento faixa-torta:A | Moradores gritam GLÓ sem saber o que é. O dicionário foi consultado e gritou também.
- evento casaquinho:C | Ventania aparece de suéter. As mães do elenco estudam uma touca.
- evento espiao:C | Moço desce do pé de manga com binóculo e meia dúzia de mangas. Devolveu o binóculo.
- evento chuva | Sapo que ocupou a grande área recusa proposta e diz que está feliz onde está.
- evento protesto | Torcida vira a faixa de cabeça para baixo. Três pessoas leram plantando bananeira.
- evento bem-vindo | Procura-se quem ensine o caminho da cozinha do clube a quem acabou de chegar. Paga-se em broa.

### classificado
- sempre | VENDE-SE escada. Motivo: já subi.
- sempre | TROCO violão por silêncio. Tratar com os vizinhos do violeiro.
- sempre | PROCURA-SE o dono da meia achada no estádio. Ela torce bem e sente falta do par.
- sempre | ALUGA-SE guarda-chuva por hora. Em dia de sol, sai mais barato e ninguém quer.
- sempre | PERDEU-SE a hora. Quem achar, favor avisar o motorista do ônibus do clube.
- sempre | VENDE-SE corneta pouco usada. Quem vende é o vizinho do Juca, e o Juca não sabe.
- sempre | COMPRO tampa de panela. A panela eu já tenho. Falar com Dona Cida, e falar pouco.
- sempre | VAGA DE GARAGEM: não há. Por favor, parem de perguntar. Assinado, a presidência.
- evento goleiro-musica | COMPRA-SE disco novo para o vestiário. Urgente. Aceita-se qualquer um, menos aquele.
- evento sequencia:A | PROCURA-SE lavadeira corajosa para 23 pares de meião. Pregador de nariz por conta da casa.
- evento chuteira:B | EXPOSIÇÃO: chuteira da sorte, aposentada e na moldura. Visitas até as cinco. Não fazer barulho.

### tempo
- sempre | Sol, com chance de alguém dizer que vai chover. Nonato olhou pela janela e confirma.
- sempre | Chuva à tarde. Quem lavou o carro hoje deve se apresentar à redação.
- sempre | Frio de manhã, calor ao meio-dia, e à noite a mãe da gente tinha razão sobre o casaco.
- sempre | Nublado. O Nonato limpou a janela, e abriu sol.
- sempre | Vento forte no domingo. Segure o chapéu, o jornal e a opinião sobre o juiz.
- sempre | O satélite diz sol. O joelho do vizinho diz chuva. Este jornal fica com o joelho.

### horoscopo
- sempre | TOURO: não corra. Eu nunca corri, e olha onde estou: quase no portão.
- sempre | PEIXES: um desconhecido vai lhe oferecer alface. Aceite.
- sempre | LEÃO: hoje você chega atrasado. Eu cheguei na terça e ninguém reclamou.
- sempre | VIRGEM: arrume a casa. A minha está sempre arrumada, porque só cabe eu.
- sempre | GÊMEOS: dia bom para viajar. Comece agora, que até o muro são três dias.
- sempre | CÂNCER: se o dia apertar, entre no casco. Se não tiver casco, serve cobertor.
- sempre | LIBRA: pese bem a decisão. Folha ou fruta? Errado. As duas.
- sempre | SAGITÁRIO: olhe para a frente. Para trás eu demoro muito a virar.
- sempre | ÁRIES: paciência. O portão abre para quem espera. Eu cronometrei.
- evento jabuti:A | TODOS OS SIGNOS: alguém vai carregar você de volta. Foi bom enquanto durou.

### legenda
- sempre | (Ventania diante do portão aberto) “Assim não tem graça.”
- sempre | (Ventania e uma lebre na linha de chegada) “Eu vim ver o jogo. Você veio correndo por quê?”
- sempre | (Mimosa na barreira, entre dois zagueiros) “Ela foi a única que não virou de costas.”
- sempre | (Astolfo dando brilho na vaga vazia) “Hoje ela está linda.”
- sempre | (Juca pintando a faixa por cima da faixa) “Se raspar, aparece 1970.” O Juca nega.
- sempre | (Zé lendo para uma fila de chuteiras) “E calçaram felizes para sempre.”
- sempre | (Dona Cida com a colher apontada para o juiz) “Repete. Devagar.”
- sempre | (Dois pombos no travessão) “Vem sempre aqui?” “Só quando o ataque deixa.”

### carta
- sempre | “O Coador chega molhado quando chove. Quando não chove, não chega.” Assinante da rua de cima
- sempre | “Sou contra a corneta às seis. Às sete, toco junto.” Vizinha do hotel
- sempre | “O jornal errou o meu nome. Não vou dizer qual é, para ver se acertam.” Leitor atento
- sempre | “Recortei a receita de broa, e atrás estava a tabela. Ficou ótima.” Dona de casa e de time
- sempre | “Por que a bola do juiz fica com o juiz?” Bia, 9 anos. Resposta: estamos apurando, Bia.
- sempre | “O gandula também cansa. Obrigado pela atenção.” O gandula
- evento corneta:B | “Quem mandou o time para o hotel da minha rua? A corneta veio junto.” Morador com sono
- evento musica | “A música da torcida tem goiabada. Cadê o queijo?” Leitor preocupado

### errata
- sempre | ERRATA: onde se leu “o juiz engoliu o apito”, leia-se “o Tavinho entendeu errado”.
- sempre | ERRATA: a foto de ontem era do time de 1962. Explica o bigode, e o placar também.
- sempre | ERRATA: dissemos que entrada é franca. Franca é a bilheteira. A entrada é paga.
- sempre | ERRATA: na receita de broa, a medida é uma xícara, e não uma sacola. Aos bombeiros, obrigado.
- sempre | ERRATA: a errata de ontem estava certa. O erro foi ter pedido desculpa.
- sempre | ERRATA: publicamos as palavras cruzadas já feitas. O Tavinho achou que era para ajudar.
- sempre | ERRATA: o jabuti não “fugiu em disparada”. Fugiu. A disparada foi do repórter.
- evento noite | ERRATA: a foto do forró não era antiga. Antigo era o fotógrafo.

## Apresentação
Ao assumir um clube. Ordem: fala do Astolfo com a camisa, pergunta da Kátia, três falas para escolher, reação, e no dia seguinte a capa `presentation` com a citação.

A variante sai de `State.Goal` e `LevelOf(ClubId)`, na ordem. Limites: presidência 170, pergunta 120, opção 24, fala 110, reação 120, citação 40. Efeitos de -3 a +4, na diretoria (Board), na torcida (Crowd) e na moral do elenco (Squad).

| Variante | Condição | Quem |
|---|---|---|
| giant | Goal <= 4 && Level == 1 | Briga pelo título da Série A |
| favorite | Goal <= 4 && Level > 1 | Tem de ficar entre os quatro |
| middle | Goal == 10 | Até o 10º |
| underdog | Goal >= 16 | Não cair |

### giant
PRESI: Este é o maior clube do mundo, segundo a minha mãe. Aqui a meta é brigar pelo título. Esta é a camisa. Aquela, lá fora, é a minha vaga. Não confunda.
KATIA: Ao vivo para quarenta mil ouvintes: você chega para ganhar a taça ou só para dizer que chega perto?
- humble · Vou chegar trabalhando => Cheguei cedo e o portão estava fechado. Amanhã eu chego na mesma hora, e a gente conversa. | O elenco gostou. O porteiro ficou com o telefone anotado. | O trabalho começa quando abrir o portão | Board+1, Squad+3, Crowd-1
- ambitious · É para levar a taça => Vi um espaço na estante de taças. Não gosto de estante com espaço. | A torcida gritou. Astolfo foi medir a estante e achou que cabem duas. | Não gosto de estante com espaço | Crowd+4, Board+2, Squad-2
- funny · Só vim ver a estante => Errei de porta, eu vinha entregar o lanche. Mas já que me deram a camisa, eu fico. | O Tião riu primeiro. O lanche existia e acabou em um minuto. | Já que me deram a camisa, eu fico | Squad+4, Crowd+1, Board-2

### favorite
PRESI: Nossa meta é ficar entre os quatro. Digo quatro porque três parece pressa e cinco parece desculpa. A camisa é sua. O cabide é do clube, por favor.
KATIA: Todo mundo diz que este time tem de ficar entre os quatro. Você concorda ou concorda muito?
- humble · Um jogo de cada vez => Concordo com o próximo jogo. Depois dele, eu concordo com o outro. | Astolfo anotou a frase e a data. A Kátia ficou sem a segunda pergunta. | Eu concordo com o próximo jogo | Board+3, Squad+1, Crowd-1
- ambitious · Quatro? Quero o primeiro => O quarto lugar é bom, mas tem três na frente atrapalhando a vista. | O Juca saiu correndo atrás do pano. Os jogadores se olharam. | Tem três na frente atrapalhando a vista | Crowd+4, Board+1, Squad-1
- funny · Sei contar até quatro => Eu sei contar até quatro. Para mais, chamo o Tião. | O Tião contou até cinco, com orgulho. A amizade começou ali. | Eu sei contar até quatro | Squad+3, Crowd+1, Board-1

### middle
PRESI: Queremos até o décimo lugar. É um número redondo, cabe na porta e não assusta visita. Vista a camisa. Se ficar grande, o Zé encolhe na primeira lavagem.
KATIA: Meio da tabela é lugar de descanso ou de passagem? Pode responder, são só dois minutos.
- humble · Primeiro eu escuto => Hoje eu vim ouvir. Me disseram que quem manda aqui é a cozinha. | Dona Cida ouviu do corredor. Apareceu um prato, e era dos fundos. | Quem manda aqui é a cozinha | Squad+4, Crowd+1, Board-1
- ambitious · Meio é lugar de passar => No meio da escada ninguém põe cadeira. A gente está subindo. | Aplaudiram em pé. Astolfo perguntou se a cadeira era indireta. | No meio da escada ninguém põe cadeira | Crowd+3, Squad+1, Board-1
- funny · Gostei do café => Ainda não vi o campo, mas o café é de time grande. | Risada geral. O café subiu de preço antes do fim da entrevista. | O café é de time grande | Crowd+2, Squad+2, Board+0

### underdog
PRESI: Vou falar a verdade: a meta é não cair. O dinheiro é pouco, o chuveiro é frio, e a torcida é a melhor que eu já vi. A camisa foi passada hoje cedo, com carinho.
KATIA: Dizem por aí que este time já caiu e só falta avisarem. O que você veio fazer aqui?
- humble · Vim ajudar => Vim ajudar. Se cada um segurar uma ponta, isso não cai. | Ninguém falou nada. O Zé segurou a ponta da mesa, que de fato balançava. | Cada um segura uma ponta, e não cai | Squad+4, Crowd+2, Board+0
- ambitious · Vamos dar trabalho => Avisa a eles que ninguém me avisou. E que eu não vou atender o telefone. | O Juca chorou na corneta. Saiu uma nota que ninguém conhecia. | Avisa que eu não vou atender | Crowd+4, Squad+1, Board-1
- funny · Cair? Já vim de baixo => Tropecei na entrada, e todo mundo viu. Pronto, a queda do ano já foi. | A sala veio abaixo de rir. Astolfo bateu na madeira três vezes, e saiu no rádio. | A queda do ano já foi, na entrada | Squad+3, Crowd+2, Board-1

## Demissão
Triste e carinhosa, com um sorriso no meio. Ordem: conversa com o Astolfo, capitão no vestiário, Zé na porta, resumo da passagem, carta da Bia. Ninguém culpa ninguém.

`r` é `State.History.Last()`, com `r.Sacked`. A primeira linha que valer. `{p}` é o capitão: entre `State.Lineup.Starters`, quem tem mais liderança (o menor id no empate, como em `EngineLineup`), lido antes de aceitar outra proposta. Limites: presidência 170, capitão 120, Zé 120, Bia 320.

| Variante | Condição |
|---|---|
| champion | `State.History` tem `Champion` com `ClubId == r.ClubId` |
| relegated | r.Relegated |
| loved | State.Crowd >= Tuning.ProtestCrowd |
| few-games | State.GamesInCharge <= 10 |
| year-end | State.Phase == SeasonOver |
| common | sempre |

**Medido**, em 37 demissões de 260 carreiras de um ano, metade delas mal escalada de propósito: queda 13, fim de ano sem queda 7, meio do ano 17. A torcida estava em 30 ou mais em 12 delas; em nenhuma passou de 57. O ultimato só vem depois de 5 jogos e dura 3, então a demissão mais rápida no meio do ano é a do 8º jogo.

### champion
PRESI: Sente aqui. Na minha cadeira, hoje pode. A diretoria decidiu mudar. Mas a taça que você trouxe não muda de lugar: eu tiro o pó dela toda sexta, e sozinho.
CAPTAIN: {p}: Naquele dia da taça, você ficou atrás na foto. A gente pôs outra no armário, com você na frente.
ZE: Guardei a chuteira do título, chefe. Ela perguntou se você volta. Eu disse que taça não anda sozinha.
BIA: Oi, é a Bia. Meu pai falou que quem ganha taça não vai embora nunca, só muda de endereço. Eu levantei a taça no dia da festa. Pesava mais que o meu irmão. Obrigada por ela. Meu irmão eu também levantei, mas não teve foto. Se você ganhar outra, me chama? Eu já sei segurar.

### relegated
PRESI: O clube caiu, e eu caí da cadeira. Ela também não era boa. Vou pôr outra pessoa para buscar a volta. Obrigado por não ter saído antes, quando era mais fácil.
CAPTAIN: {p}: Quem caiu foi a gente, com você na beira do campo até o fim. Ninguém aqui esqueceu isso.
ZE: Os uniformes vão para a gaveta de baixo, chefe. A gaveta é a mesma. No ano que vem eu troco.
BIA: Oi, é a Bia. Eu chorei no domingo, mas foi pouco, porque a pipoca molha. A professora explicou que cair é para aprender a levantar. Eu perguntei se dava para aprender de outro jeito, e ela pensou bastante. Eu vou continuar indo ao estádio. Fiz um desenho seu acenando. A mão saiu grande. É para dar para ver de longe.

### loved
PRESI: A diretoria votou. Tem gente no portão desde cedo, e não é por minha causa. Saia pela frente, por favor. Se sair por trás, eles vêm me perguntar por quê.
CAPTAIN: {p}: A gente ia dar um abraço aqui dentro. Mas lá fora tem uma cidade na fila, então vamos no fim dela.
ZE: Lavei a sua jaqueta, chefe. Não saiu o cheiro de churrasco. Achei melhor não insistir.
BIA: Oi, é a Bia. Eu fui no portão com todo mundo. O seu Juca disse que não ia chorar, e a corneta dele encheu de água. Eu não entendi por que você vai embora se todo mundo queria que ficasse. Perguntei para oito adultos. Ninguém soube. Se no clube novo tiver lugar do seu lado, eu caibo. Não ocupo muito.

### few-games
PRESI: Foi rápido, eu sei. Ainda nem achei o seu crachá para pedir de volta. Os pontos não vieram, e eu prometi uma resposta à diretoria. Leve o café da garrafa. É bom.
CAPTAIN: {p}: Foi pouco tempo. Você já sabia o nome de todo mundo, e o do meu filho. Isso não é pouco.
ZE: Eu ainda estava amaciando o seu apito, chefe. Leva. Ele é novo, mas já sabe o seu jeito.
BIA: Oi, é a Bia. Você ficou pouquinho! Eu ainda estava aprendendo a desenhar a sua cara. Por enquanto só acertei a orelha. Uma vez eu mudei de escola no meio do ano e achei que ninguém ia lembrar de mim. Lembraram. Guardaram até a minha borracha. Eu vou guardar a orelha.

### year-end
PRESI: Li a tabela de frente, de lado e com óculos emprestados. Ficou longe do que combinamos. Vamos seguir com outra pessoa. O ano foi comprido, e você ficou nele todo dia.
CAPTAIN: {p}: O ano acabou, e ninguém quis limpar o seu quadro. Ainda está lá a última escalação, com a letra torta.
ZE: Achei a sua caneca no armário das chuteiras, chefe. Lavei duas vezes. Na terceira eu já estava enrolando.
BIA: Oi, é a Bia. As férias da escola e as do campeonato chegaram juntas. Eu também não fiquei entre os quatro primeiros, e minha mãe fez bolo assim mesmo. Pedi para ela fazer um para você. Ela disse que bolo não vai pelo correio. Então estou mandando a receita. A parte do fogão é com um adulto.

### common
PRESI: Os pontos não chegaram no prazo. Eu tinha comprado um cartão para este dia e não gostei de nenhuma frase dele. Escrevi só obrigado. Fica estranho, mas é meu.
CAPTAIN: {p}: A gente devia ter corrido mais um pouco. Amanhã vamos correr, e vai faltar o seu grito.
ZE: Pus uma chuteira velha na sua caixa, chefe. Não serve em ninguém. Ela só queria conhecer outro lugar.
BIA: Oi, é a Bia. Meu pai leu que você vai trabalhar em outro clube. Eu fiquei com raiva do jornal, mas depois precisei dele para secar o tênis. Queria perguntar uma coisa: quem troca de time tem que trocar de amigos? Espero que não. O Ventania foi andando atrás do seu carro. Está quase na esquina. Dá tempo de acenar.

## Galeria
Nada de antes da carreira entra aqui. As medalhas ficam com quem treina, mesmo trocando de clube.

### Medalhas
20 medalhas. Uma vez ganha, não se perde: o save precisa de **uma lista nova** com id e data (e o clube), porque `Fixture` só guarda o ano atual. As condições em si usam só dados que já existem. "Últimas n" são as do meu clube em `State.Divisions`, na ordem das rodadas. Nome até 24 letras, descrição até 80.

| id | Nome | Descrição | Momento | Condição |
|---|---|---|---|---|
| first-win | Primeiro café | Venceu a primeira partida da carreira. Veio sem açúcar e foi doce. | AfterRound | Diff > 0 |
| derby | Dono da padaria | Venceu um clássico. Hoje o rival compra pão em outro lugar. | AfterRound | Derby && Diff > 0 |
| big-win | Moço da escada | Venceu por três ou mais. O placar pediu hora extra. | AfterRound | Diff >= 3 |
| comeback | Do avesso | Estava perdendo e venceu. Veste bem dos dois lados. | AfterRound | Diff > 0 && WasBehind |
| late-winner | Fica até o fim | Ganhou com gol depois dos 85. Quem saiu antes ainda se explica. | AfterRound | Diff == 1 && LateGoal |
| clean-sheets | Porteira fechada | Três jogos seguidos sem levar gol. Nem o Ventania passou. | AfterRound | Games >= 3 && GoalsAgainst == 0 nas últimas 3 |
| five-wins | Mão cheia | Cinco vitórias seguidas, uma por dedo. | AfterRound | Streak >= 5 |
| hat-trick | Cadê a bola? | Um jogador seu fez três gols ou mais e levou a bola. | AfterRound | TopGoals >= 3 |
| survivor | Calço na cadeira | Cumpriu um ultimato. O cartão de despedida voltou à gaveta. | AfterRound | UltimatumMetToday |
| crowd | Virou verso | A torcida chegou a 90. Seu nome rima até com goiabada. | AfterRound | State.Crowd >= 90 |
| settled | Gancho do casaco | 38 jogos no mesmo clube. O gancho já é seu. | AfterRound | Games >= 38 |
| parking | Vaga de jabuti | Deu ao Ventania a vaga do Astolfo. Foi justo. | AfterDecision | item.EventId == "vaga" && item.Chosen == 0 |
| goal-met | Palavra dada | Terminou o ano com a meta da diretoria cumprida. | SeasonEnd | !r.Sacked && r.Position <= r.Goal |
| fair-play | Canela de veludo | Uma temporada inteira no clube, com dois vermelhos ou menos. | SeasonEnd | Games >= 19 && soma dos meus Reds nas 19 <= 2 |
| top-scorer | Pé calibrado | O artilheiro da divisão era seu. O Zé diz que era a chuteira. | SeasonEnd | Content.Squad(r.ClubId) contém r.ScorerId |
| coach-of-year | Chapéu do ano | Foi quem mais rendeu acima do esperado na divisão. | SeasonEnd | !r.Sacked && Summary.CoachOfYearClubId == r.ClubId |
| promoted | Escada acima | Subiu de divisão. O ônibus pediu um mapa maior. | SeasonEnd | r.Promoted |
| champion | Taça no balcão | Ganhou o campeonato. A taça dormiu na padaria. | SeasonEnd | r.Champion |
| comeback-coach | Com a mesma caixa | Depois de uma demissão, levou uma taça ou subiu de divisão. | SeasonEnd | (r.Champion \|\| r.Promoted) && um registro anterior tem Sacked |
| top-champion | O telhado | Levou a taça da Série A. Daqui não tem mais escada. | SeasonEnd | r.Champion && r.Level == 1 |

### Placas
Até 60 letras, com os nomes mais compridos.

| id | Quando | Texto |
|---|---|---|
| title | r.Champion | Título da {division} de {year}. Não beber café nela. |
| title-points | r.Champion | {club}, {year}. {points} pontos e uma cidade rouca. |
| promotion | r.Promoted | Acesso de {year}. Subiu em {pos}, sem elevador. |
| coach-of-year | coach-of-year | {coach}, destaque da {division}, {year}. |
| top-scorer | top-scorer | {p}. Artilheiro da {division}, {year}. |
| goal | goal-met | Meta cumprida em {year}. Assinado: Astolfo, com firma. |

### Estantes vazias
| id | Canto | Texto |
|---|---|---|
| coach-cups | Técnico | Ainda não tem taça. Dona Cida já passou o pano, por otimismo. |
| coach-cups | Técnico | Espaço reservado. O Ventania foi buscar a taça e volta logo. Logo dele. |
| coach-medals | Técnico | Nenhuma medalha por enquanto. O prego já está na parede. |
| coach-medals | Técnico | Medalha pega melhor em quem já suou um pouco. Joga uma partida e volta. |
| club-cups | Clube | Esta estante espera a primeira taça da sua passagem. Ela tem paciência. |
| club-cups | Clube | Por enquanto, guardamos aqui a garrafa do Tião. |
| club-campaigns | Clube | A primeira campanha aparece aqui quando o ano acabar. |
| club-records | Clube | Sem recorde ainda. O Zé mediu o corredor: doze chuteiras. |
| cutouts | Recortes | Nenhum recorte. A tesoura está com o prefeito. |
| cutouts | Recortes | O Coador ainda não escreveu sobre você. A Adalgisa mandou guardar a página. |

### Recordes
Só o que a carreira sabe contar hoje. `H` é `State.History`; `F` são as partidas já jogadas do meu clube na temporada atual.

| id | Canto | Rótulo | De onde sai |
|---|---|---|---|
| seasons | Técnico | Temporadas contadas | Anos diferentes em H |
| clubs | Técnico | Clubes por onde passou | ClubId diferentes em H, mais o atual |
| titles | Técnico | Taças na estante | Registros de H com Champion |
| promotions | Técnico | Escadas subidas | Registros de H com Promoted |
| goals-met | Técnico | Palavras cumpridas | Registros de H sem Sacked e com Position <= Goal |
| sackings | Técnico | Caixas carregadas | Registros de H com Sacked |
| reputation | Técnico | Reputação | State.Reputation |
| games | Clube | Jogos neste clube | State.GamesInCharge |
| best-position | Clube | Melhor colocação | Menor Level e, nele, menor Position em H, com o ClubId atual |
| most-points | Clube | Mais pontos num ano | Maior Points em H, com o ClubId atual |
| season-biggest-win | Clube | Maior vitória do ano | Maior diferença a favor em F |
| season-goals | Clube | Gols do ano | Soma dos gols a favor em F |
| season-clean-sheets | Clube | Porteiras fechadas no ano | Partidas de F sem gol sofrido |
| streak | Clube | Vitórias em fila, agora | State.ResultStreak, se for maior que 0 |

Total de vitórias na carreira, maior goleada de todos os tempos e maior sequência da carreira **não dá para mostrar hoje**: o save não guarda partidas de anos anteriores. Se a tela quiser, precisa de contadores novos.

## Carreira longa

As situações do Condor, do ex-jogador que vira técnico e do fim da carreira, e as frases do álbum, da história, dos marcantes e do reencontro, moram em `career.md`, uma vez só. `newspaper.py` lê de lá.

## Copas e estadual
As trocas, os fatos, as situações e as capas desta seção já são exportados por `newspaper.py`. As falas do sorteio e da taça ainda não: entram com as cenas (T024). Textos propostos em 02/01/2027 **(sugestão)**, sem a leitura de quem não escreveu. Limites e regras de gênero: os de "Como ler".

### Trocas novas
| Troca | O que é | Conta no limite |
|---|---|---|
| {phase} | `PhaseName(cup, phase)` da partida que acabou: `Oitavas de final`. Só no começo da frase, sem artigo | 16 |
| {steps} | `CupUi.Steps`: `Duas divisões acima`. Só no começo da frase | 19 |

Em decisão por pênaltis, `{score}` é um empate (`1 a 1`). Por isso nenhum texto daqui diz "venceu por" nem "perdeu por". `{year}` é o ano da temporada.

### Fatos novos
| Fato | Como calcular |
|---|---|
| Cup | `UserFixture.Cup` |
| Through | `RoundReport.Through` |
| CupWon | `RoundReport.Champion` |
| Steps | `StepsAbove(adversário)` |

### Situações das copas
Momento novo, `AfterTie`: no dia de copa ou estadual, no lugar de `AfterRound`. Mesma regra: a primeira linha que valer. `{p}` não é usado.

| id | `Front` | Momento | Condição |
|---|---|---|---|
| giant-killed | GiantKilled | AfterTie | Through && !CupWon && Steps > 0 |
| cup-title | CupTitle | AfterTie | CupWon && Cup == National |
| state-title | StateTitle | AfterTie | CupWon && Cup == State |
| cup-out | CupOut | AfterTie | !Through && !CupWon |
| cup-through | CupThrough | AfterTie | Through |

O `!CupWon` da primeira linha é de propósito: sem ele, ganhar a **final** de um clube de divisão acima daria a capa do gigante, e a da taça nunca sairia. `cup-out` e `cup-through` servem às duas competições, e por isso dizem "mata-mata", e não "copa".

### Capas das copas
Cinco por situação, que é o mínimo que o script já cobra.

#### giant-killed · Derrubou um gigante
- {club} derruba um gigante | {steps} é onde joga {opp}. Hoje erraram o degrau.
- Gigante tropeça em quintal pequeno | {opp} olhava para cima. {club} estava logo ali embaixo.
- Mapa precisa de correção | {steps}, diz a tabela, mora {opp}. Hoje era aqui ao lado.
- Cidade pequena, barulho grande | {opp} ouviu de perto. O sino da praça pediu folga, e ninguém deu.
- Ninguém avisou que era impossível | O Tavinho ia avisar e esqueceu. {club} tirou {opp}.

#### cup-title · Título da copa
- {club} leva a copa | A Adalgisa mandou imprimir sem cortar nada, nem o choro do Valdivino.
- A copa de {year} dorme aqui | Está na cozinha da Dona Cida. Quem quiser ver, lave as mãos.
- Seis fases, e a última foi festa | {club} ficou com a taça, e a cidade ficou sem voz.
- Quarta-feira agora é feriado | O prefeito assinou em cima do bumbo. {club} levou a copa.
- O país aprendeu o nosso nome | {club}, com todas as letras. O Tavinho soletrou por telefone.

#### state-title · Título do estadual
- {club} manda no estado | A taça parece uma jarra, e a cidade achou mais prático assim.
- É taça, é jarra, é nossa | O prefeito entregou com discurso. Na metade, já tinha suco nela.
- Vizinho, pode vir ver a taça | Visitas das duas às quatro. Torcida de {opp} ganha lugar na sombra.
- Três jogos, uma jarra, muito suco | {club} levou o estadual. Dona Cida mandou buscar mais laranja.
- Estadual de {year} já tem dono | {club} ergueu a jarra pela alça. Pelo bico, ela pinga.

#### cup-out · Eliminação
- Paramos por aqui | {phase}: quem segue é {opp}. A gente também, mas para casa.
- {club} sai do mata-mata | {phase}. A arquibancada desceu a rampa de braço dado.
- A mala volta antes do combinado | Quem passou foi {opp}. Metade das roupas nem saiu do cabide.
- Mata-mata não dá segunda chance | A cidade dá. Já tem gente guardando lugar na grade para o próximo jogo.
- Sobrou feijão, faltou placar | Ficou {score}. Dona Cida serve hoje no portão, e é para repetir.

#### cup-through · Classificação
- {club} segue no mata-mata | {phase}: passou. O Tião desfez a mala só para fazer outra.
- Ainda não é hora de guardar a mala | {opp} fica. O motorista já pediu o próximo endereço.
- Passou, e a marmita vai junto | Ficou {score}. Dona Cida pôs mais feijão de molho, por confiança.
- A chave anda, e o nosso nome anda nela | O Tavinho preenchia a lápis. Hoje a editora emprestou a caneta.
- Quem tem pressa, que torça por outro | Passamos por {opp}. A cidade aceita mais uma noite sem dormir.

### Falas do sorteio
Cena E05-02, 6 segundos. Quem fala é sempre o Tião, em um balão. Limite **(sugestão)**: 80, com `{opp}` valendo 23. Uma fala de `open` enquanto a tigela roda; quando o papel abre, uma da primeira linha que valer. Não repetir até acabar a lista. O estadual não tem cena: a chave dele já vem pronta.

| Lista | Condição |
|---|---|
| open | Antes de abrir a bolinha |
| final | `phase == 6` |
| derby | `IsDerby` |
| giant | `StepsAbove(opp) > 0` |
| lower | `StepsAbove(opp) < 0` |
| home | O clube joga em casa |
| away | sempre |

#### open
- O moço mexe as bolinhas como quem escolhe tomate na feira.
- Vou fechar os olhos, chefe. Depois você me conta.
- O Astolfo está de dedos cruzados. Até o da chave da garagem.
- Essa bolinha ficou por último na tigela. Conheço gente assim.

#### final
- Duas bolinhas só, chefe. E nenhuma delas me deixou dormir.
- Final contra {opp}. Passei a camisa boa e queimei a outra.
- {opp}, na final. A bolinha tremeu. Ou foi a minha mão.

#### derby
- {opp}! Tanta bolinha, e sai o vizinho. Conto ao Juca depois.
- É {opp}. O pano do Juca nem secou do último.
- Deu {opp}. Esta semana eu compro pão em outro bairro.

#### giant
- {opp}. Jogam lá em cima. Sorte que o elenco gosta de escada.
- Saiu {opp}. O Astolfo mandou conferir a bolinha. Duas vezes.
- É {opp}. Respira, chefe. Eu respiro depois.

#### lower
- {opp}. Jogam lá embaixo, sem medo. Medo tenho eu.
- Saiu {opp}. Não sorria, chefe, que a tigela está olhando.
- É {opp}. O elenco gostou demais. Vou esconder a tabela deles.

#### home
- {opp}, e é aqui. Dona Cida já perguntou quantos pratos.
- Em casa, contra {opp}. O Ventania nem precisa fazer mala.
- {opp} vem aqui. Vou varrer o vestiário deles. Por cima.

#### away
- {opp}, e é lá. O motorista sabe o caminho. Vou levar um mapa.
- Fora, contra {opp}. Separei a garrafa térmica grande.
- {opp}, e é fora. Levo travesseiro ou coragem? Levo os dois.

### Falas da taça
Cena E05-06, 5 segundos. Faixa em cima e um balão embaixo, de uma das cinco pessoas. Limites **(sugestão)**: faixa 46, fala 80. Não repetir a mesma fala enquanto houver outra.

| Copa | Faixa |
|---|---|
| National | {club} ergue a copa! |
| State | {club} ergue a jarra! |

#### National
- PRESI: Ela vai dormir na minha vaga. O Ventania que pare do lado.
- CIDA: Bonita. Agora tira da mesa, que eu vou servir.
- JUCA: Eu disse que dava! Está no pano, embaixo de outras cinco faixas!
- BIA: Eu estou na última fila, e ela brilha até aqui.
- ZE: Engraxei a taça também, chefe. Estava com cara de quem andou muito.

#### State
- PREFEITO: Declaro inaugurada a jarra! Segurem pela alça. O bico é do suco.
- CIDA: Já enchi. Quem erguer, ergue devagar.
- PRESI: É uma jarra. Mas é a minha jarra. Do clube, eu quis dizer.
- JUCA: Meu cunhado vem almoçar. Vai beber dela, e vai ser calado!
- TIAO: Ela pinga um pouquinho, chefe. Sorri para a foto e não olha o sapato.

### Apresentação e despedida
O contrato de E05 não pede variante nova. `State.Goal` não muda com as copas, e as seis despedidas continuam valendo.
