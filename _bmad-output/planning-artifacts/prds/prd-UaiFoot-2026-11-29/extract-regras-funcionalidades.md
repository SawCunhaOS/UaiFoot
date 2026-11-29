# Extração para PRD — "Sucessor do Brasfoot — Regras e Funcionalidades"

- **Fonte:** `Docs/Sucessor do Brasfoot — Regras e Funcionalidades.md` (29/11/2026, autor: Samuel Gonçalves Cunha)
- **Observação de nome:** o documento usa o codinome provisório **"Prancheta"**; o projeto hoje se chama **UaiFoot**. O próprio documento lista "Nome definitivo do jogo" como tarefa aberta.
- **Legenda:** **[DECISÃO]** = afirmado como regra/escolha fechada · **[IDEIA/OPÇÃO]** = exemplo, opção configurável ou formulação aberta ("ex.:", "pode", "como opção") · **[LACUNA]** = não tratado no documento · **[INCONSISTÊNCIA]** = trechos que se contradizem.
- Citações entre aspas preservam a redação do autor.

---

## 1. Visão e posicionamento

- "Manager de futebol leve e rápido, no espírito do Brasfoot, com interface moderna e um mundo que vive sozinho: clubes da IA negociam, contratam e demitem enquanto o tempo passa." **[DECISÃO]**
- Stack declarada: "Core em Rust, interface em Tauri + React, Windows e Linux, código no GitHub sem distribuição de dados reais." **[DECISÃO]**
- Posicionamento vs. Brasfoot: "O sucessor cobre todos os recursos conhecidos do Brasfoot e amplia a maioria" (tabela comparativa na §14).

### Pilares **[DECISÃO]**
1. **Rápido:** "uma temporada inteira joga-se em minutos; nenhuma tela exige mais de 2 cliques para avançar."
2. **Vivo:** "o mundo gera notícias, rumores e transferências o tempo todo, não só as do jogador."
3. **Aleatório e justo:** "depois do primeiro dia, tudo é sorteado a partir de uma seed, com peso para reputação e orçamento, mas sempre com espaço para zebras."
4. **Editável:** "dados em packs abertos, com editor, para a comunidade criar ligas e elencos."
5. **Infinito:** "aposentadorias e regens mantêm o mundo saudável por dezenas de temporadas."

## 2. Público-alvo

- **[LACUNA]** Não há seção de público/personas. Indícios implícitos: fãs do Brasfoot; foco no futebol brasileiro; "para quem quer jogar rápido" (escalação automática); comunidade que cria packs (editor); jogadores que valorizam desafios com seed ("útil para bugs e desafios").

## 3. Modos de jogo

- **Carreira de técnico** (modo principal): jogador é sempre o técnico, começa sem clube e escolhe entre propostas. **[DECISÃO]**
- **Modo livre opcional:** "permite escolher qualquer clube, sem avaliação." **[DECISÃO]** (opcional para o jogador)
- **Clube + seleção simultâneos** via convite. **[DECISÃO]**
- **"Novo jogo com a mesma seed"** reproduz o mundo exatamente. **[DECISÃO]**
- Multiplayer: **fora do escopo por enquanto**. **[DECISÃO]**
- **[LACUNA]** Sem modo sandbox/desafio formal, nem modo "simular temporada" descrito como modo (apenas citado como carregamento longo com progresso).

## 4. Mundo, dados e aleatoriedade

| Vem do pack (fixo) | O jogo gera (aleatório por seed) |
| --- | --- |
| Países, clubes, divisões | Calendário, ordem das rodadas, sorteios de copa |
| Formato de cada competição | Resultados de todas as partidas |
| Elencos, idades, posições | Evolução, lesões, aposentadorias, regens |
| Contratos e valores iniciais | Transferências e renovações da IA |
| Finanças e reputação iniciais | Crises, trocas de técnico, mudanças de reputação |

"O pack de dados é só a foto do início da temporada; a partir do primeiro dia, o mundo segue o próprio caminho."

**Regras [DECISÃO]**
- Cada save guarda uma seed mestre; cada partida usa seed derivada (seed do save + ID da partida), "para o resultado não depender da ordem das threads".
- Aleatório com peso: reputação, orçamento e qualidade do elenco puxam probabilidades, sem eliminar zebras.
- Pack novo (ex.: temporada 2027) vale só para novos jogos; saves antigos continuam no mundo deles.
- Mudanças de regulamento já anunciadas entram no pack; depois do último formato conhecido, cada competição repete esse formato todo ano.
- Packs gerados por `data-builder` offline (openfootball, Wikidata, transfermarkt-datasets) ficam **fora do Git**; o repositório só traz um **pack fictício de exemplo**.

## 5. Partidas (motor)

### 5.1 Simulação **[DECISÃO]**
- Cada partida é máquina de estados minuto a minuto; todas as partidas da rodada avançam juntas, em paralelo.
- 90 ticks + acréscimos sorteados (1–6 min por tempo); prorrogação e pênaltis em mata-mata.
- A cada tick: posse disputada por meio-campo, chance criada por ataque vs defesa, finalização vs goleiro.
- Força efetiva = atributos dos titulares × encaixe tático × moral × condição física × fator casa.
- Eventos: gol, assistência, amarelo/vermelho, lesão, pênalti, gol contra, defesa difícil.
- **Calibragem alvo:** média de **2,8 a 3,3 gols por jogo** ("acima do futebol real de propósito"); mandante vence **cerca de 45%**.

### 5.2 Zebras e aleatoriedade **[DECISÃO]**
- "A força do time define a probabilidade, nunca o resultado."
- Cada lance sorteado (posse, chance, finalização, defesa), ponderado pelos atributos.
- Fatores do dia por partida: jogador inspirado/apagado (atributos **até ±10%**), dia do goleiro, bola na trave, desvio, erro de arbitragem (pênalti, cartão).
- Aumentam zebra: favorito poupando titulares, cansaço por sequência, gramado ruim, viagem longa, jogo único de mata-mata, excesso de confiança do grande.
- **"Jogo da vida":** time pequeno ganha bônus de moral contra grandes, maior em Copa do Brasil e clássicos regionais.
- **"Sem roteiro":** sem resultado garantido, limitador nem ajuste para equilibrar campeonatos.
- **Calibragem com diferença grande de força:** favorito vence **~55–60%**, empata **~20%**, perde **20–25%**; "de propósito mais caótico que o futebol real".
- **Teste estatístico:** 10 mil partidas favorito x azarão devem cair nessa faixa.
- Reproduzível por seed da partida.

