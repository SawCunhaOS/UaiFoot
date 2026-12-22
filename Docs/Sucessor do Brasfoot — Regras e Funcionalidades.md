# Sucessor do Brasfoot — Regras e Funcionalidades

Nov 29, 2026 · @Samuel Gonçalves Cunha

## Visão geral e pilares

Prancheta (codinome provisório) é um manager de futebol leve e rápido, no espírito do Brasfoot, com interface moderna e um mundo que vive sozinho: clubes da IA negociam, contratam e demitem enquanto o tempo passa. Core em Rust, interface em Tauri + React, Windows e Linux, código no GitHub sem distribuição de dados reais.

- **Rápido:** uma temporada inteira joga-se em minutos; nenhuma tela exige mais de 2 cliques para avançar.
- **Vivo:** o mundo gera notícias, rumores e transferências o tempo todo, não só as do jogador.
- **Aleatório e justo:** depois do primeiro dia, tudo é sorteado a partir de uma seed, com peso para reputação e orçamento, mas sempre com espaço para zebras.
- **Editável:** dados em packs abertos, com editor, para a comunidade criar ligas e elencos.
- **Infinito:** aposentadorias e regens mantêm o mundo saudável por dezenas de temporadas.

## Mundo, dados e aleatoriedade

O pack de dados é só a foto do início da temporada; a partir do primeiro dia, o mundo segue o próprio caminho.

| Vem do pack (fixo) | O jogo gera (aleatório por seed) |
| --- | --- |
| Países, clubes, divisões | Calendário, ordem das rodadas, sorteios de copa |
| Formato de cada competição | Resultados de todas as partidas |
| Elencos, idades, posições | Evolução, lesões, aposentadorias, regens |
| Contratos e valores iniciais | Transferências e renovações da IA |
| Finanças e reputação iniciais | Crises, trocas de técnico, mudanças de reputação |

**Regras**

- Cada save guarda uma seed mestre; cada partida usa uma seed derivada (seed do save + ID da partida), para o resultado não depender da ordem das threads.
- "Novo jogo com a mesma seed" reproduz o mundo exatamente, útil para bugs e desafios.
- Aleatório com peso: reputação, orçamento e qualidade do elenco puxam as probabilidades, sem eliminar zebras.
- Um pack novo (ex.: temporada 2027) vale só para novos jogos; saves antigos continuam no mundo deles. Mudanças de regulamento já anunciadas entram no pack; depois do último formato conhecido, cada competição repete esse formato todo ano.
- Packs gerados por um `data-builder` offline (openfootball, Wikidata, transfermarkt-datasets) ficam fora do Git; o repositório só traz um pack fictício de exemplo.

## Partidas

Cada partida é uma máquina de estados que avança minuto a minuto; todas as partidas de uma rodada avançam juntas, em paralelo.

**Simulação**

- 90 ticks + acréscimos sorteados (1–6 min por tempo); prorrogação e pênaltis em mata-mata.
- A cada tick: posse disputada por meio-campo, chance criada por ataque vs defesa, finalização vs goleiro.
- Força efetiva do time = atributos dos titulares × encaixe tático × moral × condição física × fator casa.
- Eventos: gol, assistência, cartão amarelo/vermelho, lesão, pênalti, gol contra, defesa difícil.
- Calibragem alvo: média de 2,8 a 3,3 gols por jogo, acima do futebol real de propósito; mandante vence cerca de 45% das vezes.

**Zebras e aleatoriedade**

A força do time define a probabilidade, nunca o resultado: qualquer clube pode perder para qualquer outro, e cada partida é sorteada de novo.

- **Cada lance é sorteado:** posse, chance, finalização e defesa usam um sorteio próprio, ponderado pelos atributos.
- **Fatores do dia, sorteados por partida:** jogador inspirado ou apagado (atributos variam até ±10%), dia do goleiro, bola na trave, desvio, erro de arbitragem (pênalti, cartão).
- **O que aumenta a chance de zebra:** favorito poupando titulares, cansaço por sequência de jogos, gramado ruim, viagem longa, jogo único de mata-mata e excesso de confiança do grande.
- **"Jogo da vida":** o time pequeno ganha bônus de moral contra grandes, maior em Copa do Brasil e clássicos regionais.
- **Sem roteiro:** não há resultado garantido, limitador nem ajuste para equilibrar campeonatos; o que acontece é só o que os sorteios deram.
- **Calibragem alvo:** quando a diferença de força é grande, o favorito vence cerca de 55% a 60%, empata cerca de 20% e perde de 20% a 25%; o jogo é de propósito mais caótico que o futebol real.
- **Teste estatístico:** 10 mil partidas de favorito contra azarão devem ficar nessa faixa.
- **Reproduzível:** o sorteio usa a seed da partida; o mesmo save repete o mesmo jogo, mas um novo jogo, com outra seed, dá resultados diferentes.

**Regras de jogo**

- 5 substituições em até 3 paradas (mais 1 na prorrogação).
- 2 amarelos = vermelho; suspensão automática por vermelho e por acúmulo de 3 amarelos.
- Expulso não é substituído; time com menos de 7 em campo perde por W.O.

**Arbitragem e VAR**

