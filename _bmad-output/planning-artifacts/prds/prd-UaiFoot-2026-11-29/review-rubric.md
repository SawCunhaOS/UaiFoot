# PRD Quality Review — UaiFoot

## Overall verdict
Para um projeto hobby, o PRD é bom: tem tese clara (manager brasileiro rápido, caótico por seed, mundo vivo), decisões firmes e registradas, NFRs com números reais e marcos com critério de pronto. Os riscos estão em três pontos: o marco 0.1 promete jornadas (UJ-5 "simula décadas") e um "mundo vivo" que só existem a partir do 0.2–0.3; a delegação ao doc de regras não diz qual documento prevalece, e ele contradiz decisões já tomadas; e o principal critério de calibragem (FR-11 "favorito × azarão") não pode ser testado sem definir "favorito".

## Decision-readiness — strong
As decisões aparecem como decisões, não como "considerações": pack real desde o 0.1 com risco aceito (§8 "aceito conscientemente", FR-21), navegador além do desktop (§1, FR-17), seleções no 0.1 (§4.2), demissão só por desempenho no 0.1 (FR-4 "No marco 0.1, o critério usa só desempenho"), macOS fora (§6), Brasfoot só como inspiração (§7). As trocas também estão nomeadas: caos em vez de realismo (§9 "Calibragem realista (o caos é proposital)", SM-C1) e escopo grande em troca de marcos (§8, §10).

As Questões em aberto (§12) estão de fato abertas. Não há `[NOTE FOR PM]`, o que é aceitável neste nível de risco. A única tensão sem dono está registrada no achado abaixo.

### Findings
- **medium** Questão em aberto que bloqueia o 0.1 sem caminho alternativo (§12 item 3, FR-10) — FR-10 manda recalcular o Ranking CBF e usá-lo nas vagas da Copa do Brasil e da Série D já no 0.1, mas "Metodologia do Ranking CBF" segue em aberto, e o addendum lista "235 clubes do Ranking CBF" como pendência. Se o levantamento falhar, o 0.1 não fecha. *Fix:* marcar o item 3 como bloqueador do 0.1 e registrar uma alternativa (ex.: "se a metodologia não for confirmada, usar uma aproximação documentada: pontos por fase alcançada, com peso maior nas temporadas recentes").

## Substance over theater — strong
Nada aqui é enfeite. Há uma persona (Rafa) presente em todas as UJs, e os detalhes dela pesam em decisões (joga "no intervalo do trabalho" → pilar Rápido, ≤2 cliques). A Visão (§1) é específica do produto ("Supercopa Rei e 27 estaduais", "a força define a probabilidade, nunca o resultado") e não serviria a outro manager. Os NFRs têm limites concretos (NFR-1: "dia cheio (~200 partidas) ≤ 100 ms", NFR-5: "alvos ≥ 36 px (44 px nos principais)"). Não há seção de diferenciação forçada.

### Findings
- **low** NFR-4 sem número (§5 NFR-4 "Tamanho do save") — o título promete um limite de tamanho, mas o texto só define uma política de retenção ("histórico completo só das 2 últimas temporadas"). Não há tamanho máximo para verificar. *Fix:* acrescentar um teto, ex.: "save de 30 temporadas ≤ N MB compactado", que também sustenta o IndexedDB no navegador.

## Strategic coherence — adequate
A tese está clara e os marcos seguem dela: primeiro o laço central e a calibragem do motor (0.1), depois um sistema por vez, "para calibrar um sistema de cada vez" (§10). As contra-métricas existem e combinam com a tese (SM-C1 contra realismo, SM-C2 contra excesso de profundidade). O problema é o 0.1 prometer, pelas jornadas e pela Visão, algo que só os marcos seguintes entregam.