### 5.3 Regras de jogo **[DECISÃO]**
- 5 substituições em até 3 paradas (+1 na prorrogação).
- 2 amarelos = vermelho; suspensão automática por vermelho e por acúmulo de 3 amarelos.
- Expulso não é substituído; time com menos de 7 em campo perde por W.O.

### 5.4 Arbitragem (Leis IFAB 2026/27, em vigor desde 1º/07/2026) **[DECISÃO]**
- Árbitro pode errar; VAR corrige parte dos erros.
- Árbitro como entidade: precisão, rigor com cartões, condicionamento; escalado por competição; recebe nota. Precisão = chance de erro por lance.
- Goleiro segurando a bola demais → escanteio ao adversário (limite configurável no pack, padrão **8 s**).
- Lateral/tiro de meta retardados → contagem de **5 s**; lateral passa ao adversário, tiro de meta vira escanteio.
- Jogador atendido em campo (ou cuja lesão parou o jogo) fica **1 minuto** fora após reinício.
- Substituído tem **10 s** para sair; se demorar, substituto só entra na primeira paralisação após 1 minuto.
- Bola ao chão vai ao time que teria a posse.
- Vantagem em chance clara que resulta em gol → infrator sem cartão.
- Amistosos de seleção: até **8** substituições, ou até **11** com acordo.
- Técnico pode levar amarelo/vermelho; expulso, o auxiliar comanda e o técnico cumpre suspensão.

### 5.5 Protocolo do VAR **[DECISÃO]**
- Revisa só erro claro e óbvio ou lance grave não visto em: gol (inclui impedimento e falta no início da jogada), pênalti, vermelho direto, identidade errada.
- Novidades 2026/27: segundo amarelo claramente errado, identidade errada do punido e, **como opção da competição**, escanteio claramente errado **[IDEIA/OPÇÃO por competição]**.
- Fluxo: checagem silenciosa em todo lance revisável; decisão factual (impedimento, bola fora) corrigida direto; subjetiva gera revisão no monitor.
- Impedimento semiautomático no Brasileirão a partir de 2026.
- Tempo de checagem entra nos acréscimos; narração mostra "VAR em análise" e o resultado.
- VAR e impedimento semiautomático **ativos por padrão em todas as competições**; pack pode desligar por competição; sem VAR, erros ficam como estão.
- Regras ficam em dados, para atualizar a cada nova edição das Leis da IFAB.

### 5.6 Substituições (detalhe) **[DECISÃO]**
- Até 5 por jogo em competições oficiais; em amistosos, limite configurável.
- Máx. 3 paradas; várias trocas na mesma parada contam como uma; trocas no intervalo não contam.
- Prorrogação: +1 substituição e +1 parada.
- Quem saiu não volta; suspensos, lesionados e não inscritos não entram.
- Lesão sem trocas disponíveis deixa o time com 10.
- Jogo pausa sozinho no intervalo e em toda lesão que exige troca; tela mostra contador de trocas e paradas.

### 5.7 Notas da partida (estrelas) **[DECISÃO]**
Nota de **0,5 a 10, em meias estrelas**, calculada pelos lances; tela de fim de jogo mostra o cálculo.

| Item | Pontos |
| --- | --- |
| Base | 5,5, com +0,5 a cada 5 pontos de força acima de 72 (−0,5 a cada 5 abaixo) |
| Gol / assistência / sofreu pênalti | +1,5 / +1,0 / +0,5 |
| Finalização no alvo, desarme, corte | +0,25 cada |
| Passe que organiza a jogada, cruzamento, falta sofrida | +0,1 cada |
| Defesa do goleiro | +0,5 |
| Gol sofrido | goleiro −0,5; defensores −0,25 |
| Pênalti perdido / falta cometida | −1,0 / −0,1 |
| Amarelo / expulsão / gol contra | −0,5 / −2,0 / −1,5 |
| Resultado | vitória +0,5, derrota −0,5 para todos que jogaram |
| Cansaço | terminar com menos de 40% de condição: −0,5 |

- Menos de 15 minutos sem participar de lance → sem nota (s/n).

**Bonificação pelas estrelas [DECISÃO]**
- Nota ≥ 8: moral sobe um nível e entra na seleção da rodada.
- Craque do jogo (maior nota): moral sobe e recebe o dobro do bicho.
- Nota ≤ 4: moral cai.
- Média da temporada (mínimo 10 jogos) define craque e seleção do campeonato, pesa no valor de mercado e nas convocações.
- Jogadores até 23 anos com média ≥ 7 evoluem mais rápido.

### 5.8 Escudo e uniformes **[DECISÃO]**
- Cada clube tem escudo e dois uniformes **gerados pelo pack a partir das cores do clube**; aparecem no placar, outros jogos da rodada, tabelas e fichas; no campo, camisa do clube e número.

### 5.9 Rodada ao vivo **[DECISÃO]**
- Todos os jogos da rodada com placares mudando juntos; narração em texto do jogo do jogador.
- Velocidade ajustável e "pular para o resultado" (motor calcula tudo, UI só reproduz eventos).
- Intervenções no intervalo e pausas: substituição, tática e postura (atacar, segurar, equilibrar).

## 6. Competições (foco Brasil)

**[DECISÃO]** O MVP traz todas as competições nacionais do Brasil com regulamentos de 2026 e mudanças anunciadas para 2027, "ano-base do pack inicial": Séries A a D, Copa do Brasil, três copas regionais, Supercopa Rei e 27 estaduais. **Continentais e seleções ficam para fases seguintes** (ver inconsistência na §17).

