# Teste aberto

summary: roteiro de E08, com lista de entrada, quem testa, o que observar, perguntas, o que se mede sem coletar dados, recado para quem testa e quando parar

Números **(sugestão)**. O que a página faz: `technical/web.md`.

## O que queremos saber
1. Quem nunca viu o jogo chega ao fim da primeira partida sem ajuda?
2. Dá vontade de jogar o dia seguinte da carreira?
3. Dá para jogar no celular, ou só para olhar?
4. Os números da carreira estão justos?

## Decisões do responsável
Nada abaixo acontece sem o sim dele, um por vez:

- [ ] Pôr a página no ar, e em qual endereço fixo
- [ ] Fazer uma versão pública (release)
- [ ] Quem é convidado, e por onde
- [ ] Para onde as pessoas mandam o arquivo do relato
- [ ] Corrigir e publicar de novo durante o teste

## Lista de entrada
Só se pede a decisão de publicar com tudo marcado.

**O jogo**
- [ ] E07 fechada, ou o que ficar de fora dito no recado
- [ ] Uma carreira de 3 temporadas jogada no navegador, sem erro
- [ ] `MinFormat` conferido, save guardado em `Tests/EditMode/Saves/`, ordem dos campos congelada (`technical/career.md`)
- [ ] "Contar um problema", levar e trazer o save e as janelas de erro vistos no navegador

**A página**
- [ ] `offline.mjs` e `phone.mjs` passam no pacote que vai ao ar
- [ ] Menu em até 20 s a 20 Mbps, medido no Chrome, Firefox e Safari de computador
- [ ] Atualizar de uma versão para outra com save, no endereço de teste
- [ ] Pacote `--no-offline` guardado, pronto para emergência

**Aparelhos de verdade,** 15 minutos cada
- [ ] Um Android de preço médio: instalar, modo avião, fechar, abrir, jogar uma partida
- [ ] Um iPhone: o mesmo, mais o vídeo de abertura sem rede, o som e o save depois de instalar
- [ ] Escrever o nome do técnico nos dois
- [ ] Uma ligação no meio da partida: o som volta

**O recado**
- [ ] Texto abaixo lido por quem não escreveu, e o endereço do relato preenchido

## Quem testa
| Grupo | Quantos | Como |
|---|---|---|
| Observados | 5, que nunca viram o jogo; 2 no celular | Alguém ao lado, calado, 30 minutos |
| Sozinhos | 10 ou mais | Recebem o recado e jogam quando quiserem, por 7 dias |

Menor de idade só com quem cuida dele por perto.

## Observar
Quem observa não ajuda nem explica. Só fala: "O que você está tentando fazer?" Anota a hora e a tela de cada um destes:

| Momento | Meta |
|---|---|
| Chegou ao menu | 20 s |
| Começou a primeira partida | 3 min |
| Terminou a primeira partida sem ajuda | 4 de 5 pessoas |
| Respondeu à primeira decisão | 10 min |
| Parou mais de 10 s sem saber o que fazer | Anotar a tela |
| Errou o toque duas vezes no mesmo lugar | Anotar a tela e o botão |
| Riu, ou leu em voz alta | Anotar o texto |

## Perguntas
Seis, depois de jogar. Curtas, e nenhuma sugere a resposta.

1. Conte o que você faz nesse jogo, como contaria a um amigo.
2. Em que hora você não sabia o que fazer?
3. Teve alguma decisão difícil? Qual?
4. O que você leu e lembra agora?
5. Onde você parou, e por quê?
6. Se pudesse mudar uma coisa só, qual seria?

Para quem jogou no celular, mais duas: "O que foi difícil de ler ou de tocar?" e "Ouviu o som? O aparelho estava no silencioso?" Para quem acabou a temporada, mais uma: "O resultado foi justo? Por quê?"

Não perguntar "você gostou?": a resposta é sim, e não ajuda.

## O que se mede sem coletar dados
O jogo **não envia nada.** Não há conta, endereço de coleta nem aviso escondido. Os números ficam no aparelho e vão dentro do arquivo do relato, se a pessoa mandar.

| Número | Responde |
|---|---|
| Segundos até o menu, até a primeira partida e até o fim dela | Começa rápido? |
| Partidas e temporadas jogadas, vezes que abriu, vezes sem rede | Voltou? |
| Última tela aberta | Onde parou |
| Erros e saves que falharam | Está firme? |

O save vai junto: dele saem posição, decisões e dinheiro. **A tela do relato diz tudo o que o arquivo leva,** inclusive o nome de técnico que a pessoa escreveu. Arquivo recebido não vai para o repositório: fica com o responsável, e se apaga no fim do teste.

Quantas pessoas abriram e não escreveram, não se sabe. É o preço, e está certo assim.

## Recado para quem testa
> Estou fazendo um jogo de técnico de futebol e preciso de gente que jogue sem dó. Abre no navegador, no computador ou no celular deitado. Na primeira vez baixa uns 35 MB: melhor no wi-fi. Depois funciona até sem internet.
>
> No iPhone, antes de começar: Compartilhar, e Adicionar à Tela de Início. Se instalar depois, o save não vai junto sozinho.
>
> Jogue o quanto quiser. Travou, confundiu ou irritou? Configurações, "Contar um problema". O jogo não envia nada: ele faz um arquivo, e você manda para [lugar a definir]. O arquivo leva o que você escrever, a versão, os números da sua partida e o seu save.
>
> Não precisa ser gentil. O Ventania aguenta.

## Depois
1. Juntar por tela, e não por pessoa. Três pessoas no mesmo lugar: é problema. Uma só: é anotação.
2. As três maiores reclamações viram conserto ou tarefa com dono.
3. Números da carreira mudam só com o save na mão e o simulador de `tools/dotnet/Balance` confirmando.

**Parar na hora,** e publicar a saída de emergência se for a página: alguém perdeu save; o jogo não abre em um navegador inteiro; o relato mostra algo que não devia estar lá.

**Acaba** em 7 dias, ou com 10 pessoas de fora e 5 temporadas terminadas.

## Fora de E08
Conta, placar na internet, coleta automática, loja de celular, arranjo próprio das telas para celular.