### Findings
- **high** O 0.1 exige "décadas" sem os sistemas que tornam décadas possíveis (§10 linha 0.1, UJ-5, §1 Pilares) — o critério de pronto do 0.1 inclui "carreira UJ-1 a UJ-5 jogável", e a UJ-5 é "Rafa simula décadas". Só que evolução, aposentadoria e regens (FR-24) chegam no 0.2, e contratos e transferências (FR-27) no 0.3. No 0.1, os elencos ficam congelados e os jogadores não envelhecem: depois de 10 temporadas (critério de SM-2), o mundo é o mesmo de 2027. A Visão também promete clubes da IA que "contratam e demitem", mas contratar só chega no 0.3. *Fix:* (a) reescrever a UJ-5 no 0.1 como "fecha temporadas rápido, salva e continua em outra plataforma", deixando "décadas" para o 0.2; e (b) declarar no §10 o comportamento do 0.1: "no 0.1 elencos e idades são estáticos; contratos não vencem" `[ASSUMPTION]`.
- **medium** FR do 0.1 dependem de finanças que só existem no 0.2 (FR-3 "salário vs orçamento", "multa"; FR-4 "demissão com multa") — sem caixa ou orçamento (FR-26, 0.2), não fica definido de onde vem o orçamento nem para onde vai a multa no 0.1. *Fix:* uma linha em FR-3/FR-4: "no 0.1, orçamento = valor estático do pack; multa só é registrada, sem efeito no caixa".
- **low** Pilar "Rápido" medido só no motor (§11 SM-4, §1 "temporada em minutos") — SM-4 mede a temporada sem UI (NFR-1 ≤ 30 s). A promessa ao jogador, "temporada em minutos" com UI e rodada ao vivo, não tem métrica. *Fix:* acrescentar uma secundária, ex.: "temporada jogada só com 'Avançar até o próximo jogo' + pular resultado ≤ X min".

## Done-ness clarity — adequate
O núcleo do 0.1 é testável e, em boa parte, tem números: FR-1 (determinismo, ≤ 3 s), FR-4 (limites 50/30/15, 6 rodadas protegidas), FR-11 (faixas de resultado e gols), FR-13 (1×/2×/4×, pausas automáticas), FR-20 ("nunca fica corrompido" pode ser testado matando o processo). O restante é mais fraco: vários FRs só descrevem o modelo de dados, e alguns critérios dos marcos usam adjetivos no lugar de limites.

### Findings
- **high** "Favorito × azarão" sem definição (FR-11, SM-1) — "10 mil partidas favorito × azarão caem em: favorito vence 55–60%…" é o critério que valida o motor e o SM-1. Sem dizer qual diferença de força define o "favorito", qualquer resultado passa: com força igual dá ~40%, com diferença enorme dá ~80%. *Fix:* fixar o cenário de teste, ex.: "favorito = força média do XI ≥ 10 pontos acima, em campo neutro", ou apontar a seção exata do doc de regras que define isso.
- **medium** Critérios dos marcos 0.2–0.4 com adjetivos (§10) — "finanças sem quebradeira generalizada da IA", "elencos completos e plausíveis", "afetam caixa e público de forma visível e calibrada". Nenhum deles é verificável. *Fix:* trocar por limites, ex.: "≤ 5% dos clubes da IA com saldo negativo por > 12 meses em 20 temporadas"; "todo clube com ≥ 18 jogadores e ≥ 2 goleiros em toda janela".
- **medium** FRs sem consequência testável (FR-5, FR-15, FR-19, FR-25, FR-27–FR-32, FR-34) — FR-5 diz que o ranking "alimenta reputação e propostas" sem efeito observável. FR-19 não tem critério nenhum. Os FRs de 0.2+ são listas de funcionalidades. Para o 0.1, o que mais pesa são FR-5 e FR-19. *Fix:* um item verificável por FR do 0.1, ex.: FR-5 "o ranking é publicado no dia 1 de cada mês e técnico no top-N recebe propostas de clubes de série superior"; FR-19 "cada tipo de evento tem prioridade padrão, alterável pelo jogador, que vale no próximo avanço". Os FRs de 0.2+ podem ganhar critérios quando o marco começar.
- **low** "Ação comum" indefinida (FR-18 "Toda ação comum a ≤ 2 cliques do Início") — o limite é bom, mas o conjunto de ações não está definido, então não dá para testar. *Fix:* listar as ações, ex.: Avançar, escalar, trocar tática, abrir caixa de entrada, salvar.
- **low** "Por um período" (FR-6 "Recusar reduz a chance de novo convite… por um período") — o prazo não está definido. *Fix:* apontar para o doc de regras ou fixar, ex.: "até o próximo ciclo de Copa".

## Scope honesty — adequate
Os Não-objetivos (§9) fazem trabalho real, adiamentos estão explícitos (FR-16 "Posicionamento com/sem bola: depois do 1.0.0", FR-4 finanças no 0.2), e as suposições estão marcadas e indexadas. Há poucos itens em aberto (6 questões + 6 suposições), o que é adequado para um hobby. As omissões que restam são silenciosas.