### 6.1 Série A
- 20 clubes, turno e returno, 38 rodadas; campeão por pontos; 4 últimos caem.
- Libertadores: 1º–4º fase de grupos; 5º fase prévia; 8 seguintes à Sul-Americana.
- Finalistas da Copa do Brasil já no G5 → vagas passam para a tabela (G6, G7…).
- Classificado rebaixado perde a vaga, repassada pela tabela.
- Desempate: vitórias, saldo, gols pró, confronto direto, menos vermelhos, menos amarelos, sorteio.
- Inscrição: teto de 50 atletas; quem troca de clube dentro da Série A só pode ser inscrito com no máximo 12 jogos na competição; até 8 trocas na lista.

### 6.2 Série B
- 20 clubes, 38 rodadas pontos corridos; 1º e 2º sobem direto.
- Playoff 3º–6º (3º x 6º, 4º x 5º), ida e volta, por mais 2 vagas.
- 4 últimos caem para a C. Sem pausa durante a Copa do Mundo.

### 6.3 Série C
- 1ª fase: 20 clubes turno único (19 rodadas); 8 melhores avançam; 2 últimos caem.
- 2ª fase: 2 quadrangulares de 4; 2 primeiros de cada sobem.
- Final: líderes dos quadrangulares, ida e volta; pontuação zerada a cada fase.
- Campeão vai à 3ª fase da Copa do Brasil do ano seguinte.
- Transição: 24 clubes em 2027 e 28 a partir de 2028 (2 grupos de 14, 6 rebaixados). "O jogo deve aplicar essa expansão nas temporadas simuladas." **[DECISÃO]**

### 6.4 Série D
- 1ª fase: 96 clubes em 16 grupos regionalizados de 6; 4 melhores de cada avançam; grupos com no máximo 3 clubes do mesmo estado.
- Mata-mata: 2ª fase (32 confrontos), 3ª fase, oitavas e quartas em ida e volta; os 32 da 3ª fase ficam na D do ano seguinte.
- Acesso: 6 vagas — 4 semifinalistas sobem; 4 eliminados nas quartas jogam playoffs por mais 2.
- Campeão vai à 3ª fase da Copa do Brasil seguinte.
- Entrada: rebaixados da C, vagas de estaduais e copas, remanescentes da D e Ranking CBF.

### 6.5 Copa do Brasil
126 clubes, 9 fases eliminatórias; Série A entra na 5ª fase.

| Fase | Clubes | Quem entra | Formato |
| --- | --- | --- | --- |
| 1ª | 28 | 28 piores do Ranking CBF | Jogo único |
| 2ª | 88 | 74 ranqueados + 14 da 1ª fase | Jogo único |
| 3ª | 48 | 44 da 2ª + campeões Série C, Série D, Copa Verde, Copa do Nordeste | Jogo único |
| 4ª | 24 | Classificados da 3ª | Jogo único |
| 5ª | 32 | 12 da 4ª + 20 da Série A | Ida e volta |
| Oitavas | 16 | Classificados | Ida e volta |
| Quartas | 8 | Classificados | Ida e volta |
| Semifinal | 4 | Classificados | Ida e volta |
| Final | 2 | Classificados | Jogo único em sede neutra |

- Mando por sorteio nos jogos únicos; empate (jogo único ou agregado) vai direto aos pênaltis, sem gol fora.
- Sorteio das oitavas em pote único, sem restrição.
- Final em sede neutra escolhida antes pela CBF (2026: Mané Garrincha).
- Campeão → fase de grupos da Libertadores e Supercopa; vice → fase prévia.
- Premiação crescente por fase, cerca de **R$ 500 mi no total e R$ 78 mi ao campeão**.
- **Como o jogo aplica [DECISÃO]:** pack traz pontuação oficial do Ranking CBF mais recente (2027 no pack inicial), recalculada no fim de cada temporada simulada com a fórmula da CBF ("metodologia oficial a levantar"); vagas da 3ª fase vêm dos campeões simulados; **a partir de 2027 entra o campeão da Copa Sul-Sudeste, com a copa subindo para 128 clubes**; jogos no meio da semana afetam condição e forçam rodízio; desempate, vagas e formato ficam no pack.

### 6.6 Copas regionais
- Rodam de 25/03 a 07/06, até 10 datas; não aceitam clubes em torneios da Conmebol. Campeão vai à 3ª fase da Copa do Brasil seguinte.
- **MVP [DECISÃO]:** clubes classificados para Conmebol ficam com essas datas vazias.

| Copa | Clubes | Formato |
| --- | --- | --- |
| Copa do Nordeste | 20 | 4 grupos de 5, jogos cruzados (A x B, C x D) turno único; 2 por grupo nas quartas (jogo único); semi e final ida e volta, volta na casa da melhor campanha |
| Copa Verde | 24 | Conferências Copa Norte e Copa Centro-Oeste (com Espírito Santo); campeões das duas decidem |
| Copa Sul-Sudeste | 12 | 2 grupos de 6, cada clube joga contra o outro grupo turno único; 2 por grupo nas semis; semi e final ida e volta |

### 6.7 Supercopa Rei
- Jogo único abrindo a temporada, campeão brasileiro x campeão da Copa do Brasil, campo neutro; se o mesmo clube ganhar as duas, adversário é o vice do Brasileirão.

### 6.8 Estaduais
- 27 estaduais, de 11/01 a 08/03, máx. 11 datas (Paulista usa 12).
- Cada federação define formato e vagas na Copa do Brasil; estaduais distribuem vagas na Copa do Brasil, Série D e copas regionais.
- Série A joga estadual junto com início do Brasileirão: rodízio vira decisão importante.
- No jogo: 27 estaduais no pack com formato real do ano do pack (2027 no pack inicial), "levantado antes do MVP".

### 6.9 Calendário integrado (datas de 2026)

| Período | Competições |
| --- | --- |
| Janeiro | Supercopa Rei, estaduais, início da Série A (28/01) |
| Fevereiro a março | Estaduais, Série A, fases iniciais da Copa do Brasil; Série B a partir de 21/03 |
| Abril a junho | Séries C e D (a partir de 5/04), copas regionais, 5ª fase da Copa do Brasil |
| Julho a dezembro | Séries A a D até o fim, mata-mata da Copa do Brasil, final em 6/12 |