O árbitro segue as Leis do Jogo 2026/27 da IFAB, em vigor desde 1º de julho de 2026, e pode errar; o VAR corrige parte dos erros ([FIFA](https://inside.fifa.com/refereeing/media-releases/ifab-introduces-further-measures-improve-match-flow-player-behaviour)).

- **Árbitro como entidade:** cada árbitro tem precisão, rigor com cartões e condicionamento, é escalado por competição e recebe nota. A precisão define a chance de erro em cada lance.
- **Goleiro:** segurar a bola por tempo demais dá escanteio ao adversário (limite configurável no pack, padrão de 8 segundos).
- **Lateral e tiro de meta:** se forem retardados, começa uma contagem de 5 segundos; ao fim, o lateral passa ao adversário e o tiro de meta vira escanteio.
- **Atendimento:** jogador atendido em campo, ou cuja lesão parou o jogo, sai e fica 1 minuto fora depois do reinício.
- **Substituição:** o substituído tem 10 segundos para sair; se demorar, o substituto só entra na primeira paralisação depois de 1 minuto.
- **Bola ao chão:** vai para o time que teria a posse.
- **Vantagem:** se o árbitro der vantagem numa chance clara de gol e sair o gol, o infrator não leva cartão.
- **Amistosos de seleção:** até 8 substituições, ou até 11 com acordo entre os times.
- **Comissão técnica:** o técnico pode levar amarelo e vermelho; expulso, o auxiliar comanda e o técnico cumpre suspensão.

**Protocolo do VAR**

- Revisa só erro claro e óbvio ou lance grave não visto em: gol (incluindo impedimento e falta no início da jogada), pênalti, vermelho direto e identidade errada.
- Novidades de 2026/27: segundo amarelo claramente errado, identidade errada do jogador punido e, como opção da competição, escanteio claramente errado.
- Fluxo: checagem silenciosa em todo lance revisável; decisão factual (impedimento, bola fora) corrigida direto pelo VAR; decisão subjetiva gera revisão do árbitro no monitor.
- Impedimento semiautomático no Brasileirão a partir de 2026 ([Flashscore](https://www.flashscore.com.br/noticias/futebol-brasileirao-betano-guia-do-brasileirao-2026-veja-tabela-favoritos-regulamento-e-onde-assistir/GlOpeEjo/)).
- O tempo gasto na checagem entra nos acréscimos; a narração mostra "VAR em análise" e o resultado.
- VAR e impedimento semiautomático ficam ativos por padrão em todas as competições; o pack pode desligá-los por competição, e sem VAR os erros do árbitro ficam como estão.
- As regras ficam em dados, para atualizar quando a IFAB publicar as Leis de cada nova temporada.

**Substituições**

- Até 5 substituições por jogo em competições oficiais. Em amistosos o limite é configurável.
- No máximo 3 paradas para substituir durante o jogo. Várias trocas na mesma parada contam como uma; trocas no intervalo não contam.
- Na prorrogação: +1 substituição e +1 parada.
- Quem saiu não volta. Suspensos, lesionados e não inscritos não entram.
- O substituído sai pela linha mais próxima em até 10 segundos (IFAB 2026/27).
- Lesão sem trocas disponíveis deixa o time com 10.
- O jogo pausa sozinho no intervalo e em toda lesão que exige troca, e a tela mostra o contador de trocas e paradas.

**Notas da partida (estrelas)**

Toda partida dá a cada jogador uma nota de 0,5 a 10, em meias estrelas, calculada a partir dos lances. A tela de fim de jogo mostra o cálculo de cada nota.

| Item | Pontos |
| --- | --- |
| Base | 5,5, com +0,5 a cada 5 pontos de força acima de 72 (−0,5 a cada 5 abaixo) |
| Gol / assistência / sofreu pênalti | +1,5 / +1,0 / +0,5 |
| Finalização no alvo, desarme, corte | +0,25 cada |
| Passe que organiza a jogada, cruzamento, falta sofrida | +0,1 cada |
| Defesa do goleiro | +0,5 |
| Gol sofrido | goleiro −0,5; defensores −0,25 |
| Pênalti perdido / falta cometida | −1,0 / −0,1 |
| Cartão amarelo / expulsão / gol contra | −0,5 / −2,0 / −1,5 |
| Resultado | vitória +0,5 e derrota −0,5 para todos que jogaram |
| Cansaço | terminar com menos de 40% de condição: −0,5 |

Quem jogou menos de 15 minutos sem participar de nenhum lance fica sem nota (s/n).

**Bonificação pelas estrelas**

- Nota 8 ou mais: a moral sobe um nível e o jogador entra na seleção da rodada.
- Craque do jogo (maior nota): a moral sobe e ele recebe o dobro do bicho.
- Nota 4 ou menos: a moral cai.
- A média da temporada (mínimo de 10 jogos) define o craque e a seleção do campeonato, pesa no valor de mercado e nas convocações.
- Jogadores de até 23 anos com média 7 ou mais evoluem mais rápido.

**Escudo e uniformes**

Cada clube tem escudo e dois uniformes, gerados pelo pack a partir das cores do clube. O escudo aparece no placar da partida, nos outros jogos da rodada, nas tabelas e nas fichas; no campo, os jogadores aparecem com a camisa do clube e o número.

**Rodada ao vivo**

- Tela com todos os jogos da rodada e placares mudando juntos, com narração em texto do jogo do jogador.
- Velocidade ajustável e botão "pular para o resultado": o motor calcula tudo e a UI só reproduz os eventos.
- Intervenções no intervalo e em pausas: substituição, tática e postura (atacar, segurar, equilibrar).

## Competições: foco no futebol brasileiro

O MVP traz todas as competições nacionais do Brasil com os regulamentos de 2026 e as mudanças já anunciadas para 2027, ano-base do pack inicial: Séries A a D, Copa do Brasil, as três copas regionais, a Supercopa Rei e os 27 estaduais. Continentais e seleções ficam para fases seguintes.

### Brasileirão Série A

- 20 clubes em turno e returno, 38 rodadas; campeão é quem soma mais pontos e os 4 últimos caem ([Flashscore](https://www.flashscore.com.br/noticias/futebol-brasileirao-betano-guia-do-brasileirao-2026-veja-tabela-favoritos-regulamento-e-onde-assistir/GlOpeEjo/)).
- Libertadores: 1º ao 4º na fase de grupos, 5º na fase prévia; os 8 seguintes vão à Sul-Americana.
- Se os finalistas da Copa do Brasil já estiverem no G5, as vagas da copa passam para a tabela (G6, G7…).
- Clube classificado que for rebaixado perde a vaga, repassada pela tabela.
- Desempate, em ordem: vitórias, saldo, gols pró, confronto direto, menos vermelhos, menos amarelos, sorteio.
- Inscrição: teto de 50 atletas; quem troca de clube dentro da Série A só pode ser inscrito com no máximo 12 jogos na competição; até 8 trocas na lista.

### Brasileirão Série B

- 20 clubes, 38 rodadas em pontos corridos; 1º e 2º sobem direto ([Band](https://www.band.com.br/esportes/serie-b-2026-veja-quanto-cada-clube-vai-receber-de-cota-de-tv-202603201612)).
- Playoff de acesso entre 3º e 6º: 3º x 6º e 4º x 5º, em ida e volta, por mais 2 vagas.
- Os 4 últimos caem para a Série C.
- Sem pausa durante a Copa do Mundo ([Bahia Notícias](https://www.bahianoticias.com.br/esportes/noticia/77999-playoffs-da-serie-b-2026-como-funciona-a-nova-disputa-pelo-acesso)).

### Brasileirão Série C

- 1ª fase: 20 clubes em turno único (19 rodadas); os 8 melhores avançam e os 2 últimos caem ([Band](https://www.band.com.br/nacional/brasil/ponte-preta-e-guarani-entenda-os-regulamentos-das-series-b-e-c-de-2026)).
- 2ª fase: 2 quadrangulares de 4; os 2 primeiros de cada grupo sobem para a Série B.
- Final: os líderes dos quadrangulares decidem o título em ida e volta; pontuação zerada a cada fase.
- Campeão vai à 3ª fase da Copa do Brasil do ano seguinte ([CBF](https://www.cbf.com.br/futebol-brasileiro/noticias/jogos-selecao-futsal/a/cbf-publica-documentos-tecnicos-da-serie-c-de-2026)).
- Transição: 24 clubes em 2027 e 28 a partir de 2028, em 2 grupos de 14 com 6 rebaixados ([CBF](https://www.cbf.com.br/futebol-brasileiro/noticias/campeonato-brasileiro-serie-c/a/titulo-do-maringa-encerra-ultima-serie-c-com-20-clubes)). O jogo deve aplicar essa expansão nas temporadas simuladas.

### Brasileirão Série D

- 1ª fase: 96 clubes em 16 grupos regionalizados de 6; os 4 melhores de cada grupo avançam ([Diário de Pernambuco](https://www.diariodepernambuco.com.br/esportes-dp/nacional/2026/02/11708582-serie-d-de-2026-confira-o-formato-times-classificados-e-datas-base-da-competicao.html)).
- Grupos com no máximo 3 clubes do mesmo estado ([Band](https://www.band.com.br/esportes/cbf-divulga-grupos-da-serie-d-que-tera-novo-regulamento-veja-como-ficou-202603061948)).
- Mata-mata: 2ª fase (32 confrontos), 3ª fase, oitavas e quartas em ida e volta; os 32 da 3ª fase ficam na Série D do ano seguinte.
- Acesso: 6 vagas — os 4 semifinalistas sobem, e os 4 eliminados nas quartas jogam playoffs por mais 2 ([Jornal de Brasília](https://jornaldebrasilia.com.br/torcida/grupos-definidos-e-mudanca-no-formato-veja-como-sera-a-serie-d-de-2026/)).
- Campeão vai à 3ª fase da Copa do Brasil do ano seguinte.
- Entrada: rebaixados da Série C, vagas dos estaduais e copas, remanescentes da Série D e Ranking CBF.

### Copa do Brasil

126 clubes em 9 fases eliminatórias; a Série A só entra na 5ª fase ([Lance](https://www.lance.com.br/futebol-nacional/copa-do-brasil-2026-confira-classificados-formato-e-quando-estreiam-os-times.html), [Trivela](https://trivela.com.br/brasil/mudancas-copa-do-brasil-2026-final-unica/)).

| Fase | Clubes | Quem entra | Formato |
| --- | --- | --- | --- |
| 1ª | 28 | Os 28 piores do Ranking CBF | Jogo único |
| 2ª | 88 | 74 ranqueados + 14 da 1ª fase | Jogo único |
| 3ª | 48 | 44 da 2ª fase + campeões da Série C, Série D, Copa Verde e Copa do Nordeste | Jogo único |
| 4ª | 24 | Classificados da 3ª fase | Jogo único |
| 5ª | 32 | 12 da 4ª fase + 20 da Série A | Ida e volta |
| Oitavas | 16 | Classificados | Ida e volta |
| Quartas | 8 | Classificados | Ida e volta |
| Semifinal | 4 | Classificados | Ida e volta |
| Final | 2 | Classificados | Jogo único em sede neutra |

**Regras da Copa do Brasil**

- Mando de campo definido por sorteio nas fases de jogo único ([Goal](https://www.goal.com/br/listas/premiacao-copa-brasil-2026-quanto-campeao-ganha/blt1791850d004f9350)).
- Empate no jogo único ou no agregado vai direto para os pênaltis, sem gol fora ([Band](https://www.band.com.br/esportes/confrontos-oitavas-de-final-copa-do-brasil-2026-202605261118)).
- Sorteio das oitavas em pote único, sem restrição de cruzamentos.
- Final em sede neutra escolhida antes pela CBF (2026: Mané Garrincha, em Brasília).
- Campeão vai à fase de grupos da Libertadores e à Supercopa; vice vai à fase prévia ([Band](https://www.band.com.br/esportes/futebol/copa-do-brasil/final-da-copa-do-brasil-data-local-e-regulamento-para-gremio-x-palmeiras)).
- Premiação por fase crescente, cerca de R$ 500 mi no total e R$ 78 mi ao campeão ([Agora RN](https://agorarn.com.br/ultimas/copa-do-brasil-define-jogos-das-oitavas-de-final/)).

**Como o jogo aplica**

- O pack traz a pontuação oficial do Ranking CBF mais recente (2027 no pack inicial), recalculada ao fim de cada temporada simulada com a mesma fórmula da CBF (metodologia oficial a levantar).
- As vagas da 3ª fase vêm dos campeões simulados da Série C, Série D, Copa Verde e Copa do Nordeste; a partir de 2027 entra também o campeão da Copa Sul-Sudeste, com a copa subindo para 128 clubes.
- Jogos da Copa do Brasil no meio da semana afetam a condição física e forçam rodízio de elenco.
- Regras de desempate, vagas e formato ficam no pack, para atualizar quando a CBF mudar o regulamento.

### Copas regionais

As três copas rodam de 25 de março a 7 de junho, com até 10 datas, e não aceitam clubes em torneios da Conmebol ([Revista Oeste](https://www.revistaoeste.com/brasil/cbf-anuncia-novo-calendario-do-futebol-brasileiro/)). Cada campeão vai à 3ª fase da Copa do Brasil do ano seguinte. No MVP, clubes classificados para torneios da Conmebol ficam com essas datas vazias.

| Copa | Clubes | Formato |
| --- | --- | --- |
| Copa do Nordeste | 20 | 4 grupos de 5 com jogos cruzados (A x B, C x D) em turno único; 2 por grupo nas quartas em jogo único; semifinal e final em ida e volta, volta na casa da melhor campanha |
| Copa Verde | 24 | Conferências Copa Norte e Copa Centro-Oeste (com o Espírito Santo); os campeões das duas decidem o título |
| Copa Sul-Sudeste | 12 | 2 grupos de 6, cada clube joga contra o outro grupo em turno único; 2 por grupo nas semifinais; semifinal e final em ida e volta |

Fontes: [Itatiaia](https://www.itatiaia.com.br/esportes/futebol/futebol-nacional/copa-do-nordeste/copa-do-nordeste-2026-veja-datas-novo-formato-e-participantes/), [NSC Total](https://www.nsctotal.com.br/esportes/sorteio-grupos-copa-do-nordeste-2026), [O Liberal](https://www.oliberal.com/esportes/copa-sul-sudeste-copa-do-nordeste-e-copa-verde-veja-como-vao-funcionar-os-regionais-em-2026-1.1028459), [Flashscore](https://www.flashscore.com.br/noticias/nem-a-data-fifa-para-o-futebol-brasileiro-entenda-as-novas-copas-da-cbf/p2DJ9dSi/).

### Supercopa Rei

- Jogo único que abre a temporada, entre o campeão brasileiro e o campeão da Copa do Brasil, em campo neutro ([Folha PE](https://www.folhape.com.br/esportes/supercopa-rei-sera-decidida-em-brasilia-em-1o-de-fevereiro/459037/)).
- Se o mesmo clube ganhar as duas, o adversário é o vice do Brasileirão.

### Estaduais

- 27 estaduais, de 11 de janeiro a 8 de março, com no máximo 11 datas (o Paulista usa 12) ([O Liberal](https://www.oliberal.com/esportes/amp/brasileirao-junto-com-o-estadual-entenda-como-cbf-planeja-disputa-simultanea-das-competicoes-1.1028472)).
- Cada federação define o formato e a distribuição das vagas na Copa do Brasil ([Soccerway](https://pt.soccerway.com/noticias/futebol-serie-a-betano-brasil-confederacao-brasileira-de-futebol-altera-o-calendario-de-forma-radical/Ai3wS9OH)).
- Os estaduais distribuem vagas na Copa do Brasil, na Série D e nas copas regionais.
- Clubes da Série A jogam o estadual junto com o início do Brasileirão: rodízio de elenco vira decisão importante.
- No jogo: os 27 estaduais entram no pack com o formato real do ano do pack (2027 no pack inicial), levantado antes do MVP.

### Calendário integrado

| Período | Competições |
| --- | --- |
| Janeiro | Supercopa Rei, estaduais, início da Série A (28/01) |
| Fevereiro a março | Estaduais, Série A, fases iniciais da Copa do Brasil; Série B a partir de 21/03 |
| Abril a junho | Séries C e D (a partir de 5/04), copas regionais, 5ª fase da Copa do Brasil |
| Julho a dezembro | Séries A a D até o fim, mata-mata da Copa do Brasil, final em 6/12 |

Datas de 2026 ([O Liberal](https://www.oliberal.com/esportes/amp/cbf-revela-calendario-de-2026-com-brasileirao-em-janeiro-e-nova-copa-sul-sudeste-veja-detalhes-1.1028365)). Em anos de Copa do Mundo, a Série A para; a Série B não.

**Datas e avanço do tempo**

- **Rodada concentrada:** cada rodada ou fase de uma competição acontece inteira numa única data do jogo; competições diferentes ocupam datas diferentes (ex.: Série A no domingo, Copa do Brasil na quarta, Série D no sábado).
- **Rodada ao vivo:** mostra todos os jogos da rodada do técnico, com os placares mudando juntos, como no Brasfoot.
- **Mundo simulado todo dia:** o motor avança dia a dia e simula todas as partidas de todas as competições marcadas em cada data, mesmo sem jogo do técnico.
- **Avançar até o próximo jogo:** o técnico pula direto para a próxima data do seu clube (ou da seleção); os jogos dos outros dias aparecem prontos no feed e nas tabelas.
- **Paradas no caminho:** o avanço para antes da data se surgir um evento que interrompe (proposta pelo titular, ultimato, convite de seleção, pedido de jogador).

## Jogadores

Cada jogador tem atributos de 1 a 99, um potencial oculto e estados que mudam no dia a dia.

| Grupo | Atributos |
| --- | --- |
| Técnicos | Finalização, passe, drible, cruzamento, desarme, cabeceio |
| Físicos | Velocidade, resistência, força |
| Mentais | Posicionamento, decisão, liderança, temperamento |
| Goleiro | Reflexo, posicionamento, saída do gol |
| Estado | Moral, condição física, forma recente, lesão |

**Evolução**

- Curva por idade: sobe até \~27 anos, estabiliza até \~30 e cai depois; variação aleatória por jogador.
- Minutos jogados, nível da liga e estrutura de treino aceleram ou freiam a evolução rumo ao potencial.
- Posição principal e secundárias; jogar fora de posição reduz o rendimento.

**Lesões e moral**

- Risco de lesão cresce com condição física baixa e sequência de jogos; duração de dias a meses.
- Moral sobe com vitórias e titularidade e cai com banco, salário atrasado ou proposta recusada.

**Ciclo de vida**

- Aposentadoria provável a partir dos 33 anos, mais cedo com queda de rendimento.
- Regens: cada clube recebe jovens da base todo ano, em quantidade e qualidade proporcionais à estrutura de base.
- Nomes de regens gerados por listas de nome e sobrenome por nacionalidade.

## Táticas e escalação

Tática simples de configurar, mas que pesa no resultado: a ideia é profundidade sem virar planilha.

- **Formações:** 4-4-2, 4-3-3, 4-2-3-1, 3-5-2, 5-3-2, 4-5-1 e variações.
- **Postura:** retranca, defensiva, equilibrada, ofensiva, tudo ao ataque.
- **Estilo:** marcação (alta/média/baixa), toque curto ou bola longa, contra-ataque.
- **Funções-chave:** capitão, batedor de pênalti, de falta e de escanteio.
- **Encaixe:** formação contra formação dá bônus ou ônus pequeno (ex.: 3 zagueiros contra 2 atacantes).
- **Escalação automática:** botão que monta o melhor time pela condição atual, para quem quer jogar rápido.
- **Rodízio:** sugestão de poupar quem está com condição física abaixo de 70%.

**Posições em campo**

O jogador é sempre o técnico: escolhe a formação, mas também posiciona cada atleta no campo.

- Campo dividido numa grade (ex.: 5 faixas na largura × 6 na profundidade); cada titular ocupa uma célula, arrastando e soltando.
- A célula define a posição real: lateral avançado vira ala, volante recuado vira terceiro zagueiro.
- Posições: GOL, ZAG, LD, LE, ALA, VOL, MC, MEI, PD, PE, SA, CA.
- Cada jogador tem nota de familiaridade por posição (natural, adaptado, improvisado), com perda de 0%, \~10% e \~25% no rendimento.
- Função por jogador além da posição: ex. zagueiro construtor, volante marcador, meia armador, centroavante pivô.
- Instruções individuais: subir ao ataque, ficar na defesa, marcar um adversário específico.
- Posicionamentos diferentes com e sem a bola são fase seguinte, fora do MVP.

## Mercado e contratos

O mercado é o coração do "mundo vivo": os clubes da IA negociam entre si o tempo todo, e o jogador é só mais um participante.

**Janelas e regras**

- Duas janelas por ano (início de temporada e meio do ano); fora delas, só jogadores sem contrato.
- Pré-contrato liberado nos últimos 6 meses de contrato.
- Limite de inscritos por competição e de estrangeiros por clube, configurável no pack.

**Tipos de negociação**

- Compra definitiva, empréstimo (com ou sem opção de compra), troca e jogador livre.
- Percentual de revenda e parcelamento do valor.

**Negociação interativa**

1. Proposta ao clube: valor, parcelas, bônus.
2. Resposta com prazo: aceita, recusa ou contraproposta.
3. Proposta ao jogador e ao empresário: salário, duração, luvas, multa rescisória.
4. O empresário tem personalidade (ganancioso, leal, apressado) que muda a negociação.

**Contratos**

- Campos: salário, duração, multa rescisória, bônus por gol/jogo/título, cláusula de aumento.
- Alertas automáticos 12 e 6 meses antes do fim do contrato.
- Jogador insatisfeito pode pedir para sair ou forçar a venda.

**IA dos clubes**

- Cada clube avalia carências por posição, idade do elenco e orçamento, e faz propostas.
- Rumores são gerados antes de parte das negociações e podem não se confirmar.

## Finanças, patrocínio e estádio

O caixa é a principal restrição do jogador: gastar demais leva a salários atrasados, moral baixa e demissão.

| Receitas | Despesas |
| --- | --- |
| Bilheteria (público × preço do ingresso) | Folha salarial |
| Direitos de TV por divisão e posição | Compras e luvas |
| Patrocínio, renovado por reputação | Manutenção de estádio e CT |
| Premiação de competições | Juros de dívida |
| Venda de jogadores | Obras de estrutura |

**Regras**

- Orçamento de transferências e teto salarial definidos pela diretoria a cada temporada.
- Preço do ingresso ajustável; público depende de preço, fase do time, rival e capacidade.
- Estrutura evolutiva: estádio, CT e categoria de base, com obras que levam meses.
- Saldo negativo prolongado gera atraso salarial, venda forçada e, no limite, transfer ban.
- Relatório financeiro mensal com histórico. Valores: dados públicos (balanços, cotas de TV e premiações divulgadas) onde houver, e estimativa por divisão no resto.

### Patrocinadores

Cada contrato de patrocínio informa ao técnico o valor fixo e os bônus por meta, para que as metas pesem nas decisões da temporada.

| Cota | Pagamento fixo | Bônus típicos |
| --- | --- | --- |
| Master (camisa) | Mensal, o maior valor | Título, vaga na Libertadores, não cair |
| Material esportivo | Anual + percentual de vendas | Fase da Copa do Brasil, título |
| Secundárias (manga, costas, calção) | Mensal | Posição final na tabela |
| Naming rights do estádio | Anual, contrato longo | Público médio acima de uma meta |

- Propostas chegam por reputação, divisão e campanha; o jogador aceita, recusa ou negocia valor e duração.
- Tela de patrocínio mostra, por contrato: valor fixo, bônus de cada meta, quanto já foi pago e quanto falta conquistar.
- Metas aparecem no painel inicial (ex.: "terminar no G5 rende bônus de R$ 4 mi").
- Multa por rescisão antecipada e cláusula de saída automática em caso de rebaixamento.

### Estádio

O técnico também administra o estádio, como no Brasfoot, mas com mais controle.

- **Capacidade por setor:** arquibancada, cadeiras, camarotes e visitante, cada um com preço próprio.
- **Preço do ingresso:** por setor e por competição (ex.: mais caro em clássico e mata-mata); sócio-torcedor com desconto e público garantido.
- **Obras:** ampliação de setores, cobertura, gramado, iluminação, camarotes; cada obra tem custo, prazo em meses e pode reduzir a capacidade durante a execução.
- **Gramado:** qualidade cai com jogos seguidos e chuva; gramado ruim aumenta lesões e reduz o rendimento técnico.
- **Manutenção:** custo mensal proporcional ao tamanho; sem manutenção, o estádio perde qualidade e público.
- **Fator casa:** cresce com público e lotação, dando bônus de força na partida.
- **Exigências:** capacidade mínima e iluminação para jogos da Série A e de mata-mata; sem elas, o clube joga em estádio emprestado e perde parte da renda.
- **Aluguel:** estádio pode ser alugado para outros clubes e eventos fora de datas de jogo.

## Carreira do técnico

O jogador é um técnico com ficha, atributos, avaliação, ranking e contrato. Começa sem clube e escolhe entre as propostas que a ficha atrair.

### Ficha inicial

Ao criar o jogo, o jogador preenche a ficha do técnico; dela sai a reputação inicial, que define quais clubes se interessam.

- **Dados:** nome, idade, nacionalidade e estado natal (dá bônus de reputação com clubes da região).
- **Passado como atleta:** nenhum, amador, Série D/C, Série B, Série A ou seleção, com a posição em que jogava.
- **Formação:** licença CBF C, B, A ou Pro; licenças mais altas liberam clubes maiores.
- **Estilo:** ofensivo, equilibrado, defensivo, posse ou contra-ataque, e formação preferida.
- **Atributos:** 30 pontos para distribuir entre os atributos do técnico (tabela abaixo).
- **Pretensão:** salário mínimo, ambição (projeto longo ou resultado rápido) e preferência de região.
- **Apresentação:** texto livre que os clubes "leem"; é só exibido nas propostas, sem efeito na simulação.
- **Seleção:** o jogador escolhe na ficha a seleção que quer treinar (opcional) como objetivo de carreira; ele não começa nela, precisa ser convidado.
- **Reputação inicial:** soma de passado, licença e atributos; quem não tem passado começa com propostas da Série D e de estaduais.

### Atributos do técnico

| Atributo | Efeito no jogo |
| --- | --- |
| Tática | Bônus de encaixe da formação e das funções |
| Leitura de jogo | Eficácia de substituições e mudanças no intervalo |
| Motivação | Moral do elenco e reação após derrotas |
| Gestão de elenco | Satisfação dos reservas e menos conflitos |
| Desenvolvimento | Evolução de jovens e da base |
| Negociação | Valores em transferências, contratos e no próprio salário |

Os atributos sobem com experiência (jogos, títulos) e com cursos de licença, que levam meses e têm custo.

### Propostas iniciais

1. A ficha gera a reputação inicial.
2. Clubes sem técnico e com reputação compatível avaliam a ficha: reputação, estilo contra o perfil do clube, salário pedido contra o orçamento, e a região.
3. O jogador recebe de 3 a 5 propostas; cada uma mostra clube, divisão, meta da diretoria, salário, duração, multa, bônus e orçamento de transferências.
4. O jogador escolhe o clube final entre as propostas: pode aceitar, negociar (salário, duração, orçamento) ou recusar; recusar todas faz o tempo passar até a próxima leva de propostas.
5. Um modo livre opcional permite escolher qualquer clube, sem avaliação.

### Clube e seleção ao mesmo tempo

A seleção chega por convite: quando a seleção escolhida na ficha (ou outra) convida o técnico e ele aceita, passa a comandar clube e seleção ao mesmo tempo, com dois contratos independentes.

**Como chega o convite**

- A seleção procura técnico quando o cargo vaga: demissão, fim de ciclo de Copa ou saída do técnico atual.
- Avalia os técnicos do ranking e exige reputação mínima proporcional à força dela: o Brasil só chama o topo do ranking; seleções menores aceitam menos.
- Prefere técnicos do próprio país, mas pode convidar estrangeiros.
- Outras seleções também podem convidar; aceitar uma seleção menor ajuda a ganhar reputação rumo à seleção-alvo.
- O painel mostra o progresso: reputação atual, a exigida pela seleção-alvo e se o cargo está ocupado.
- Recusar um convite reduz a chance de novo convite daquela seleção por um período.

**Com clube e seleção ao mesmo tempo**

- **Contratos:** salários somados; metas, avaliação e confiança separadas (diretoria do clube e federação).
- **Demissão independente:** perder a seleção não encerra o contrato com o clube, e vice-versa, mas as duas afetam a reputação e o ranking.
- **Convocação:** em cada janela FIFA o técnico convoca a lista; convocados desfalcam os clubes deles durante a janela.
- **Conflito de agenda:** se o clube jogar durante um compromisso da seleção, o auxiliar técnico comanda o clube, com o atributo dele no lugar do técnico.
- **Convocar do próprio clube:** desfalca o clube e gera reação na confiança da diretoria e da torcida.
- **Exclusividade:** alguns clubes exigem cláusula de exclusividade, recusam técnico de seleção ou oferecem salário menor; isso aparece nas propostas.
- **Competições da seleção:** amistosos, Eliminatórias, torneio continental e Copa do Mundo, simulados com o mesmo motor de partida.
- **Dados:** jogadores que atuam fora do Brasil são gerados pelo jogo, com nomes fictícios por nacionalidade e nível proporcional à força de cada seleção; eles evoluem, se aposentam e têm regens como os demais, sem simular as ligas de fora. Vale também para os brasileiros que jogam no exterior.

### Avaliação

- Nota de 0 a 10 por partida e média por temporada, comparando o resultado com o esperado pela força dos elencos.
- A nota da temporada pesa: cumprimento da meta da diretoria, resultados contra a expectativa, finanças e evolução de jovens.
- Confiança da diretoria e da torcida em barras separadas; a torcida reage a clássicos e sequências.
- Relatório de fim de temporada com nota, comentários da diretoria e a meta do ano seguinte.

### Diretoria, torcida e demissão

A demissão sai da confiança da diretoria, e a torcida pressiona essa confiança; as duas vão de 0 a 100.

| Fator | Diretoria | Torcida |
| --- | --- | --- |
| Resultados contra a meta | Peso alto | Peso médio |
| Sequência recente e clássicos | Peso médio | Peso alto |
| Finanças e orçamento respeitado | Peso alto | — |
| Relação com o elenco | Peso médio | Peso baixo |
| Estilo de jogo e ídolos escalados | Peso baixo | Peso alto |
| Preço do ingresso | — | Peso médio |

- **Perfil da diretoria:** paciente, exigente ou política; define a velocidade com que a confiança cai.
- **Pressão da torcida:** abaixo de 30, a torcida protesta, o público cai e a confiança da diretoria perde pontos toda semana.
- **Crédito:** título ou acesso recente dá margem extra; as primeiras 6 rodadas de contrato são protegidas, salvo goleadas em sequência.

**Processo de demissão**

1. **Alerta** (diretoria abaixo de 50): reunião, notícia no feed e meta de curto prazo (ex.: 4 pontos nos próximos 3 jogos).
2. **Ultimato** (abaixo de 30): "os próximos 2 jogos decidem"; o feed noticia sondagens a outros técnicos.
3. **Demissão** (ultimato não cumprido, ou abaixo de 15 já avisado e sem jogo marcado; abaixo de 15 sem ultimato, o usuário recebe o ultimato antes e o técnico da IA cai na hora): o técnico sai, recebe a multa do contrato e volta ao mercado.

### Relação com o elenco

Cada jogador tem uma satisfação com o técnico, de 0 a 100, que muda o rendimento e gera pedidos.

- **O que mexe na satisfação:** minutos jogados contra o status esperado (titular, rodízio, reserva), promessas cumpridas, posição improvisada, resultados e salário comparado aos colegas.
- **Pedidos do jogador:** aumento salarial, renovação, ser negociado ou rescisão (pedido de saída do clube).
- **Gatilhos de pedido:** jogar bem ganhando abaixo da média do elenco, sondagem de outro clube, banco prolongado.
- **Respostas do técnico:** aceitar (custo na folha), negociar uma promessa (ex.: titular em 5 jogos), recusar (satisfação cai) ou colocar à venda.
- **Promessas:** ficam registradas; descumprir derruba a satisfação do jogador e dos amigos dele no elenco.
- **Líderes:** jogadores com liderança alta espalham a insatisfação ou a seguram.
- **Elenco contra o técnico:** satisfação média dos titulares abaixo de 30 derruba a moral do time e leva queixas à diretoria, que perde confiança.
- O atributo **Gestão de elenco** do técnico reduz as quedas de satisfação.

### Ranking de técnicos

- Todos os técnicos, inclusive os da IA, têm pontuação num ranking nacional atualizado a cada mês.
- Pontos por vitórias ponderadas pela força do adversário e pelo peso da competição, títulos, acessos e campanhas acima do esperado.
- As últimas 2 temporadas valem mais que as antigas.
- O ranking define reputação, salário de mercado e quais clubes fazem propostas.
- Prêmios: técnico do mês, técnico do ano e revelação.

### Contrato

- Campos: salário, duração (1 a 4 anos), multa rescisória nos dois sentidos, bônus por meta (título, acesso, vaga continental) e orçamento mínimo de transferências.
- Autonomia negociável: escolha da comissão técnica e poder sobre contratações.
- Renovação proposta pela diretoria quando a nota é boa; o técnico pode pedir aumento.
- Demissão quando a confiança cai abaixo do limite: o técnico recebe a multa e volta ao mercado.
- O técnico pode pedir demissão, pagando a multa, salvo se houver cláusula de saída.

### Troca de clube

- Propostas chegam durante a temporada (clubes que demitiram) e no fim dela.
- Sair no meio da temporada reduz a reputação de fidelidade e pode exigir pagar a multa.
- O clube atual pode negociar a multa com o interessado.
- Os técnicos da IA também são demitidos e trocam de clube; a "dança das cadeiras" aparece no feed.

### Histórico

- Títulos, clubes, aproveitamento, nota média, posição no ranking e recordes ao longo das décadas.
- Outras seleções fazem convites conforme o ranking, e o técnico pode trocar de seleção ao longo da carreira.

## Interface, feed e notificações

A interface moderna se apoia em três peças: um feed do mundo, notificações com prioridade e telas de gestão rápidas.

**Telas principais**

- Painel inicial: próximo jogo, tabela resumida, caixa, confiança da diretoria e últimas notícias.
- Elenco: lista ordenável e filtrável, com atributos, contrato, moral e condição.
- Tática: campo com arrastar e soltar.
- Mercado: busca de jogadores com filtros, lista de observados e negociações em andamento.
- Central de contratos: vencimentos, multas e bônus, com alertas.
- Rodada ao vivo, tabelas e chaves das competições, finanças e histórico.

**Feed do mundo**

- Timeline de notícias: transferências, rumores, demissões de técnico, lesões graves, recordes.
- Ticker no rodapé durante o avanço dos dias e as rodadas.
- Filtro por clube, competição e tipo de notícia.

**Notificações**

- Alta prioridade interrompe o avanço do tempo (proposta por titular, demissão, contrato vencendo).
- Baixa prioridade vai só para o feed.
- O jogador configura o que interrompe e o que não.

**Editor**

- Editor de times, jogadores e competições dentro do app, salvando no formato de pack aberto.

**Navegação**

- Barra lateral fixa: Início, Caixa de entrada, Elenco, Tática, Partidas, Competições, Mercado, Clube (finanças, estádio, patrocínio, diretoria), Seleção (quando houver), Carreira.
- Botão "Avançar" sempre visível no topo, com o próximo compromisso ("Cruzeiro x Bahia, dom 14/03").
- Qualquer nome clicável abre a ficha (jogador, clube, técnico, competição); botão voltar e histórico de navegação.
- Regra dos 2 cliques: toda ação comum (escalar, propor, responder pedido) a no máximo 2 cliques do Início.

**Caixa de entrada**

- Tudo que pede decisão chega aqui: propostas por jogadores, pedidos de aumento e saída, propostas de clubes e seleções ao técnico, avisos da diretoria, renovações.
- Cada item tem ações diretas (aceitar, negociar, recusar) e prazo de resposta visível; item vencido é respondido automaticamente pela regra padrão.
- O feed é para ler; a caixa de entrada é para decidir.

**Tabelas e listas**

- Colunas escolhíveis, ordenação, filtros salvos ("zagueiros até 23 anos, contrato acabando") e lista de observados.
- Comparar 2 ou 3 jogadores lado a lado.
- Busca global (Ctrl+K) por jogador, clube ou competição.

**Novo jogo e primeiros passos**

- Assistente em etapas: pack, ficha do técnico, opções do save, propostas iniciais.
- Tutorial opcional nas primeiras telas e dicas sobre o que cada atributo faz, ao passar o mouse.

**Partida ao vivo**

- Controles de velocidade, pausa, "pular para o resultado" e intervalo com substituições e tática.
- Revisão do VAR aparece como lance destacado, com o tempo de checagem e a decisão final.
- Placar ao vivo dos outros jogos da rodada ao lado do jogo do técnico.

**Atalhos de teclado**

- Espaço avança, Esc volta, Ctrl+K busca, números alternam abas; atalhos listáveis com `?`.

**Estados e confirmações**

- Todo carregamento longo (novo jogo, simular temporada) mostra progresso; listas vazias explicam o porquê.
- Ações irreversíveis (vender, rescindir, pedir demissão) pedem confirmação com o resumo do efeito (valores, multa).

**Acessibilidade e visual**

- Tema claro e escuro; paleta segura para daltonismo, sem informação só pela cor (ícone ou texto junto).
- Escala de fonte ajustável; contraste mínimo AA; navegação completa por teclado.
- Janela mínima de 1366×768 e suporte a telas HiDPI no Windows e no Linux.

**Idioma**

- Português do Brasil no lançamento; textos em arquivos de tradução para outros idiomas depois.

## Arquitetura multithread

O jogo inteiro roda em paralelo, e o mundo continua determinístico: mesma seed dá o mesmo resultado com 1 ou com N threads.

**Threads e responsabilidades**

| Thread | O que faz | Ferramenta |
| --- | --- | --- |
| Interface | Tauri + React; nunca espera a simulação | Eventos do Tauri |
| Simulação | Pool de threads para partidas e sistemas do mundo | `rayon` |
| I/O | Save, autosave, carregamento de packs | Thread dedicada |
| Comunicação | Comandos da UI para o core e eventos de volta | `crossbeam-channel` |

**Ciclo de um dia simulado**

Cada dia passa por etapas em ordem; dentro de cada etapa o trabalho é paralelo.

1. **Partidas do dia:** todas em paralelo, cada uma com a própria seed (seed do save + ID da partida). Num dia cheio de Série D e estaduais são até \~200 jogos.
2. **Pós-jogo:** lesões, moral, condição, notas e satisfação, em paralelo por jogador.
3. **Mercado da IA:** cada clube decide em paralelo e gera intenções (propostas, renovações, demissões); os conflitos são resolvidos em sequência, por ordem de ID.
4. **Clubes:** finanças, diretoria, torcida e estádio, em paralelo por clube.
5. **Agregados:** tabelas, Ranking CBF e ranking de técnicos, calculados por redução paralela.
6. **Feed:** eventos coletados, ordenados por (hora, ID) e enviados à interface.

**Regras de concorrência**

- **Ler em paralelo, escrever em lote:** as threads leem o estado do dia sem alterá-lo e devolvem comandos e eventos; o core aplica tudo no fim da etapa. Sem `Mutex` no core da simulação.
- **RNG nunca compartilhado:** cada partida, clube ou jogador tem um RNG derivado da seed e do ID.
- **Ordem fixa:** todo resultado paralelo é ordenado por ID antes de ser aplicado.
- **Save sem pausa:** o save serializa uma cópia do estado na thread de I/O, enquanto o jogo segue.
- **data-builder paralelo:** download e conversão dos dados também rodam em paralelo.

**Regras para o CLAUDE.md**

- Proibido `static mut`, `unsafe` e RNG global.
- `Mutex` ou `RwLock` no core só com justificativa escrita no PR.
- Teste obrigatório: a mesma seed, simulada com 1 thread e com N threads, gera saves com o mesmo hash.

## Comparação com o Brasfoot

O sucessor cobre todos os recursos conhecidos do Brasfoot e amplia a maioria; os que faltavam foram adicionados abaixo. Base: [site oficial](https://www.brasfoot.com/), [Wikipédia](https://pt.wikipedia.org/wiki/Brasfoot) e [Lutris](https://lutris.net/games/brasfoot/).

| Recurso | Brasfoot | Sucessor | Situação |
| --- | --- | --- | --- |
| Papel do jogador | Técnico e manager | Técnico com ficha, atributos, contrato | Ampliado |
| Força dos jogadores | Força que cai com a idade; desde 2018, técnica, passe e velocidade | Atributos técnicos, físicos e mentais, potencial oculto | Ampliado |
| Características | Até 2 de 10 possíveis por jogador | Adicionadas (ver abaixo) | Adicionado |
| Treino | Foco de treino por habilidade | Adicionado (ver abaixo) | Adicionado |
| Táticas e improviso | Tática e posições improvisadas | Grade no campo, funções, familiaridade por posição | Ampliado |
| Mercado | Compra, venda, salário, numeração, juniores de outros clubes | Negociação interativa, IA negociando entre si, numeração e juniores adicionados | Ampliado |
| Estádio | Preço do ingresso, ampliação, capacidade real, sócio-torcedor | Setores, obras, gramado, manutenção, fator casa, sócio-torcedor | Ampliado |
| Base | Sub-21, promover a qualquer hora, amistosos para testar | Regens anuais, sub-21 e amistosos adicionados | Igual + regens |
| Demissão e propostas | Bons resultados atraem clubes melhores; maus levam à demissão | Confiança de diretoria e torcida, processo em etapas | Ampliado |
| Ranking | Ranking de técnicos e de clubes, baseado no Ranking CBF | Ranking de técnicos e Ranking CBF | Igual |
| Seleções | Dirigir, convocar, amistosos, eliminatórias de todos os países, Liga das Nações, ranking de seleções | Convite por reputação, todas as seleções | Igual + convite |
| Competições | Divisões 1 a 4, copa, estaduais configuráveis, Libertadores, Liga dos Campeões, ligas de outros países | Todo o calendário nacional de 2026 | Brasil completo; exterior depois |
| Torneios amistosos | Presentes desde a 22-23 | Adicionados (ver abaixo) | Adicionado |
| Premiações | Prêmio de artilharia, Bola de Ouro | Adicionadas (ver abaixo) | Adicionado |
| Editor | Times, jogadores, campeonatos nacionais e estaduais | Editor de packs abertos | Igual |
| Patrocínio com bônus | Não citado | Cotas com bônus por meta | Novo |
| Mundo vivo e feed | Não citado | IA negociando, feed, rumores | Novo |
| Satisfação do elenco | Não citado | Pedidos de aumento e saída, promessas | Novo |
| Arbitragem e VAR | Não citado | Árbitro com atributos, Leis 2026/27, VAR | Novo |
| Plataformas | Windows e Android | Windows e Linux | Diferente |

**Recursos do Brasfoot adicionados ao sucessor**

- **Características:** cada jogador tem até 2 características de uma lista de 10 (ex.: finalizador, cabeceador, driblador, armador, marcador, veloz, cobrador de falta, líder, muralha, pegador de pênalti), que dão bônus em lances específicos.
- **Treino:** o técnico escolhe o foco de treino do elenco e de jogadores (técnica, físico, tática, finalização); o foco acelera a evolução daquele grupo de atributos e eleva o risco de lesão se for físico.
- **Categoria de base sub-21:** elenco de juniores por clube, promoção a qualquer momento e amistosos para testar.
- **Juniores de outros clubes:** contratação de jovens da base de outros clubes, com compensação de formação.
- **Numeração:** o técnico define o número da camisa; jogador pode pedir um número e ficar insatisfeito se não ganhar.
- **Torneios amistosos:** pré-temporada e torneios de verão opcionais, com renda e ritmo de jogo.
- **Premiações:** artilheiro de cada competição rende prêmio ao clube; Bola de Ouro, seleção do campeonato e técnico do ano no fim da temporada.
- **Ex-jogadores como técnicos:** jogadores aposentados podem virar técnicos da IA, mantendo o mundo de técnicos renovado.
- **Começo na 4ª divisão:** sem passado na ficha, as propostas iniciais vêm da Série D, como no modo demo do Brasfoot.

## Tarefas de dados antes do MVP

As decisões em aberto foram fechadas; ficam as tarefas de levantamento.

- [ ] Levantar o formato real de 2026 dos 27 estaduais e as vagas que cada um distribui.
- [ ] Levantar a pontuação e a metodologia oficial do Ranking CBF 2026.
- [ ] Pesquisar balanços, cotas de TV e patrocínios públicos e montar a estimativa por divisão.
- [ ] Definir as listas de nomes por nacionalidade para os jogadores gerados do exterior.
- [ ] Rodar os testes estatísticos de calibragem com as novas metas, mais caóticas.
- [ ] Nome definitivo do jogo (codinome atual: Prancheta).

## Escopo: MVP e fases seguintes

O MVP prova o laço central no terminal antes de qualquer interface: jogar várias temporadas com todo o calendário nacional do Brasil.

1. **MVP (CLI):** motor de partida com seed, todas as competições nacionais (Séries A a D com acesso e rebaixamento, Copa do Brasil completa, Copa do Nordeste, Copa Verde, Copa Sul-Sudeste, Supercopa Rei e 27 estaduais), Ranking CBF, calendário integrado, ficha do técnico com propostas iniciais e seleção-alvo com convite por reputação (todas as seleções: amistosos, eliminatórias de todas as confederações, torneios continentais e Copa do Mundo), contrato, avaliação, demissão e ranking de técnicos; o pack cobre cerca de 160 clubes nacionais mais os demais clubes dos estaduais, pack fictício, escalação e tática básicas, salvar e carregar.
   - Pronto quando: 10 temporadas rodam sem erro, a média de gols fica entre 2,8 e 3,3 e o save final é idêntico com 1 e com N threads.
2. **Mundo vivo:** evolução, lesões, aposentadorias, regens, finanças básicas.
   - Pronto quando: em 20 temporadas o nível médio das ligas se mantém estável.
3. **Mercado:** transferências, contratos, IA dos clubes, negociação interativa.
4. **Interface Tauri + React:** painel, elenco, rodada ao vivo, feed e notificações.
5. **Competições internacionais:** Libertadores, Sul-Americana e Recopa.
6. **Carreira do técnico e editor:** prêmios de técnico, cursos de licença, convites de seleções e editor de packs.
7. **data-builder:** geração do pack real a partir de openfootball, Wikidata e transfermarkt-datasets.

**Fora do escopo por enquanto:** multiplayer, partida em 2D, sistema de conquistas e versão mobile.