### Findings
- **medium** "Nível de caos ajustável" escondido nas questões (§12 item 4) — a funcionalidade não aparece em nenhum FR nem nos Não-objetivos, mas a pergunta já supõe que ela existe ("ajustável por save"). Um leitor do downstream não sabe se ela entra no escopo. *Fix:* decidir o lugar: incluir nas opções de save do FR-1 como `[ASSUMPTION]` com marco definido, ou mover para §9 como "fora do 1.0.0".
- **medium** Contradição sobre migração de save (FR-20 vs §10) — FR-20 diz "Saves de versões antigas são migrados automaticamente com backup", e a suposição do §10 diz "compatibilidade de save entre 0.x não é garantida". *Fix:* em FR-20, "a partir do 1.0.0, saves de versões antigas são migrados…".

## Downstream usability — adequate
O PRD está no topo da cadeia (UX → arquitetura → épicos), então esta dimensão pesa. Os IDs são contíguos e únicos (FR-1..35, NFR-1..8, SM-1..4, UJ-1..5), os FRs dizem quais UJs realizam, há glossário e os FRs se leem isoladamente. O ponto fraco é a delegação ao doc de regras.

### Findings
- **high** Sem regra de precedência entre o PRD e o doc de regras, que o contradiz (§0, nota do §4) — o PRD trata `Docs/Sucessor do Brasfoot — Regras e Funcionalidades.md` como "especificação de regras de referência", mas esse doc diz o oposto de decisões já tomadas: "O MVP prova o laço central no terminal antes de qualquer interface" / "MVP (CLI)" (linhas 687–689), "Continentais e seleções ficam para fases seguintes" (linha 139), "o repositório só traz um pack fictício de exemplo" (linha 33), e ainda usa "MVP/fase" em vez de "marco 0.x". Quem extrair histórias de lá vai trazer escopo obsoleto. *Fix:* acrescentar ao §0: "Em conflito, este PRD prevalece; o doc de regras vale para fórmulas, tabelas e regulamentos, não para escopo, fases ou distribuição. 'MVP' no doc de regras = marco 0.1 deste PRD, com as diferenças: UI incluída, seleções incluídas, pack real distribuído."
- **medium** VAR configurado em dois níveis diferentes (FR-1 vs FR-12) — FR-1 põe "VAR" entre as "opções do save", e FR-12 diz "desligável por competição". *Fix:* unificar, ex.: "no novo jogo o jogador define o VAR por competição (padrão: ativo)".
- **low** Termos centrais fora do glossário (§3) — "Reputação" (que move FR-2, FR-3, FR-5, FR-6), "Meta" (da diretoria), "Marco", "Data FIFA" e "Auxiliar" não estão definidos. *Fix:* acrescentar ao §3 pelo menos Reputação (escala e o que a alimenta) e Marco.

## Shape fit — strong
O formato combina com o produto: um jogo de consumo com UX pesada, mas hobby e solo. Por isso há uma persona com UJs nomeadas (que aqui sustentam o trabalho de UX), o rigor é leve, e as métricas são técnicas e de diversão do autor (SM-3), o que é honesto para um hobby. O detalhe técnico foi para o addendum, como decidido. Nenhum excesso nem falta de formalização.

## Mechanical notes
- **Referência cruzada quebrada:** §0 diz "estão indexadas no §11", mas o índice está no §13 (o §11 é Métricas).
- **Índice de suposições:** a ida e volta fecha (6 inline ↔ 6 no índice). Porém o NFR-6 usa `[ASSUMPTION]` sem texto ("**1280 px** `[ASSUMPTION]`"), diferente dos demais. Também §6 ("site estático `[ASSUMPTION]`") e a §12 item 6 ("Hospedagem da versão web") se sobrepõem: deixar só um.
- **Seções sem "Realiza UJ-x":** 4.5, 4.7 e 4.8–4.12 não dizem quais UJs realizam. É aceitável para 4.7 (mantenedor), mas 4.5 (Elenco e tática) realiza a UJ-2.
- **UJ-2, edge case "time segue com 10"** não aparece em FR-13 (que só diz "pausa automática… em lesão que exige troca"). Está coberto pelo doc de regras, mas vale uma linha em FR-12/FR-13.
- **Nomes:** "Prancheta" (codinome) aparece nos caminhos de docs citados no §0 e no addendum. O §0 já explica isso, então está OK.