- Em anos de Copa do Mundo, a Série A para; a Série B não.

### 6.10 Datas e avanço do tempo **[DECISÃO]**
- **Rodada concentrada:** cada rodada/fase acontece inteira numa única data; competições diferentes em datas diferentes (ex.: A no domingo, Copa do Brasil na quarta, D no sábado — exemplo).
- Rodada ao vivo mostra todos os jogos da rodada do técnico, "como no Brasfoot".
- Mundo simulado todo dia: motor avança dia a dia e simula todas as partidas de todas as competições de cada data.
- "Avançar até o próximo jogo": pula para a próxima data do clube (ou seleção); demais jogos aparecem prontos no feed e tabelas.
- Paradas no caminho: avanço para se surgir evento interruptor (proposta pelo titular, ultimato, convite de seleção, pedido de jogador).

## 7. Jogadores

Atributos de **1 a 99**, potencial oculto e estados diários. **[DECISÃO]**

| Grupo | Atributos |
| --- | --- |
| Técnicos | Finalização, passe, drible, cruzamento, desarme, cabeceio |
| Físicos | Velocidade, resistência, força |
| Mentais | Posicionamento, decisão, liderança, temperamento |
| Goleiro | Reflexo, posicionamento, saída do gol |
| Estado | Moral, condição física, forma recente, lesão |

- **Evolução:** curva por idade — sobe até ~27, estabiliza até ~30, cai depois; variação aleatória por jogador. Minutos jogados, nível da liga e estrutura de treino aceleram/freiam rumo ao potencial. Posição principal e secundárias; fora de posição reduz rendimento.
- **Lesões:** risco cresce com condição baixa e sequência de jogos; duração de dias a meses.
- **Moral:** sobe com vitórias e titularidade; cai com banco, salário atrasado ou proposta recusada.
- **Ciclo de vida:** aposentadoria provável a partir dos 33, mais cedo com queda de rendimento. Regens anuais por clube, em quantidade e qualidade proporcionais à estrutura de base; nomes gerados por listas de nome/sobrenome por nacionalidade.
- **Características (vindo do Brasfoot):** até 2 de uma lista de 10 (ex.: finalizador, cabeceador, driblador, armador, marcador, veloz, cobrador de falta, líder, muralha, pegador de pênalti — lista dada como "ex."), com bônus em lances específicos.
- **Treino:** foco de treino do elenco e de jogadores (técnica, físico, tática, finalização); acelera aquele grupo; foco físico eleva risco de lesão.
- **Numeração:** técnico define número; jogador pode pedir número e ficar insatisfeito se não ganhar.

## 8. Táticas e escalação

"Profundidade sem virar planilha."
- **Formações:** 4-4-2, 4-3-3, 4-2-3-1, 3-5-2, 5-3-2, 4-5-1 "e variações".
- **Postura:** retranca, defensiva, equilibrada, ofensiva, tudo ao ataque.
- **Estilo:** marcação (alta/média/baixa), toque curto ou bola longa, contra-ataque.
- **Funções-chave:** capitão, batedor de pênalti, de falta e de escanteio.
- **Encaixe:** formação contra formação dá bônus/ônus pequeno (ex.: 3 zagueiros contra 2 atacantes).
- **Escalação automática:** melhor time pela condição atual.
- **Rodízio:** sugestão de poupar quem está abaixo de 70% de condição.

### Posições em campo
- Campo em grade (**ex.: 5 faixas × 6 de profundidade** — dimensão dada como exemplo **[IDEIA/OPÇÃO]**); cada titular numa célula, arrastar e soltar.
- A célula define a posição real (lateral avançado vira ala; volante recuado vira terceiro zagueiro).
- Posições: GOL, ZAG, LD, LE, ALA, VOL, MC, MEI, PD, PE, SA, CA.
- Familiaridade por posição: natural / adaptado / improvisado → perda de 0% / ~10% / ~25%.
- Função por jogador (ex.: zagueiro construtor, volante marcador, meia armador, centroavante pivô).
- Instruções individuais: subir ao ataque, ficar na defesa, marcar adversário específico.
- **Posicionamentos diferentes com e sem bola: fase seguinte, fora do MVP. [DECISÃO]**

## 9. Mercado e contratos

"O mercado é o coração do 'mundo vivo'."
- **Janelas:** duas por ano (início de temporada e meio do ano); fora delas, só jogadores sem contrato. Pré-contrato nos últimos 6 meses. Limite de inscritos por competição e de estrangeiros por clube **configurável no pack**.
- **Tipos:** compra definitiva, empréstimo (com/sem opção de compra), troca, jogador livre; percentual de revenda e parcelamento.
- **Negociação interativa:** (1) proposta ao clube: valor, parcelas, bônus; (2) resposta com prazo: aceita, recusa ou contraproposta; (3) proposta ao jogador e empresário: salário, duração, luvas, multa rescisória; (4) empresário com personalidade (ganancioso, leal, apressado).
- **Contratos:** salário, duração, multa rescisória, bônus por gol/jogo/título, cláusula de aumento; alertas automáticos 12 e 6 meses antes do fim; insatisfeito pode pedir para sair ou forçar venda.
- **IA dos clubes:** avalia carências por posição, idade do elenco e orçamento, e faz propostas; rumores gerados antes de parte das negociações, podendo não se confirmar.
- **Juniores de outros clubes:** contratação de jovens da base alheia, com compensação de formação.

## 10. Finanças, patrocínio e estádio

"O caixa é a principal restrição do jogador: gastar demais leva a salários atrasados, moral baixa e demissão."

| Receitas | Despesas |
| --- | --- |
| Bilheteria (público × preço) | Folha salarial |
| Direitos de TV por divisão e posição | Compras e luvas |
| Patrocínio, renovado por reputação | Manutenção de estádio e CT |
| Premiação de competições | Juros de dívida |
| Venda de jogadores | Obras de estrutura |

