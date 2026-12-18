# Regras de posições e táticas para o auxiliar e as IAs

Pesquisa de 16/12/2026. Motivo: o auxiliar (sugestões de troca na Tática, no pré-jogo e na substituição ao vivo) sugere trocar zagueiro por goleiro, porque só *prefere* a mesma posição (pendência P1 em `Docs/pendencias.md`). O pedido é ter regras de futebol reais de posições e táticas, seguidas pelo auxiliar **e** pelas IAs (escalação, substituição, mudança tática, contratação por posição).

O documento tem três partes: (1) o que o futebol real diz, com fontes; (2) o que o motor faz hoje, com `arquivo:linha`; (3) a especificação proposta, determinística e só com inteiros, e um plano de implementação.

---

## Parte 1: o futebol real

### 1.1 Leis do Jogo que afetam escalação e trocas

Fonte principal: IFAB, Lei 3 ([Os Jogadores](https://www.theifab.com/laws/latest/the-players/)).

| Regra | O que diz | Já está no motor? |
|---|---|---|
| Número de jogadores | No máximo 11, **um deles obrigatoriamente goleiro**. A partida não começa nem continua com menos de 7 em um time. | Sim: `jogadores_em_campo: 11`, `min_jogadores_em_campo: 7` (`data/sample/regras/padrao.ron:43-45`); W.O. em `match_sim/laws.rs:680`. |
| Limite de trocas | Até 5 substitutos em competição oficial (a competição define). | Sim: `trocas_oficiais: 5` (`padrao.ron:48`). |
| Janelas | Na elite, 3 "oportunidades" de troca com a bola parada, **mais o intervalo**. Várias trocas na mesma parada contam como uma. | Sim: `paradas_oficiais: 3`, `intervalo_conta_parada: false`; `pode_substituir` em `match_sim/laws.rs:57`. |
| Prorrogação | Trocas e paradas não usadas passam para a prorrogação; se a competição der 1 troca a mais, vem também 1 parada a mais. As trocas entre o fim dos 90 e o início da prorrogação, e no intervalo dela, não gastam parada. | Sim: `prorrogacao_trocas_extra`, `parada_livre` (`match_sim/laws.rs:83-105`). |
| Troca do goleiro | **Qualquer jogador** pode trocar de lugar com o goleiro, desde que o árbitro seja avisado e a troca ocorra com a bola parada. | Em parte: o motor põe um jogador de linha no gol quando falta goleiro (`match_sim/laws.rs:635`). |
| Expulsão | Expulso depois do pontapé inicial **não pode ser substituído**: o time joga com um a menos. Expulso antes do início (já relacionado) pode ser trocado por um reserva relacionado, sem gastar troca. | Sim para depois do início (`retirar`, `match_sim/laws.rs:615`). |
| Concussão | Opcional por competição desde 1/7/2024: cada time pode usar **uma troca permanente por concussão**, a qualquer momento, sem contar no limite; o adversário ganha uma troca extra por qualquer motivo ([protocolo da IFAB](https://theifab.com/laws/latest/additional-permanent-concussion-substitutions-protocol), [anúncio FIFA/IFAB](https://inside.fifa.com/organisation/media-releases/the-ifab-approves-permanent-concussion-substitutes-among-several-changes-to)). | Não (lesão comum só). Fica fora do escopo deste documento; seria um campo novo em `SubstitutionRules`. |

Consequências para o auxiliar e a IA:

- **Nunca deixar o time sem goleiro.** Se o goleiro sai (lesão, expulsão), entra o reserva goleiro; se não houver troca ou reserva goleiro, um jogador de linha vai para o gol. Isso acontece de verdade: Pelé (Santos, 1963), José Enrique (Liverpool, 2012), Harry Kane (Tottenham, 2014), Kyle Walker (Manchester City, 2019), Giroud (Milan, 2023) ([Goal](https://www.goal.com/en/news/can-a-football-team-play-without-a-goalkeeper-rules/blt51cf17a814d0356c), [ESPN](https://global.espn.com/football/story/_/id/38611539/milan-giroud-takes-place-heroic-outfield-goalkeepers)). É **emergência**, não escolha.
- Com goleiro expulso e trocas sobrando, o técnico real tira um jogador de linha (em geral um atacante) para pôr o reserva goleiro: perde dois de uma vez (o expulso e quem saiu), mas mantém um goleiro de ofício.
- Guardar uma troca para lesão até perto do fim é prudência comum (o motor já faz, `inbox.rs:208`).

### 1.2 Posições e funções

Fontes: [Bundesliga, posições explicadas](https://www.bundesliga.com/en/faq/all-you-need-to-know-about-soccer/soccer-positions-explained-names-numbers-and-what-they-do-10569); [Nike, posições](https://www.nike.com/a/soccer-positions); demanda física por posição: Bradley et al. 2009, *J Sports Sci* ([resumo no repositório de Sunderland](https://sure.sunderland.ac.uk/id/eprint/3478/)): meias abertos são os que mais correm em alta intensidade (~3.100 m), depois meias centrais (~2.800 m), laterais (~2.600 m), atacantes (~2.300 m) e zagueiros (~1.800 m); a queda no fim do jogo é maior nos meias abertos. Os pesos de atributo citados abaixo são os do motor (`data/sample/regras/jogadores.ron:11-22`), que batem com as fontes.

| Posição (código no motor) | O que faz | Atributos que mais pesam | Quem cobre (do melhor ao pior) |
|---|---|---|---|
| Goleiro (`GOL`) | Última linha; defende chutes, sai do gol, organiza a defesa e inicia jogadas. A posição mais especializada; a única obrigatória. | Reflexo, posicionamento de goleiro, saída do gol. | **Só goleiro.** Jogador de linha só em emergência (perda enorme). |
| Zagueiro (`ZAG`) | Marca o centroavante, ganha bola aérea, sai jogando. | Desarme, posicionamento, cabeceio, força. | Volante (bom; volantes recuam para zaga em linha de 3), lateral (aceitável). |
| Lateral (`LD`, `LE`) | Defende o corredor contra o ponta, apoia e cruza. Lado importa: o pé e o hábito. | Velocidade, cruzamento, desarme, resistência. | Ala (muito bom), lateral do outro lado (bom), zagueiro e ponta (aceitável). Lahm jogou nos dois lados e no meio. |
| Ala (`ALA`) | Lateral avançado dos sistemas com 3 zagueiros: faz o corredor inteiro. O mais exigido fisicamente. | Cruzamento, velocidade, resistência, drible. | Lateral (muito bom), ponta (bom: Alphonso Davies era ponta e virou ala/lateral). |
| Volante (`VOL`) | Protege a defesa, desarma e intercepta, cobre quem sobe. | Desarme, posicionamento, passe. | Meia central (bom), zagueiro (bom). |
| Meia central (`MC`) | Liga defesa e ataque, controla a posse, ajuda nas duas fases. | Passe, decisão, resistência. | Volante e meia ofensivo (bons). |
| Meia ofensivo (`MEI`, o "10") | Joga entre as linhas, cria chances, finaliza de média distância. | Passe, drible, decisão, finalização. | Meia central, segundo atacante (bons); ponta (aceitável). |
| Ponta (`PD`, `PE`) | O atacante mais aberto: dribla, cruza, ataca a área. Ponta invertido joga no lado do pé contrário. | Velocidade, drible, cruzamento. | Ponta do outro lado e ala (bons); meia ofensivo e segundo atacante (aceitáveis). |
| Segundo atacante (`SA`) | Começa na frente e recua para ligar o jogo ("falso 9", "9,5"). | Finalização, drible, passe. | Meia ofensivo e centroavante (bons); ponta (aceitável). |
| Centroavante (`CA`) | Referência na área: finaliza, segura a bola, pressiona os zagueiros. | Finalização, cabeceio, posicionamento, força. | Segundo atacante (bom); ponta (aceitável). |

Regras gerais tiradas daí:

1. **Mesmo setor e mesmo corredor** cobrem bem (lateral ↔ ala, volante ↔ meia central, segundo atacante ↔ centroavante).
2. **Setor vizinho** cobre de forma aceitável (volante na zaga, ponta na ala, meia ofensivo de segundo atacante).
3. **Dois setores de distância** (zagueiro no ataque, centroavante na zaga) é ruim; só quando não há alternativa.
4. **Goleiro ↔ linha** é proibido fora de emergência.
5. Lado conta: lateral direito na esquerda perde um pouco.

### 1.3 Formações

Fontes: [Coaches' Voice, formações explicadas](https://learning.coachesvoice.com/cv/formations-football-tactics-explained-best-most-used/); [Coaches' Voice, 4-2-3-1](https://learning.coachesvoice.com/cv/the-4-2-3-1-football-tactics-pochettino-guardiola-flick-southgate/); [FourFourTwo, formações e como vencê-las](https://www.fourfourtwo.com/features/football-tactics-explained-most-common-formations-and-how-beat-them); [Premier League, 4-1-4-1](https://www.premierleague.com/en/news/4243851) e [4-5-1](https://www.premierleague.com/en/news/4244158).

| Formação | Def / Meio / Ata | Pontos fortes | Pontos fracos | Encaixe |
|---|---|---|---|---|
| 4-4-2 | 4 / 4 / 2 | Simples e equilibrada; dois atacantes ocupam os dois zagueiros; duas linhas de 4 compactas; boa para contra-atacar. | Meio com 2 centrais fica em inferioridade contra trio; espaço entre linhas. | Sofre contra 4-3-3 e 4-2-3-1 (superioridade no meio); vai bem contra 3 zagueiros com ala exposto. |
| 4-3-3 | 4 / 3 / 3 | Trio central cria triângulos e superioridade; pontas prendem a linha de 4; boa para pressão alta. | Centroavante isolado; meias cobrem muito campo e os laterais ficam expostos. | Bom contra meio de 2 (4-4-2); sofre contra o losango (4 centrais). |
| 4-2-3-1 | 4 / 2+3 / 1 | Dupla de volantes protege contra contra-ataque e deixa os laterais subirem; o 10 recua e cria superioridade. | Pontas precisam voltar; volantes sobrecarregados se o 10 não volta; atacante isolado. | Bom contra meio de 2; sofre contra trio central. |
| 3-5-2 | 3 (5 sem a bola) / 5 / 2 | Base forte com 3 zagueiros; alas dão largura; meio cheio. | Alas precisam de muito fôlego; corredor exposto quando vira linha de 5; difícil criar superioridade pelos lados. | 3 zagueiros contra 2 atacantes sobram; 2 atacantes ocupam uma linha de 4. |
| 5-3-2 / 5-4-1 | 5 / 3 ou 4 / 2 ou 1 | Difícil de furar; absorve pressão; dois alvos na frente (5-3-2). | Isola o atacante (5-4-1); cede a posse. | Retranca contra time mais forte. |
| 4-1-4-1 / 4-5-1 | 4 / 1+4 / 1 | Volante fixo protege a zaga; dobra a marcação nos pontas; fecha o meio. | Atacante isolado se o meio não chega. | Contra times mais fortes, fora de casa. |
| 3-4-3 | 3 / 4 / 3 | Muito ofensiva; trio na frente prende a linha de 4; alas dão largura. | Mesmas exigências de ala do 3-5-2, com menos apoio no meio. | Para igualar sistemas de 3 zagueiros (Guardiola). |

O motor já tem essas 8 formações e uma tabela de encaixe (`padrao.ron:92-151`), coerente com as fontes (ex.: 4-3-3 contra 4-4-2 vale +3%).

### 1.4 Princípios de substituição

- **Troca por função equivalente.** O padrão é o reserva da mesma posição; sem ele, remanejar (um titular muda de posição e o reserva entra na vaga natural dele) antes de improvisar.
- **Motivos clássicos:** lesão (obrigatória), cansaço (a corrida em alta intensidade cai ~20% nos últimos 15 minutos nos meias abertos, Bradley et al. 2009), cartão amarelo (risco do segundo amarelo, sobretudo em defensores e volantes que fazem falta), desempenho, e **placar**.
- **Placar e minuto.** Modelos de Markov e árvores de decisão sustentam trocar cedo quando se está perdendo: Hirotsu & Wright 2002, *J Oper Res Soc* ([registro em Lancaster](https://www.research.lancs.ac.uk/portal/en/publications/using-a-markov-process-model-of-an-association-football-match-to-determine-the-optimal-time-of-substitution-and-tactical-decisions(8bd1589a-3b15-4eb6-9d44-cfc19e7a0b46).html)); Myers 2012, *J Quant Anal Sports* ([IDEAS/RePEc](https://ideas.repec.org/a/bpj/jqsprt/v8y2012i1n11.html)), com regra de tempo para cada troca de quem está perdendo e 38-47% de melhora quando seguida (a crítica de Silva & Swartz 2016 relativiza o efeito, [JQAS](https://www.degruyterbrill.com/document/doi/10.1515/jqas-2015-0114/html?lang=de)). Na prática: **perdendo, troca defensivo por ofensivo e sobe a postura**; **ganhando no fim, troca atacante cansado por defensor/volante e fecha**.
- **Inferioridade numérica.** O primeiro movimento comum é tirar um atacante e recompor em 4-4-1, ou 5-3-1 contra time organizado; perdendo, arriscar um 3-4-2 ([US Soccer Players](https://ussoccerplayers.com/soccer-training-tips/red-card); [UEFA, Lyon com 10 contra o Celta](https://www.uefa.com/uefaeuropaleague/news/02a3-2036a9a7faee-0a21cc98152c-1000--europa-league-performance-insights-how-celta-adapted-to-exp)). A FA lembra que com 10 a posse cai e quem está ganhando quase sempre segura; virar com 10 é raríssimo ([FA Boot Room](https://www.thefa.com/bootroom/resources/coaching/seeing-red-how-to-succeed-with-or-against-a-team-of-10)). **Nunca** deixar o time sem goleiro.

### 1.5 Postura conforme adversário e mando

- Mandantes jogam mais agressivos e visitantes mais defensivos; isso explica parte da vantagem de jogar em casa (Carmichael & Thomas 2005, *J Sports Econ*, [RePEc](https://econpapers.repec.org/RePEc:sae:jospec:v:6:y:2005:i:3:p:264-281)).
- Contra adversário bem mais forte, fecha (linha de 5, 4-1-4-1, retranca); contra bem mais fraco, propõe o jogo (4-3-3, 3-4-3, ofensiva).
- A formação é escolhida pelo elenco disponível (não adianta 3-5-2 sem alas) e pelo encaixe com a do adversário (meio de 3 contra meio de 2).

---

## Parte 2: o que o motor faz hoje

### 2.1 Representação

- **Posições:** `Position` tem 12 valores, `GOL ZAG LD LE ALA VOL MC MEI PD PE SA CA` (`crates/rules/src/player_rules.rs:20-33`).
- **Familiaridade:** cada jogador tem um mapa `posicoes: BTreeMap<Position, Familiarity>` com `Natural | Adaptado | Improvisado` (`player_rules.rs:54-58`, `crates/core/src/entities/player.rs:205-206`). **Posição ausente vale `Improvisado`** (`player.rs:217-222`). O importador marca no máximo uma posição natural e uma adaptada (ex.: lateral → `ALA` adaptado; zagueiro → `VOL` adaptado, `crates/data-builder/src/convert.rs:767-800`).
- **Perda:** fixa por familiaridade, `natural 0`, `adaptado 1000`, `improvisado 2500` pontos-base (`data/sample/regras/jogadores.ron:3`); aplicada em `forca_efetiva_posicao` (`player.rs:226-240`) sobre a média dos atributos pelos pesos da posição. O campo `loss_percent` da view (`crates/engine/src/views/tactics.rs:154`, `dto.rs:547-555`) é só essa perda em %.
- **Setor:** `Setor::{Goleiro, Defesa, Meio, Ataque}` pela primeira posição natural (`player.rs:9-29`); `ALA` conta como defesa.
- **Grade:** 5 colunas × 6 linhas; cada célula define a posição real (`padrao.ron:83-90`; `RegrasTatica::grade`, `player_rules.rs:340-341`). O goleiro fica fora da grade (`celula: None`). `check_estrutura` exige exatamente um titular sem célula (`crates/core/src/tactics.rs:406-408`), mas não olha **quem** é: qualquer jogador pode ir ao gol.
- **Funções-chave:** capitão, cobradores, `Funcao` (Marcador, Armador, Finalizador) e instruções por titular (`player_rules.rs:306-314`).

### 2.2 Escalação da IA

- Clube da IA não grava escalação: `escalar` cai em `escalar_automatico` (`tactics.rs:1209-1239`), chamado para os dois times em `cycle.rs:340-341`.
- `autoescalar` (`tactics.rs:647-692`) usa **sempre a primeira formação das regras (4-3-3)**, postura `Equilibrada` e nenhum estilo. Preenche o gol primeiro e depois as células na ordem da formação, com `tirar_melhor` (`tactics.rs:622-629`): o melhor `forca_efetiva_posicao × condição` entre **todos** os aptos, sem filtro de goleiro nem de setor.
- Banco (`inscrever`, `tactics.rs:1029-1061`): os 12 melhores pela melhor posição de cada um, com só um goleiro garantido. Não garante defensor, meia e atacante no banco.
- Substituição de inelegível (AD-16, `ajustar`, `tactics.rs:1242-1299`): mesmo `tirar_melhor` sem filtro; sem goleiro apto, **o último da lista** vai para o gol (`tactics.rs:1281-1286`), não o mais apto para a posição.
- Rodízio (`sugestao_rodizio`, `tactics.rs:698-762`): separa goleiro de linha (bom), mas entre os de linha não olha setor.
- Mudança de formação (`definir_tatica`, `tactics.rs:820-853`) e tática importada (`aplicar_tatica_portavel`, `tactics.rs:1174`): mesmo guloso, sem filtro.
- O técnico com ficha tem `formacao_preferida` (`crates/core/src/entities/coach.rs:108`), que nenhuma escalação automática lê.

### 2.3 Substituição e tática ao vivo da IA

- Toda decisão de partida dos times que não são do usuário (e do usuário quando delegado) passa por `politica_padrao` (`crates/core/src/inbox.rs:164-235`). Motivos só: `Lesao`, `SemGoleiro`, `Cansaco` (`inbox.rs:33-40`).
- Escolha do reserva: `melhor_reserva` (`inbox.rs:246-264`) ordena por `(do_oficio, nota)`. "Do ofício" é só goleiro × linha; **é preferência, não filtro**.
- Janelas de cansaço: aos 15 e 30 minutos do 2º tempo e no meio do 2º tempo extra (`match_sim/minute.rs:119-127`) e nas pausas (`minute.rs:179`), até 2 trocas por janela (`match_sim/laws.rs:43`, `:800-825`), titular de linha abaixo de 70 (`inbox.rs:17`, `:218-226`).
- Expulsão: `retirar` (`laws.rs:615-631`) tira o jogador, confere W.O. e garante goleiro (`garantir_goleiro`, `laws.rs:635-674`). Sem goleiro, a IA troca **quem menos rende** (`inbox.rs:195`) pelo reserva goleiro; sem troca, o mais apto em campo vai para o gol (correto).
- `substituir` (`laws.rs:167-253`) é legal pelas Leis: quem entra herda a posição de quem saiu (goleiro reserva pode entrar numa célula de linha se o time já tem goleiro).
- **Não há mudança tática da IA ao vivo:** postura e formação só mudam por intervenção do usuário (`match_sim/live.rs:380-384`, `mudar_tatica` em `live.rs:635`). A pendência P3 de `Docs/pendencias.md` já registra isso.

### 2.4 Contratação da IA

- (Antes do passo 7.) `carencia` (`crates/core/src/mercado/ia.rs:90-115`) conta **por setor** contra um ideal de 3 goleiros, 8 defensores, 8 meias, 6 atacantes. Sem carência, sorteia um setor (`ia.rs:146-149`). Os alvos são filtrados por setor (`ia.rs:162`).
- Venda: o clube vendedor só é protegido pelo tamanho total do elenco (`ia.rs:261-266`).
- Dispensa por excesso: o mais fraco (de preferência veterano), sem olhar posição (`ia.rs:418-441`).

### 2.5 O auxiliar no `game/`

- `best_for` (`game/src/screens/lineup.rs:30-42`): `max_by_key((b.pos == pos, força, condição))`. Sem reserva da mesma posição, devolve **qualquer** um, inclusive goleiro. `b.pos` é só a primeira posição natural (`dto.rs:564-565`); a familiaridade do reserva na vaga não é considerada.
- `suggestions` (`lineup.rs:61-96`): titulares com problema (`indisponível`, condição < 70, perda ≥ 10%, amarelo), até 3 trocas.
- Usado na Tática (`game/src/screens.rs:4188`) e no pré-jogo (`screens.rs:5128`) com `strength = |_| 0` (a view não traz a força), e ao vivo (`lineup.rs:345`, `:351`).
- O limiar 70 está repetido em três lugares: `lineup.rs:12`, `inbox.rs:17` e `condicao_rodizio` (`padrao.ron:176`).

### 2.6 Violações e lacunas

Ordenadas por gravidade.

| # | Onde | Problema | Regra violada |
|---|---|---|---|
| V1 | `game/src/screens/lineup.rs:30-42` (via `:345`, `:351`, `screens.rs:4188`, `:5128`) | Sem reserva da posição, sugere qualquer um: **goleiro no lugar de zagueiro**, centroavante na lateral. Na Tática e no pré-jogo, sem força, o desempate é só a condição. | 1.2 regra 4; 1.4 troca por função |
| V2 | `lineup.rs:52-55` com `:75` | "Fora de posição (−25%)" sugere trocar por um reserva que pode estar ainda mais fora de posição; não sugere remanejar. | 1.4 |
| V3 | `inbox.rs:246-264` | `melhor_reserva` só **prefere** o ofício. Com só goleiros no banco, a IA põe **goleiro na linha** na lesão (`inbox.rs:181`) e na janela de cansaço (`inbox.rs:227`). Entre os de linha, um centroavante pode entrar na zaga. | 1.2 regra 4; 1.4 |
| V4 | `player.rs:217-222`, `jogadores.ron:3` | Toda posição não listada perde os mesmos 25%: centroavante na zaga = zagueiro no gol = meia central de meia ofensivo (sem adaptação). Os pesos de atributo atenuam, mas não proíbem nada. | 1.2 matriz |
| V5 | `tactics.rs:622-629`, `:664-678`, `:840`, `:1174`, `:1277` | `tirar_melhor` não exclui goleiro das células de linha nem jogador de linha do gol, e o guloso por ordem de célula pode gastar o único lateral esquerdo numa vaga de meia. | 1.2; escalação real |
| V6 | `tactics.rs:1281-1286` | Sem goleiro apto, vai para o gol **o último da lista**, não o mais apto. | 1.1 emergência com critério |
| V7 | `tactics.rs:1029-1061` | Banco sem cobertura por setor: pode não ter defensor reserva. | 1.4 |
| V8 | `tactics.rs:647-692`, `:1209-1224` | IA joga sempre 4-3-3 equilibrado, ignora `formacao_preferida` (`coach.rs:108`), o elenco, o adversário e o mando. | 1.3, 1.5 |
| V9 | `inbox.rs:33-40`, `live.rs:380` | IA não muda postura nem formação ao vivo; não reage ao placar nem ao minuto. | 1.4 placar |
| V10 | `laws.rs:615-631`, `inbox.rs:195` | Com um expulso de linha, a IA não recompõe o setor; com o goleiro expulso, tira quem menos rende (pode ser um zagueiro com o time ganhando). | 1.4 inferioridade |
| V11 | `inbox.rs:201-233` | Sem troca por amarelo (risco do segundo) nem por placar. | 1.4 |
| V12 | `mercado/ia.rs:90-115`, `:146-149`, `:162` | Carência por setor: elenco com 8 zagueiros e nenhum lateral esquerdo não tem carência de defesa. | 1.2 cobertura por posição |
| V13 | `mercado/ia.rs:261-266`, `:418-441` | A IA pode vender ou dispensar o **último goleiro**. | 1.1 goleiro obrigatório |
| V14 | `lineup.rs:12`, `inbox.rs:17`, `padrao.ron:176` | Mesmo limiar de cansaço em três lugares; o auxiliar do `game/` reimplementa a regra do core. | Arquitetura: uma regra, um lugar |

O que já está certo e deve ser preservado: as Leis (limites, janelas, intervalo isento, prorrogação, W.O.) estão completas e parametrizadas; `garantir_goleiro` nunca deixa o time sem goleiro em campo; o rodízio já separa goleiro de linha; a política guarda uma troca para lesão; tudo é determinístico.

---

## Parte 3: proposta de regras

Todas as contas em inteiros (pontos-base ou pontos), sem RNG novo, desempate sempre por `PlayerId` menor. Uma regra, um lugar: as funções ficam no core e o auxiliar do `game/` só exibe o que a view entrega.

### 3.1 Matriz de compatibilidade

Perda em **pontos percentuais** (multiplicar por 100 para pontos-base) de um jogador cuja posição natural é a linha, jogando na posição da coluna. `X` = proibido fora de emergência.

| natural ↓ / joga em → | GOL | ZAG | LD | LE | ALA | VOL | MC | MEI | PD | PE | SA | CA |
|---|---|---|---|---|---|---|---|---|---|---|---|---|
| **GOL** | 0 | X | X | X | X | X | X | X | X | X | X | X |
| **ZAG** | X | 0 | 15 | 15 | 25 | 10 | 20 | 35 | 40 | 40 | 35 | 30 |
| **LD** | X | 15 | 0 | 10 | 5 | 20 | 25 | 30 | 15 | 25 | 35 | 40 |
| **LE** | X | 15 | 10 | 0 | 5 | 20 | 25 | 30 | 25 | 15 | 35 | 40 |
| **ALA** | X | 25 | 10 | 10 | 0 | 25 | 20 | 25 | 10 | 10 | 30 | 35 |
| **VOL** | X | 15 | 20 | 20 | 25 | 0 | 10 | 20 | 35 | 35 | 30 | 35 |
| **MC** | X | 25 | 25 | 25 | 20 | 10 | 0 | 10 | 25 | 25 | 20 | 30 |
| **MEI** | X | 40 | 35 | 35 | 25 | 25 | 10 | 0 | 15 | 15 | 10 | 25 |
| **PD** | X | 40 | 20 | 30 | 10 | 35 | 25 | 15 | 0 | 10 | 15 | 20 |
| **PE** | X | 40 | 30 | 20 | 10 | 35 | 25 | 15 | 10 | 0 | 15 | 20 |
| **SA** | X | 40 | 35 | 35 | 30 | 30 | 20 | 10 | 15 | 15 | 0 | 10 |
| **CA** | X | 30 | 40 | 40 | 35 | 35 | 30 | 25 | 20 | 20 | 10 | 0 |

**Emergência** (`X`): jogador de linha no gol ou goleiro na linha perde **60** pontos (6.000 bps). Só é permitido nos casos de 3.2.4.

**Classes** (o que o auxiliar e a IA usam para decidir):

| Classe | Perda | Uso |
|---|---|---|
| `Natural` | 0 | sempre |
| `Boa` | 1..=10 | sempre |
| `Aceitavel` | 11..=25 | se não houver `Natural`/`Boa` |
| `Ruim` | 26..=59 | só em troca obrigatória (lesão, inelegível, expulsão) e sem opção melhor |
| `Emergencia` | `X` | só para não deixar o gol vazio |

**Como combina com a familiaridade atual:** a perda de um jogador numa posição passa a ser
`min(perda_familiaridade(p.familiaridade(pos)), min sobre cada posição natural n de matriz[n][pos])`,
onde `Improvisado` deixa de ser o teto fixo de 25% e vira só a matriz. `Adaptado` (10%) continua valendo quando o pack declara. A matriz é **dado** do pack, novo campo `compatibilidade: BTreeMap<Position, BTreeMap<Position, u16>>` em `PlayerRulesDef` (`regras/jogadores.ron`), com entrada ausente = proibido; `pack validate` confere diagonal 0, `GOL` só com `GOL`, e simetria LD/LE e PD/PE espelhada. A emergência é um campo `perda_emergencia_bps: 6000`.

Notas de calibragem: o 10 de VOL↔MC e LD/LE→ALA (5) seguem 1.2 (mesmo setor e corredor); ZAG→VOL (10) e VOL→ZAG (15) seguem o uso de volante como terceiro zagueiro; 40 é o teto de linha para dois setores de distância. Isso muda as forças e, portanto, os hashes dos saves dourados: subir `FORMAT_VERSION` uma vez no merge.

### 3.2 Escolha do substituto e escalação

#### 3.2.1 Função única: `melhor_para`

```rust
// crates/core/src/tactics/posicoes.rs (novo módulo, reexportado por lib.rs)
pub enum Urgencia { Opcional, Obrigatoria, GolVazio }
pub fn classe(p: &Player, pos: Position, rules: &PlayerRulesDef) -> Classe;
pub fn perda_bps(p: &Player, pos: Position, rules: &PlayerRulesDef) -> u16;
/// O melhor candidato para `pos`, ou `None` se nenhum é permitido na urgência.
pub fn melhor_para(world: &World, candidatos: &[(PlayerId, &Player)], pos: Position,
                   urgencia: Urgencia, condicao: impl Fn(PlayerId) -> u8) -> Option<PlayerId>;
```

Filtro por urgência:

- `Opcional` (cansaço, amarelo, sugestão, rodízio, placar): classes `Natural..=Aceitavel`.
- `Obrigatoria` (lesão, inelegível, vaga a preencher na escalação): `Natural..=Ruim`.
- `GolVazio`: para `GOL`, goleiros primeiro; se não houver, `Emergencia` (o de linha com maior força no gol). Para linha nunca se usa.

Ordem (lexicográfica, tudo inteiro): `(classe, Reverse(forca_efetiva × fator_condicao), PlayerId)`. Classe vem antes da força: um volante (`Boa`) entra na zaga antes de um centroavante mais forte (`Ruim`).

#### 3.2.2 Remanejamento

Se `melhor_para` da vaga só achar `Aceitavel` ou pior, tenta uma troca em dois passos: algum titular `t` em campo com classe `Natural`/`Boa` na vaga, e um reserva com classe `Natural`/`Boa` na posição de `t`. Escolhe o par com menor soma de perdas (empate: menor `PlayerId` de `t`, depois do reserva). Resultado: `Troca { sai, entra, move: Option<(PlayerId, Option<Celula>)> }`. Ex.: sai o lateral esquerdo machucado, o ala titular desce para LE e entra o ponta reserva na ala.

#### 3.2.3 Escalação (XI e banco)

1. **Gol primeiro**, com `GolVazio`: goleiro se houver, senão emergência.
2. **Células de linha por escassez**: ordena as células pelo número de candidatos `Natural`/`Boa` (menos candidatos primeiro; empate pela ordem da formação) e preenche cada uma com `melhor_para(Obrigatoria)`. Goleiros **nunca** entram em célula de linha enquanto houver jogador de linha (classe `Emergencia`). Isso corrige o guloso que gasta o único LE no meio.
3. **Banco** (até `RESERVAS`): 1 goleiro, depois o melhor reserva por setor que esteja no XI (defesa, meio, ataque), depois os melhores restantes. Respeita o limite de estrangeiros como hoje.
4. **Formação da IA**: o `formacao_preferida` do técnico, se o elenco a preenche sem nenhuma célula `Ruim`; senão, entre as formações das regras, a que maximiza `soma das forças do XI + encaixe(formação, formação_prevista_do_adversário)`, empate pela ordem das regras. A formação prevista do adversário é a escalação gravada dele ou, se não houver, a primeira das regras.
5. **Postura pré-jogo da IA**: `d = forca_media_propria − forca_media_adversaria + (3 se mandante, −3 se visitante)` (forças `0..=100` de `forca_do_time`):
   - `d ≥ 10`: `Ofensiva`; `d ≥ 4`: `Equilibrada`; `d ≥ −9`: `Equilibrada` em casa, `Defensiva` fora; `d ≥ −15`: `Defensiva`; abaixo: `Retranca`.

#### 3.2.4 Casos especiais

- **Goleiro titular sai** (lesão, inelegível): reserva goleiro (`GolVazio`). Sem troca ou sem reserva goleiro: o de linha em campo com maior força no gol vai para lá (já é o `garantir_goleiro`), e o lugar dele fica vago (ou entra um de linha, se a troca existir).
- **Goleiro expulso**: se há troca e reserva goleiro, sai um jogador de linha escolhido por 3.3.3 (não o "que menos rende"). Senão, emergência como acima.
- **Goleiro reserva nunca entra na linha** com `Opcional`. Com `Obrigatoria` e só goleiros no banco, a resposta é `Sacrificio` ou `AtuarComMenosUm` (regra atual de `DIAS_PARA_SAIR`), não o goleiro na linha.
- **Jogador de linha no gol só com `GolVazio`.** `check_estrutura` continua aceitando (o usuário pode querer), mas a view marca `Emergencia` e o auxiliar avisa.

### 3.3 Substituição ao vivo da IA

A `politica_padrao` ganha motivos novos (variantes no fim do enum, o save grava a posição) e passa a usar `melhor_para`/remanejamento em todos eles. Uma decisão por janela, até `TROCAS_POR_JANELA`, sempre guardando 1 troca para lesão até o minuto 80 (hoje: até a última janela).

#### 3.3.1 Cansaço (já existe)

Igual ao atual, mas com `Opcional`: sem candidato `Natural..=Aceitavel`, não troca.

#### 3.3.2 Amarelo

Em janela a partir dos 60', titular de linha com 1 amarelo, em `ZAG`, `VOL`, `LD`, `LE` ou `ALA`, com o time empatando ou ganhando: troca por `Opcional`. Prioridade abaixo do cansaço.

#### 3.3.3 Placar (`Motivo::Placar`, avaliado nas janelas e nos minutos 60, 70, 80, 85)

Seja `s = gols_pro − gols_contra`, `m` o minuto do relógio.

| Situação | Troca (se houver candidato `Opcional`) | Postura |
|---|---|---|
| `s = −1` e `m ≥ 60` | sai o `VOL` ou `ZAG` excedente (o time tem mais de 2 ZAG ou mais de 1 VOL) mais cansado; entra o melhor reserva `MEI`, `SA`, `CA`, `PD` ou `PE` na célula equivalente ofensiva (mover para a célula de mesma coluna mais à frente da grade) | +1 nível (`Equilibrada` → `Ofensiva`) |
| `s ≤ −2` e `m ≥ 70` | idem, até 2 trocas | `TudoAoAtaque` |
| `s = 0` e `m ≥ 70`, mandante com `d ≥ 4` | atacante cansado por atacante | +1 nível |
| `s = +1` e `m ≥ 75` | sai o atacante (`PD`, `PE`, `SA`, `CA`) mais cansado; entra `VOL` ou `ZAG` (célula de mesma coluna mais atrás) | −1 nível |
| `s ≥ +2` e `m ≥ 70` | rodízio de cansados pela mesma posição | `Defensiva` |
| `s = +1` e `m ≥ 85` | — | `Retranca` |

A postura nunca sobe e depois desce na mesma partida por causa do mesmo placar (memória: o último nível aplicado por placar fica no `Team`). Técnico com Tática alta reage antes: os minutos da tabela caem `tatica / 4` (Tática 20 → 5 minutos antes). Sem RNG.

#### 3.3.4 Expulsão (`Motivo::Expulsao { setor }`)

Ao perder um jogador de linha (o goleiro é 3.2.4):

1. **Recompor sem trocar**: se o expulso era da defesa (`ZAG`, `LD`, `LE`, `ALA`) e há dois ou mais atacantes, o atacante de menor força desce para a célula vaga (classe pela matriz; ex.: um ponta vira lateral, 20%). Se era do meio e há dois ou mais atacantes, idem no meio. Se o time tem um atacante só, recompõe pelo meio.
2. **Trocar** (na próxima parada, se houver troca e `s ≥ 0`): sai o atacante que desceu, entra o reserva natural da posição vaga (`Opcional`).
3. **Postura**: `s > 0` → `Defensiva` (e 3.3.3 segue valendo); `s = 0` → `Equilibrada`; `s < 0` → mantém e segue 3.3.3.
4. Contra 10 (o adversário perdeu um): `s ≤ 0` → +1 nível de postura.

### 3.4 Contratação por carência de posição

Troca a contagem por setor por uma cobertura por **grupo de posição**, em meios jogadores (`Natural` = 2, `Boa` = 1, demais = 0), contando cada atleta uma vez por grupo:

| Grupo | Posições | Mínimo (meios) | Ideal (meios) |
|---|---|---|---|
| Goleiro | GOL | 4 (2 goleiros) | 6 |
| Zaga | ZAG | 6 | 8 |
| Lateral direito | LD, ALA | 2 | 4 |
| Lateral esquerdo | LE, ALA | 2 | 4 |
| Volante | VOL | 3 | 4 |
| Meio | MC, MEI | 5 | 8 |
| Pontas | PD, PE | 3 | 6 |
| Centroavante | CA, SA | 3 | 6 |

- **Carência** = o grupo com maior `mínimo − cobertura` (abaixo do mínimo) ou, sem nenhum, com maior `ideal − cobertura`; empate pela ordem da tabela (goleiro primeiro). Sem carência nenhuma, não sorteia setor: a IA só compra se o alvo for mais forte que o pior titular do grupo dele. Implementado (passo 7): sem alvo no mercado para o grupo carente, a IA tenta o próximo da mesma ordem e, por último, o reforço de qualquer grupo mais forte que o pior natural dele (sem isso, no pack mini todos os clubes ficavam presos às pontas e o mercado parava); o "pior titular" é o natural mais fraco do grupo no elenco.
- **Alvo**: atleta cuja posição natural está no grupo carente (substitui o filtro `a.setor == setor`, `ia.rs:162`).
- **Venda e dispensa**: a IA não vende, não empresta e não dispensa um atleta se a saída deixar algum grupo abaixo do mínimo (protege o último goleiro).

### 3.5 Onde cada regra mora e os testes que a provam

| Regra | Lugar | Quem usa | Teste (nome sugerido, no módulo indicado) |
|---|---|---|---|
| Matriz e emergência (dado) | `PlayerRulesDef.compatibilidade`, `perda_emergencia_bps` (`crates/rules/src/player_rules.rs`); valores em `data/*/regras/jogadores.ron` | todos | `pack validate`: `compatibility_matrix_is_well_formed` (diagonal 0, GOL só com GOL, LD/LE e PD/PE espelhados) em `crates/pack/tests/pack.rs` |
| `perda_bps`, `classe` | novo `crates/core/src/tactics/posicoes.rs`; `forca_efetiva_posicao` (`player.rs:226`) passa a usar `perda_bps` | todos | `defender_in_goal_is_emergency_and_keeper_only_keeper`, `adapted_beats_matrix_when_lower`, `matrix_replaces_flat_improvised_loss` |
| `melhor_para` | `posicoes.rs` | `tirar_melhor` (`tactics.rs:622`), `melhor_reserva` (`inbox.rs:246`), `sugestao_rodizio`, `ajustar`, `definir_tatica`, `aplicar_tatica_portavel`, sugestões do auxiliar | `optional_never_picks_keeper_for_outfield`, `class_beats_strength` (volante fraco antes de centroavante forte na zaga), `obligatory_falls_back_to_bad_but_not_keeper`, `empty_goal_takes_best_outfield_in_goal` |
| Remanejamento | `posicoes.rs::troca_com_remanejamento` | auxiliar, política padrão | `left_back_injury_moves_wing_back_down_and_brings_winger` |
| Escalação por escassez e banco por setor | `autoescalar`, `inscrever` (`tactics.rs:647`, `:1029`) | IA, escalação automática do usuário | `auto_lineup_never_puts_keeper_on_the_line`, `scarce_left_back_is_kept_for_left_back`, `bench_has_keeper_and_one_per_sector`; `ajustar` com `empty_goal_fallback_is_best_in_goal` |
| Formação e postura pré-jogo da IA | `tactics.rs::escolher_formacao_ia`, `postura_pre_jogo` chamados por `escalar_automatico` | IA | `ai_uses_preferred_formation_when_squad_fits`, `ai_without_wing_backs_avoids_three_at_the_back`, `ai_away_underdog_defends`; hash estável na mesma semente |
| Política ao vivo: cansaço, amarelo, placar, expulsão | `inbox.rs::politica_padrao` com `Motivo::{Amarelo, Placar, Expulsao}`; gatilhos em `match_sim/minute.rs` e `laws.rs::retirar` | IA e delegação do usuário | `tired_defender_not_replaced_by_keeper`, `losing_at_60_swaps_holder_for_attacker_and_raises_posture`, `winning_at_75_closes`, `red_card_defender_pulls_a_forward_back`, `keeper_sent_off_brings_reserve_keeper_off_an_attacker`, `never_without_keeper` (propriedade: em 500 partidas simuladas, sempre exatamente um `Position::Gol` em campo); `match_step` 1×N = Fim continua com o mesmo hash |
| Carência por grupo, venda e dispensa protegidas | `mercado/ia.rs::carencia`, filtros de venda e `excesso` | IA do mercado | `ai_with_no_left_back_buys_left_back`, `ai_never_sells_its_last_keeper`, `excess_release_skips_minimum_groups` |
| Sugestões do auxiliar | `core::tactics::sugestoes(world, clube, &Escalacao)` e `core::match_sim::sugestoes_ao_vivo(estado, lado)`, expostas em `TacticsBoardView` e na view ao vivo como `Vec<SuggestionDto { out, inn, move_to, reason, class }>` | `game/src/screens/lineup.rs` só desenha | engine: `tactics_view_never_suggests_keeper_for_defender` (o caso do pedido); `game/`: o `best_for` sai, o teste de view do `game/` confere só a exibição |
| Limiar de cansaço único | `RegrasTatica::condicao_rodizio` (`padrao.ron:176`) lido pelo core; `CONDICAO_DE_CANSACO` (`inbox.rs:17`) e `TIRED` (`lineup.rs:12`) removidos | todos | coberto pelos testes acima |

---

## Plano de implementação

1. **Dados**: adicionar `compatibilidade` e `perda_emergencia_bps` a `PlayerRulesDef` e aos `jogadores.ron` (`sample`, `mini`), com validação no `pack validate`.
2. **Core, funções base**: módulo `tactics/posicoes.rs` com `perda_bps`, `classe`, `melhor_para` e remanejamento; `forca_efetiva_posicao` passa a usar a matriz. Testes da seção 3.5.
3. **Corrigir o P1 primeiro**: `sugestoes` no core, exposta nas views da Tática e ao vivo; `game/src/screens/lineup.rs` deixa de calcular (`best_for` some). Teste do caso goleiro-por-zagueiro.
4. **Escalação**: `tirar_melhor`, `autoescalar` (escassez), `inscrever` (banco por setor), `ajustar` (gol vazio) e `sugestao_rodizio` usando `melhor_para`.
5. **Política ao vivo**: `melhor_reserva` → `melhor_para`; motivos `Amarelo`, `Placar`, `Expulsao`; mudança de postura da IA por `mudar_tatica`; teste de propriedade "sempre um goleiro".
6. **IA pré-jogo**: formação preferida/escolhida e postura por força e mando.
7. ~~**Mercado**: carência por grupo de posição; venda e dispensa protegidas.~~ Feito (frente P3, `mercado/ia.rs`): a venda forçada da crise (`gestao/financas.rs`, story 10.8) não é protegida, porque é a diretoria que vende, não a IA do mercado.
8. **Fechamento**: `./scripts/gates.sh`, subir `FORMAT_VERSION` uma vez e regenerar os saves dourados no merge; tirar o P1 e o item de "mudança tática da IA ao vivo" (P3) de `Docs/pendencias.md`.