- Orçamento de transferências e teto salarial definidos pela diretoria a cada temporada.
- Preço do ingresso ajustável; público depende de preço, fase, rival e capacidade.
- Estrutura evolutiva: estádio, CT e base, obras que levam meses.
- Saldo negativo prolongado → atraso salarial, venda forçada e, no limite, transfer ban.
- Relatório financeiro mensal com histórico. Valores: dados públicos (balanços, cotas de TV, premiações) onde houver; estimativa por divisão no resto.

### Patrocinadores
| Cota | Pagamento fixo | Bônus típicos |
| --- | --- | --- |
| Master (camisa) | Mensal, o maior valor | Título, vaga na Libertadores, não cair |
| Material esportivo | Anual + percentual de vendas | Fase da Copa do Brasil, título |
| Secundárias (manga, costas, calção) | Mensal | Posição final na tabela |
| Naming rights do estádio | Anual, contrato longo | Público médio acima de uma meta |

- Propostas por reputação, divisão e campanha; aceitar, recusar ou negociar valor e duração.
- Tela mostra por contrato: fixo, bônus de cada meta, já pago, falta conquistar. Metas no painel inicial (ex.: "terminar no G5 rende bônus de R$ 4 mi").
- Multa por rescisão antecipada e saída automática em caso de rebaixamento.

### Estádio ("como no Brasfoot, mas com mais controle")
- Capacidade por setor: arquibancada, cadeiras, camarotes, visitante — preço próprio cada.
- Preço por setor e por competição (ex.: mais caro em clássico/mata-mata); sócio-torcedor com desconto e público garantido.
- Obras: ampliação, cobertura, gramado, iluminação, camarotes; custo, prazo em meses, pode reduzir capacidade durante a obra.
- Gramado: qualidade cai com jogos seguidos e chuva; ruim aumenta lesões e reduz rendimento técnico.
- Manutenção mensal proporcional ao tamanho; sem ela, perde qualidade e público.
- Fator casa cresce com público e lotação.
- Exigências: capacidade mínima e iluminação para Série A e mata-mata; sem elas, joga em estádio emprestado e perde renda.
- Aluguel do estádio para outros clubes e eventos fora de datas de jogo.

## 11. Base e staff

- Regens anuais (ver §7); **categoria de base sub-21** com elenco de juniores, promoção a qualquer momento e amistosos para testar.
- **Torneios amistosos:** pré-temporada e torneios de verão opcionais, com renda e ritmo.
- **Staff:** auxiliar técnico (comanda quando técnico expulso ou em conflito de agenda, usando o atributo dele); autonomia negociável sobre a "escolha da comissão técnica". **[LACUNA]** Não há sistema detalhado de staff (preparadores, olheiros, médicos etc.).
- **Ex-jogadores como técnicos:** aposentados podem virar técnicos da IA.

## 12. Carreira do técnico

### 12.1 Ficha inicial
- Dados: nome, idade, nacionalidade, estado natal (bônus de reputação com clubes da região).
- Passado como atleta: nenhum, amador, Série D/C, Série B, Série A ou seleção, com posição.
- Formação: licença CBF C, B, A ou Pro; licenças mais altas liberam clubes maiores.
- Estilo: ofensivo, equilibrado, defensivo, posse ou contra-ataque, e formação preferida.
- Atributos: **30 pontos** para distribuir.
- Pretensão: salário mínimo, ambição (projeto longo ou resultado rápido), preferência de região.
- Apresentação: texto livre, só exibido nas propostas, "sem efeito na simulação".
- Seleção-alvo opcional como objetivo; não começa nela, precisa ser convidado.
- Reputação inicial = passado + licença + atributos; sem passado → propostas da Série D e estaduais ("Começo na 4ª divisão ... como no modo demo do Brasfoot").

### 12.2 Atributos do técnico
| Atributo | Efeito |
| --- | --- |
| Tática | Bônus de encaixe da formação e das funções |
| Leitura de jogo | Eficácia de substituições e mudanças no intervalo |
| Motivação | Moral do elenco e reação após derrotas |
| Gestão de elenco | Satisfação dos reservas e menos conflitos |
| Desenvolvimento | Evolução de jovens e da base |
| Negociação | Valores em transferências, contratos e no próprio salário |

- Sobem com experiência (jogos, títulos) e cursos de licença (meses, com custo).

### 12.3 Propostas iniciais
1. Ficha gera reputação inicial.
2. Clubes sem técnico e reputação compatível avaliam: reputação, estilo vs perfil do clube, salário pedido vs orçamento, região.
3. Recebe **3 a 5 propostas** (clube, divisão, meta, salário, duração, multa, bônus, orçamento de transferências).
4. Aceitar, negociar (salário, duração, orçamento) ou recusar; recusar todas faz o tempo passar até a próxima leva.
5. Modo livre opcional (qualquer clube).

### 12.4 Clube e seleção simultâneos
- Convite quando cargo vaga (demissão, fim de ciclo de Copa, saída). Reputação mínima proporcional à força ("o Brasil só chama o topo do ranking"). Prefere técnicos do país, pode chamar estrangeiros. Outras seleções podem convidar (degrau rumo à seleção-alvo). Painel de progresso (reputação atual vs exigida, cargo ocupado?). Recusar reduz chance de novo convite daquela seleção por um período.
- Contratos: salários somados; metas, avaliação e confiança separadas (diretoria e federação). Demissão independente, mas ambas afetam reputação/ranking.
- Convocação em cada janela FIFA; convocados desfalcam clubes.
- Conflito de agenda: auxiliar comanda o clube.
- Convocar do próprio clube desfalca e gera reação de diretoria e torcida.
- Exclusividade: alguns clubes exigem cláusula, recusam técnico de seleção ou pagam menos (visível nas propostas).
- Competições: amistosos, Eliminatórias, torneio continental, Copa do Mundo, mesmo motor.
- **Dados [DECISÃO]:** jogadores que atuam fora do Brasil (inclusive brasileiros no exterior) são **gerados pelo jogo, com nomes fictícios por nacionalidade** e nível proporcional à força da seleção; evoluem, aposentam, têm regens, **sem simular as ligas de fora**.

### 12.5 Avaliação
- Nota 0–10 por partida e média por temporada, resultado vs esperado pela força dos elencos.
- Nota da temporada pesa: meta da diretoria, resultados vs expectativa, finanças, evolução de jovens.
- Confiança de diretoria e torcida em barras separadas; relatório de fim de temporada com nota, comentários e meta seguinte.

### 12.6 Diretoria, torcida e demissão (escalas 0–100)
| Fator | Diretoria | Torcida |
| --- | --- | --- |
| Resultados contra a meta | Alto | Médio |
| Sequência recente e clássicos | Médio | Alto |
| Finanças e orçamento respeitado | Alto | — |
| Relação com o elenco | Médio | Baixo |
| Estilo de jogo e ídolos escalados | Baixo | Alto |
| Preço do ingresso | — | Médio |

- Perfil da diretoria: paciente, exigente ou política (velocidade da queda).
- Torcida < 30: protesta, público cai, diretoria perde pontos toda semana.
- Crédito: título/acesso recente dá margem; primeiras **6 rodadas** de contrato protegidas, salvo goleadas em sequência.
- **Processo:** (1) Alerta < 50: reunião, notícia, meta curta (ex.: 4 pontos em 3 jogos); (2) Ultimato < 30: "os próximos 2 jogos decidem", feed noticia sondagens; (3) Demissão < 15 ou ultimato não cumprido: recebe multa e volta ao mercado.

### 12.7 Relação com o elenco (satisfação 0–100)
- Fatores: minutos vs status esperado (titular, rodízio, reserva), promessas, posição improvisada, resultados, salário vs colegas.
- Pedidos: aumento, renovação, ser negociado, rescisão. Gatilhos: jogar bem ganhando abaixo da média, sondagem, banco prolongado.
- Respostas: aceitar, negociar promessa (ex.: titular em 5 jogos), recusar, colocar à venda.
- Promessas registradas; descumprir derruba satisfação do jogador e dos amigos.
- Líderes espalham ou seguram insatisfação.
- Satisfação média dos titulares < 30 → moral cai e queixas à diretoria.
- Gestão de elenco reduz quedas.

### 12.8 Ranking de técnicos
- Todos (inclusive IA), ranking nacional mensal. Pontos por vitórias ponderadas (força do adversário, peso da competição), títulos, acessos, campanhas acima do esperado. Últimas 2 temporadas valem mais. Define reputação, salário de mercado e propostas. Prêmios: técnico do mês, do ano e revelação.

### 12.9 Contrato do técnico
- Salário, duração **1 a 4 anos**, multa nos dois sentidos, bônus por meta (título, acesso, vaga continental), orçamento mínimo de transferências.
- Autonomia negociável: comissão técnica e poder sobre contratações.
- Renovação proposta com nota boa; técnico pode pedir aumento. Pode pedir demissão pagando multa, salvo cláusula de saída.

### 12.10 Troca de clube e histórico
- Propostas durante (clubes que demitiram) e no fim da temporada. Sair no meio reduz reputação de fidelidade e pode exigir multa; clube atual pode negociar a multa. IA também demite/troca ("dança das cadeiras" no feed).
- Histórico: títulos, clubes, aproveitamento, nota média, ranking e recordes "ao longo das décadas"; pode trocar de seleção ao longo da carreira.

### 12.11 Premiações
- Artilheiro de cada competição rende prêmio ao clube; Bola de Ouro, seleção do campeonato e técnico do ano no fim da temporada.

## 13. Interface, feed e notificações

- **Telas principais:** Painel inicial (próximo jogo, tabela resumida, caixa, confiança, notícias); Elenco (ordenável/filtrável); Tática (arrastar e soltar); Mercado (busca, observados, negociações); Central de contratos; Rodada ao vivo, tabelas/chaves, finanças, histórico.
- **Feed do mundo:** timeline (transferências, rumores, demissões, lesões graves, recordes); ticker no rodapé; filtro por clube, competição, tipo.
- **Notificações:** alta prioridade interrompe o tempo (proposta por titular, demissão, contrato vencendo); baixa vai ao feed; jogador configura o que interrompe.
- **Editor:** times, jogadores e competições dentro do app, salvando no formato de pack aberto.
- **Navegação:** barra lateral fixa (Início, Caixa de entrada, Elenco, Tática, Partidas, Competições, Mercado, Clube [finanças, estádio, patrocínio, diretoria], Seleção [quando houver], Carreira); botão "Avançar" sempre visível com próximo compromisso ("Cruzeiro x Bahia, dom 14/03"); nomes clicáveis abrem fichas; voltar e histórico.
- **Regra dos 2 cliques:** toda ação comum a no máximo 2 cliques do Início. **[DECISÃO]**
- **Caixa de entrada:** tudo que pede decisão; ações diretas e prazo visível; vencido é respondido pela regra padrão. "O feed é para ler; a caixa de entrada é para decidir."
- **Tabelas/listas:** colunas escolhíveis, ordenação, filtros salvos ("zagueiros até 23 anos, contrato acabando"), observados; comparar 2 ou 3 jogadores; busca global Ctrl+K.
- **Novo jogo:** assistente em etapas (pack, ficha, opções do save, propostas iniciais); tutorial opcional e tooltips de atributos.
- **Partida ao vivo:** velocidade, pausa, pular, intervalo; VAR como lance destacado com tempo e decisão; placar dos outros jogos ao lado.
- **Atalhos:** Espaço avança, Esc volta, Ctrl+K busca, números alternam abas; lista com `?`.
- **Estados:** carregamentos longos com progresso; listas vazias explicam o porquê; ações irreversíveis (vender, rescindir, pedir demissão) pedem confirmação com resumo do efeito.

## 14. Comparação com o Brasfoot (posicionamento competitivo)

| Recurso | Brasfoot | Sucessor | Situação |
| --- | --- | --- | --- |
| Papel do jogador | Técnico e manager | Técnico com ficha, atributos, contrato | Ampliado |
| Força dos jogadores | Força que cai com a idade; desde 2018, técnica, passe e velocidade | Atributos técnicos, físicos, mentais, potencial oculto | Ampliado |
| Características | Até 2 de 10 | Adicionadas | Adicionado |
| Treino | Foco por habilidade | Adicionado | Adicionado |
| Táticas e improviso | Tática e posições improvisadas | Grade, funções, familiaridade | Ampliado |
| Mercado | Compra, venda, salário, numeração, juniores de outros clubes | Negociação interativa, IA entre si, numeração e juniores | Ampliado |
| Estádio | Ingresso, ampliação, capacidade real, sócio-torcedor | Setores, obras, gramado, manutenção, fator casa, sócio | Ampliado |
| Base | Sub-21, promover a qualquer hora, amistosos | Regens anuais, sub-21 e amistosos | Igual + regens |
| Demissão e propostas | Resultados atraem/derrubam | Confiança diretoria/torcida, etapas | Ampliado |
| Ranking | Técnicos e clubes, base Ranking CBF | Técnicos e Ranking CBF | Igual |
| Seleções | Dirigir, convocar, amistosos, eliminatórias de todos os países, Liga das Nações, ranking de seleções | Convite por reputação, todas as seleções | Igual + convite |
| Competições | Divisões 1–4, copa, estaduais configuráveis, Libertadores, Liga dos Campeões, ligas de outros países | Todo o calendário nacional de 2026 | Brasil completo; exterior depois |
| Torneios amistosos | Desde a 22-23 | Adicionados | Adicionado |
| Premiações | Artilharia, Bola de Ouro | Adicionadas | Adicionado |
| Editor | Times, jogadores, campeonatos | Editor de packs abertos | Igual |
| Patrocínio com bônus | Não citado | Cotas com bônus | Novo |
| Mundo vivo e feed | Não citado | IA negociando, feed, rumores | Novo |
| Satisfação do elenco | Não citado | Pedidos, promessas | Novo |
| Arbitragem e VAR | Não citado | Árbitro com atributos, Leis 2026/27, VAR | Novo |
| Plataformas | Windows e Android | Windows e Linux | Diferente |

Notas: "Ranking de clubes" do Brasfoot e "Liga das Nações / ranking de seleções" não aparecem explicitamente como recursos do sucessor apesar do status "Igual". **[LACUNA]**

## 15. Plataformas e forma

- **Windows e Linux** (desktop), Tauri + React sobre core Rust. **[DECISÃO]**
- Janela mínima **1366×768**, suporte HiDPI no Windows e Linux.
- MVP inicial é **CLI** (terminal), antes de qualquer interface. **[DECISÃO]**
- **Versão mobile: fora do escopo por enquanto** (Brasfoot tem Android; sucessor diverge). **[DECISÃO]**
- Partida em 2D: fora do escopo por enquanto. **[DECISÃO]**
- Idioma: **Português do Brasil no lançamento**; textos em arquivos de tradução para outros idiomas depois. **[DECISÃO]**

## 16. Requisitos não funcionais

### Desempenho
- Temporada inteira "em minutos"; dia cheio de Série D e estaduais chega a **~200 jogos** simulados em paralelo.
- Interface "nunca espera a simulação".
- Save sem pausa (cópia do estado serializada na thread de I/O).

### Arquitetura multithread **[DECISÃO]**
| Thread | Função | Ferramenta |
| --- | --- | --- |
| Interface | Tauri + React | Eventos do Tauri |
| Simulação | Pool para partidas e sistemas do mundo | `rayon` |
| I/O | Save, autosave, carregamento de packs | Thread dedicada |
| Comunicação | Comandos UI→core e eventos de volta | `crossbeam-channel` |

Ciclo diário (etapas em ordem, paralelas internamente): (1) partidas do dia com seed própria; (2) pós-jogo por jogador (lesões, moral, condição, notas, satisfação); (3) mercado da IA — intenções em paralelo, conflitos resolvidos em sequência por ordem de ID; (4) clubes (finanças, diretoria, torcida, estádio); (5) agregados por redução paralela (tabelas, Ranking CBF, ranking de técnicos); (6) feed ordenado por (hora, ID).

Regras de concorrência: ler em paralelo, escrever em lote; sem `Mutex` no core; RNG nunca compartilhado (derivado de seed + ID); ordem fixa por ID; data-builder paralelo.

Regras para o CLAUDE.md: proibido `static mut`, `unsafe` e RNG global; `Mutex`/`RwLock` no core só com justificativa escrita no PR; **teste obrigatório: mesma seed com 1 e N threads gera saves com o mesmo hash**.

### Determinismo e saves
- Mesma seed ⇒ mesmo mundo com 1 ou N threads.
- Save guarda seed mestre; autosave existe (thread de I/O).
- Saves antigos permanecem no mundo do pack original.
- **[LACUNA]** Formato do save, versionamento/migração e compatibilidade entre versões do jogo não descritos.

### Offline
- **[LACUNA]** Não declarado explicitamente; tudo indica jogo local/offline (packs locais, data-builder offline, multiplayer fora de escopo).

### Acessibilidade
- Tema claro/escuro; paleta segura para daltonismo, nada só por cor; escala de fonte; contraste mínimo AA; navegação completa por teclado.

### Qualidade / calibragem
- Média de gols 2,8–3,3; mandante ~45%; favorito 55–60/20/20–25; teste com 10 mil partidas.

## 17. Licenciamento, dados reais e IP

- **[DECISÃO]** "código no GitHub sem distribuição de dados reais"; repositório traz só pack fictício de exemplo; packs reais gerados localmente por `data-builder` offline a partir de openfootball, Wikidata e transfermarkt-datasets, **fora do Git**.
- **[DECISÃO]** Jogadores de fora do Brasil (e brasileiros no exterior) gerados com nomes fictícios.
- Escudos e uniformes **gerados pelo pack a partir das cores** (não usa escudos oficiais, implicitamente).
- Valores financeiros a partir de dados públicos + estimativa.
- **[LACUNA]** Não discute: direitos de nomes de clubes/jogadores reais, licenças/termos das fontes de dados (ex.: transfermarkt-datasets, Wikidata), marcas de competições (Brasileirão, Copa do Brasil, nomes comerciais), nem riscos de IP/marca do Brasfoot (o nome de trabalho era "Sucessor do Brasfoot"; o documento cita Brasfoot como referência e compara recursos, sem análise jurídica). Licença do código também não definida.

## 18. Monetização

- **[LACUNA]** Nenhuma menção a preço, modelo de negócio, doações ou loja. Única pista: código aberto no GitHub.

## 19. Escopo: MVP e fases (ordem do autor) **[DECISÃO]**

"O MVP prova o laço central no terminal antes de qualquer interface: jogar várias temporadas com todo o calendário nacional do Brasil."

1. **MVP (CLI):** motor de partida com seed; todas as competições nacionais (Séries A–D com acesso/rebaixamento, Copa do Brasil completa, Copa do Nordeste, Copa Verde, Copa Sul-Sudeste, Supercopa Rei, 27 estaduais); Ranking CBF; calendário integrado; ficha do técnico com propostas iniciais e seleção-alvo com convite por reputação (todas as seleções: amistosos, eliminatórias de todas as confederações, torneios continentais e Copa do Mundo); contrato, avaliação, demissão e ranking de técnicos; pack com **~160 clubes nacionais** + demais clubes dos estaduais; pack fictício; escalação e tática básicas; salvar e carregar.
   - **Pronto quando:** 10 temporadas sem erro; média de gols entre 2,8 e 3,3; save final idêntico com 1 e N threads.
2. **Mundo vivo:** evolução, lesões, aposentadorias, regens, finanças básicas.
   - **Pronto quando:** em 20 temporadas o nível médio das ligas se mantém estável.
3. **Mercado:** transferências, contratos, IA dos clubes, negociação interativa.
4. **Interface Tauri + React:** painel, elenco, rodada ao vivo, feed e notificações.
5. **Competições internacionais:** Libertadores, Sul-Americana e Recopa.
6. **Carreira do técnico e editor:** prêmios de técnico, cursos de licença, convites de seleções e editor de packs.
7. **data-builder:** pack real a partir de openfootball, Wikidata e transfermarkt-datasets.

**Fora do escopo por enquanto:** multiplayer, partida em 2D, sistema de conquistas, versão mobile.

## 20. Alternativas rejeitadas / divergências explícitas

- Calibragem realista rejeitada: gols e zebras "acima do futebol real de propósito" / "mais caótico que o futebol real".
- Sem roteiro/limitador/ajuste para equilibrar campeonatos ("Sem roteiro").
- Sem gol fora na Copa do Brasil (regra real adotada).
- Sem `Mutex`/`static mut`/`unsafe`/RNG global no core.
- Sem simular ligas estrangeiras (jogadores do exterior gerados).
- Android/mobile (plataforma do Brasfoot) não adotado; Windows + Linux.
- Dados reais não distribuídos no repositório.
- Seed por partida derivada (não sequencial) para não depender da ordem das threads.
- "As decisões em aberto foram fechadas; ficam as tarefas de levantamento." (o autor considera não haver decisões abertas)

## 21. Questões abertas, tarefas e inconsistências

### Tarefas de dados antes do MVP (do autor)
- [ ] Levantar o formato real de 2026 dos 27 estaduais e as vagas que cada um distribui.
- [ ] Levantar a pontuação e a metodologia oficial do Ranking CBF 2026.
- [ ] Pesquisar balanços, cotas de TV e patrocínios públicos e montar a estimativa por divisão.
- [ ] Definir as listas de nomes por nacionalidade para os jogadores gerados do exterior.
- [ ] Rodar os testes estatísticos de calibragem com as novas metas, mais caóticas.
- [ ] Nome definitivo do jogo (codinome atual: Prancheta) — agora UaiFoot.

### Inconsistências detectadas **[INCONSISTÊNCIA]**
1. **Seleções no MVP:** §Competições diz "Continentais e seleções ficam para fases seguintes", mas o MVP (CLI) inclui "seleção-alvo com convite por reputação (todas as seleções: amistosos, eliminatórias..., Copa do Mundo)", e a fase 6 também lista "convites de seleções".
2. **Ano-base do pack:** competições dizem ano-base 2027 ("2027 no pack inicial" para estaduais e Ranking CBF), mas as tarefas pedem formato dos estaduais **2026** e Ranking CBF **2026**; comparação diz "Todo o calendário nacional de 2026".
3. **Copa do Brasil:** 126 clubes (2026) vs 128 a partir de 2027 com Copa Sul-Sudeste; tabela de fases e 3ª fase listam só Série C, D, Copa Verde e Nordeste — mas a Copa Sul-Sudeste já existe em 2026 e o texto da seção de copas regionais diz "Cada campeão vai à 3ª fase".
4. **Carreira do técnico:** MVP inclui ficha, propostas, contrato, avaliação, demissão e ranking de técnicos; fase 6 é "Carreira do técnico e editor" (prêmios, cursos de licença, convites). A divisão é parcial, mas o rótulo confunde.
5. **Ordem de fases vs dependências:** finanças básicas só na fase 2, mas a demissão (MVP) depende de "Finanças e orçamento respeitado" e propostas mostram orçamento/salário; mercado só na fase 3, mas o MVP é o "mundo vivo" com IA negociando.
6. **Libertadores/Sul-Americana:** vagas G4/G5/8 seguintes definidas, mas competições continentais só na fase 5 — comportamento das vagas e das datas antes disso não especificado (exceto "datas vazias" nas copas regionais).
7. Regra dos 2 cliques aparece como "para avançar" (pilares) e como "do Início" para ações comuns (navegação).

### Questões em aberto (não respondidas no documento)
- Público-alvo e personas; monetização; licença do código.
- Riscos legais de nomes reais, marcas de competições, termos das fontes de dados e associação ao Brasfoot.
- Formato/versionamento de save e de pack; compatibilidade de saves entre versões.
- Comportamento offline/atualizações; requisitos mínimos de hardware; meta numérica de "temporada em minutos".
- Detalhes de staff (comissão técnica) além do auxiliar.
- Quantidade e dimensões finais da grade tática (5×6 é exemplo).
- Lista final das 10 características (dada como exemplo).
- Metodologia do Ranking CBF ("a levantar").
- Como tratar as ligas/clubes estrangeiros nas competições continentais (fase 5) se as ligas de fora não são simuladas.
- Sistema de conquistas (fora do escopo "por enquanto").
