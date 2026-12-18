---
status: final
stepsCompleted: [1, 2, 3, 4]
inputDocuments:
  - _bmad-output/specs/spec-UaiFoot/SPEC.md
  - _bmad-output/specs/spec-UaiFoot/acceptance-criteria.md
  - _bmad-output/specs/spec-UaiFoot/milestones.md
  - _bmad-output/specs/spec-UaiFoot/user-journeys.md
  - _bmad-output/specs/spec-UaiFoot/glossary.md
  - _bmad-output/specs/spec-UaiFoot/real-data.md
  - _bmad-output/planning-artifacts/prds/prd-UaiFoot-2026-11-29/prd.md
  - _bmad-output/planning-artifacts/prds/prd-UaiFoot-2026-11-29/addendum.md
  - _bmad-output/planning-artifacts/architecture/architecture-UaiFoot-2026-11-29/ARCHITECTURE-SPINE.md
  - Docs/Sucessor do Brasfoot — Regras e Funcionalidades.md
  - Docs/Prancheta — Protótipo da interface – Prancheta — app (protótipo navegável).html
  - _bmad-output/planning-artifacts/prds/prd-UaiFoot-2026-11-29/extract-prototipo.md
  - Docs/prototipo-final-uaifoot.html
  - _bmad-output/planning-artifacts/ux-designs/ux-UaiFoot-2026-12-03/DESIGN.md
  - _bmad-output/planning-artifacts/ux-designs/ux-UaiFoot-2026-12-03/EXPERIENCE.md
---

# UaiFoot - Epic Breakdown

## Overview

Este documento traz a quebra completa do UaiFoot em épicos e histórias. Ele decompõe os requisitos do SPEC/PRD, da arquitetura (spine), do doc de regras e do protótipo navegável (referência de UX, já que não existe documento `bmad-ux`) em histórias implementáveis.

**Precedência:** SPEC > PRD > docs de `Docs/`. O spine de arquitetura prevalece sobre o addendum. O doc de regras vale para fórmulas e regulamentos; onde ele diz "MVP", leia-se marco 0.1. Os IDs `FR-N` são iguais aos `CAP-N` do SPEC. O marco de cada requisito aparece entre colchetes.

## Requirements Inventory

### Functional Requirements

**Carreira do técnico**

- FR-1 [0.1]: O usuário cria um save pelo assistente de novo jogo, escolhendo pack, seed (informada ou aleatória, u64 vinda do host), modo (carreira ou livre) e opções ajustáveis do save (VAR por competição, nível de caos, tipos de evento que interrompem o avanço, frequência de autosave). Mesmo pack + mesma seed + mesmos comandos ⇒ mesmo mundo. A criação leva ≤ 3 s no desktop.
- FR-2 [0.1]: O usuário monta a ficha do técnico: nome, idade, nacionalidade, estado natal (bônus de reputação regional), passado como atleta (nenhum/amador/Série D-C/Série B/Série A/seleção + posição), licença CBF (C/B/A/Pro), estilo (ofensivo/equilibrado/defensivo/posse/contra-ataque), formação preferida, pretensões (salário mínimo, ambição, região), apresentação em texto livre (só exibida) e 30 pontos distribuídos em 6 atributos de escala 1–20 (Tática, Leitura de jogo, Motivação, Gestão de elenco, Desenvolvimento, Negociação). Seleção-alvo opcional fica registrada como objetivo. Reputação inicial = f(passado, licença, atributos). Sem passado ⇒ propostas só de Série D e estaduais.
- FR-3 [0.1; orçamento mínimo de transferências no 0.3]: No modo carreira, o técnico recebe de 3 a 5 propostas compatíveis (reputação, estilo × perfil do clube, salário × orçamento, região). Cada uma mostra clube, divisão, meta, salário, duração (1–4 anos), multa, bônus e orçamento de transferências. Ele pode aceitar, negociar (salário, duração, orçamento) ou recusar. Recusar todas avança o tempo até a próxima leva. O contrato tem multa nos dois sentidos, bônus por meta, autonomia (comissão técnica, contratações) e, em alguns clubes, cláusula de exclusividade visível. Clubes que demitem durante a temporada geram propostas, inclusive ao técnico empregado. Sair no meio exige multa (negociável pelo clube atual) e reduz a reputação de fidelidade. O técnico pode pedir renovação/aumento com nota da temporada boa e pedir demissão pagando multa, salvo cláusula de saída. Técnicos da IA são demitidos e trocados ("dança das cadeiras" no feed), e jogadores aposentados podem virar técnicos da IA. No modo livre, qualquer clube pode ser escolhido, sem avaliação, como `UserCommand` do dia 0.
- FR-4 [0.1; finanças no 0.2]: Diretoria e torcida mantêm confiança 0–100. < 50 ⇒ alerta com reunião, notícia e meta curta (ex.: 4 pontos em 3 jogos). < 30 ⇒ ultimato ("os próximos 2 jogos decidem", feed noticia sondagens). < 15 ou ultimato não cumprido ⇒ demissão com multa e volta ao mercado. No 0.1 conta só desempenho (resultados × meta e × expectativa de força, sequência, clássicos). As 6 primeiras rodadas do contrato são protegidas, salvo goleadas em sequência. Título ou acesso recente dá margem extra. O perfil da diretoria (paciente/exigente/política) define a velocidade da queda. Torcida < 30 protesta: o público cai e a diretoria perde pontos toda semana. Relatório de fim de temporada com nota da temporada (0–10), comentários e meta seguinte.
- FR-5 [0.1]: Todos os técnicos (inclusive IA) entram num ranking nacional recalculado no 1º dia de cada mês por vitórias ponderadas (força do adversário e peso da competição), títulos, acessos e campanhas acima do esperado. As 2 últimas temporadas pesam mais. O ranking alimenta reputação, salário de mercado e propostas.

**Seleções nacionais**

- FR-6 [0.1]: O técnico recebe convite de seleção quando o cargo vaga (demissão, fim de ciclo, saída) e a reputação dele atinge a exigida (proporcional à força da seleção; prefere técnicos do próprio país). Ele pode dirigir clube e seleção ao mesmo tempo (dois contratos, salários somados). Um painel mostra reputação atual × exigida pela seleção-alvo e se o cargo está ocupado, além das seleções que observam o técnico. Em conflito de agenda, o auxiliar comanda o clube (seleção tem prioridade, salvo `EscolherPartida`). Recusar reduz por um período a chance de novo convite daquela seleção. Metas, avaliação e demissão são independentes entre clube e seleção, e ambas afetam reputação e ranking. Convocar do próprio clube afeta a confiança da diretoria e da torcida.
- FR-7 [0.1]: Em cada data FIFA o técnico convoca a lista, e os convocados desfalcam os clubes a partir de D+1. Seleções jogam amistosos (até 8 substituições, ou 11 com acordo), eliminatórias, torneio continental e Copa do Mundo com o mesmo motor. Jogadores que atuam fora do Brasil são gerados pelo core em `new_game`, com nomes fictícios por nacionalidade e nível proporcional à força da seleção. Ligas estrangeiras não são simuladas.

**Mundo, tempo e calendário**

- FR-8 [0.1]: O usuário avança dia a dia ou "até o próximo jogo" (do clube ou da seleção). O motor simula todas as partidas e sistemas de todas as competições do dia. O avanço para em evento interruptor e leva à Caixa de entrada. Itens urgentes pendentes bloqueiam o avanço, e itens vencidos recebem a resposta da política padrão. O usuário configura por save quais tipos de evento interrompem.
- FR-9 [0.1; datas continentais no 0.5]: O mundo roda Séries A–D (acesso/rebaixamento, playoffs; Série C 24 clubes em 2027 e 28 a partir de 2028), Copa do Brasil (126→128 clubes, 9 fases), Copa do Nordeste, Copa Verde, Copa Sul-Sudeste, Supercopa Rei e 27 estaduais, com regulamentos do ano-base e mudanças anunciadas. Depois do último formato conhecido, o formato se repete. Formatos, desempates, vagas, premiação e limites de inscrição/estrangeiros (8 por partida) vêm do pack. Tabelas mostram zonas (título, vagas, acesso, rebaixamento) também em texto, e artilharia por competição. Vagas de Libertadores/Sul-Americana são calculadas (com repasse pela tabela), e até o 0.5 os classificados ficam com as datas vazias, afetando só calendário e reputação. Rodada concentrada: cada rodada/fase acontece numa única data.
- FR-10 [0.1]: O pack traz a pontuação do Ranking CBF do ano-base. O jogo recalcula o ranking na virada de cada temporada e o usa nas entradas da Copa do Brasil e da Série D do ano seguinte.

**Partida**

- FR-11 [0.1]: Cada partida é simulada minuto a minuto (90 + acréscimos de 1–6 min por tempo sorteados; prorrogação e pênaltis em mata-mata), com eventos (gol, assistência, cartões, lesão, pênalti, gol contra, defesa difícil) ponderados por atributos, encaixe tático, moral, condição, mando e fatores do dia (±10%). Também há "jogo da vida" (bônus do pequeno contra grande) e fatores de zebra. Em 10 mil partidas favorito × azarão (favorito = XI ≥ 10 pontos acima, campo neutro): vitória 55–60%, empate ~20%, derrota 20–25%. Média de 2,8–3,3 gols por jogo, mandante vence ~45%. Sem roteiro, limitador ou equilíbrio artificial.
- FR-12 [0.1]: A partida aplica as Leis da IFAB 2026/27 como dados de `RuleSet`: 5 substituições em 3 paradas (+1/+1 na prorrogação, intervalo não conta), 2 amarelos = vermelho, suspensões por vermelho e por 3 amarelos, W.O. com menos de 7, contagens de 5 s/8 s, atendimento (1 min fora), saída do substituído em 10 s, vantagem, cartões para a comissão técnica e árbitro como entidade (precisão, rigor, condicionamento, nota) que pode errar. Protocolo do VAR (lances revisáveis, novidades 2026/27, checagem silenciosa, decisão factual × revisão no monitor, tempo nos acréscimos) e impedimento semiautomático ativos por padrão. VAR efetivo = opção do save ou pack, e só pode ser ligado onde o `RuleSet` declara disponível.
- FR-13 [0.1]: Rodada ao vivo: o usuário assiste à própria partida em narração de texto, com velocidade 1×/2×/4×, pausa e "pular para o resultado", vendo os placares dos outros jogos da rodada. Pausa automática no intervalo e em lesão que exige troca. No intervalo e nas pausas: substituições, tática, postura e preleção (Elogiar, Cobrar intensidade, Pedir calma). VAR aparece como lance destacado com tempo e decisão. O pré-jogo mostra a provável escalação do adversário. Durante o jogo há estatísticas (posse, finalizações, no alvo, escanteios, faltas, cartões) e filtro da narração (completa/só lances importantes). Jogador lesionado pode seguir "no sacrifício" (−40%) sem troca disponível; sem trocas, o time segue com 10. Assistir e pular dão o mesmo resultado.
- FR-14 [0.1; bicho no caixa no 0.2]: Cada jogador recebe nota de 0,5 a 10, em meias estrelas, pela tabela de pontos do doc de regras (base 5,5 ± força vs 72; gol +1,5; assistência +1,0; etc.; s/n se < 15 min sem lance). A tela pós-jogo mostra o cálculo por jogador. Nota ≥ 8 sobe a moral e põe o jogador na seleção da rodada. O craque do jogo sobe a moral e recebe o dobro do bicho. Nota ≤ 4 baixa a moral. A média da temporada (mín. 10 jogos) define a seleção do campeonato e o craque.

**Elenco e tática**

- FR-15 [0.1]: Jogadores têm atributos 1–99 (técnicos: finalização, passe, drible, cruzamento, desarme, cabeceio; físicos: velocidade, resistência, força; mentais: posicionamento, decisão, liderança, temperamento; goleiro: reflexo, posicionamento, saída do gol), potencial oculto (juniores mostram só faixa qualitativa: médio/alto/muito alto), até 2 características de uma lista de 10, posições (GOL, ZAG, LD, LE, ALA, VOL, MC, MEI, PD, PE, SA, CA) com familiaridade (natural 0%, adaptado ~10%, improvisado ~25% de perda) e estado (moral, condição, forma, lesão, suspensão).
- FR-16 [0.1; insatisfação por número no 0.3]: O usuário escolhe formação (4-4-2, 4-3-3, 4-2-3-1, 3-5-2, 5-3-2, 4-5-1 e variações), postura (retranca → tudo ao ataque), estilo (marcação, toque curto/bola longa, contra-ataque, concentrar ataques), funções-chave (capitão, cobradores de pênalti, falta e escanteio) e posiciona os titulares numa grade (a célula define a posição real), com arrastar e soltar e alternativa por clique/teclado. Cada jogador pode ter função e instruções individuais. O encaixe formação × formação dá bônus/ônus pequeno. Há escalação automática e sugestão de rodízio (< 70% de condição). O técnico define a numeração, e o jogador pode pedir um número. Suspensos e lesionados não são escaláveis. Posicionamento com/sem bola fica para depois do 1.0.0.

**Interface (navegador e desktop)**

- FR-17 [0.1]: A mesma UI e o mesmo core rodam no navegador e no app desktop (Windows/Linux), com as mesmas funcionalidades. Um save exportado numa plataforma abre na outra.
- FR-18 [0.1; telas extras por marco]: Layout de gestão (menu lateral fixo + cabeçalho com Avançar e próximo compromisso) e layout de partida. Telas do 0.1: Início, Caixa de entrada, Calendário, Elenco, Tática, Partidas, Competições, Clubes, Técnicos, Seleção, Carreira, ficha de jogador em gaveta, busca global (Ctrl+K), atalhos (Espaço, Esc, números, `?`). Telas novas no 0.1: novo jogo, ficha do técnico, propostas, salvar/carregar, configurações, fim de temporada, demissão (e "Sobre" com versão e `pack_id`). Toda ação comum fica a ≤ 2 cliques do Início. Ações irreversíveis pedem confirmação com resumo do efeito. Todo nome é clicável e abre a ficha, com voltar, histórico e deep link. Tabelas têm colunas escolhíveis, ordenação, filtros salvos, lista de observados e comparação de 2–3 jogadores. Carregamentos longos mostram progresso, listas vazias explicam o porquê, e há tutorial opcional e dicas de atributos. Cada tela mostra só dados de sistemas já existentes no marco. Telas por marco: 0.2 Treinos e Base; 0.3 Contratações e Central de contratos; 0.4 Meu clube.
- FR-50 [0.1]: Interface adaptável de 360 px a HiDPI, moderna e fiel ao protótipo; toda ação possível por toque; paridade web/desktop; desktop começa um jogo sem configuração manual.
- FR-19 [0.1]: O mundo publica um feed (resultados, demissões, recordes, convites, lesões graves e, a partir do 0.3, transferências e rumores) filtrável por clube, competição e tipo, com ticker no rodapé. A prioridade Interrompe / Feed / Silencioso é configurável por tipo. Interrompe sempre para o avanço, e Silencioso nunca aparece no ticker. O feed guarda a temporada atual e a anterior.
- FR-20 [0.1; migração no 1.0.0]: O usuário salva manualmente em slots, e o jogo faz autosave sem pausar (mantém os 2 últimos no desktop). Carregar continua do mesmo dia com o mesmo RNG. Salvar → carregar → continuar dá o mesmo hash que simular direto. O save nunca corrompe se o jogo fechar no meio. No navegador, saves ficam no armazenamento local (IndexedDB), podem ser exportados/importados como arquivo, o jogo pede armazenamento persistente e avisa quando o navegador pode apagar dados, sugerindo exportar. Nos 0.x, save de versão anterior é recusado com mensagem clara. A partir do 1.0.0 há migração automática com backup do original.
- FR-36 [0.1]: Configurações em três níveis. Fixas do save (pack, seed, modo, seleção-alvo) não mudam depois da criação. Ajustáveis do save (VAR, nível de caos, o que interrompe, autosave) mudam só por `UserCommand::DefinirOpcao`. Globais (idioma, tema, velocidade da rodada ao vivo, nº de threads, pasta de saves) ficam no host. No navegador, as globais ficam no armazenamento local, e nº de threads e pasta de saves não aparecem.

**Dados e pack real**

- FR-21 [0.1]: Cada release (0.x incluídos) é distribuído com um pack real 2027 (`brasil-2027.uaipack`) gerado pelo data-builder: nomes, escudos, técnicos e jogadores reais. O release roda o data-builder, aplica a lista de exclusão, valida e empacota o mesmo pack no instalador desktop e no site. Escudo real quando disponível; senão, escudo gerado a partir das cores. Cores e padrão de uniforme vêm do pack. Pack novo vale só para saves novos. O pack real nunca entra no Git, e o pack fictício fica no repositório. Wikipédia e BID da CBF não são fonte.
- FR-22 [0.1]: O mantenedor gera o pack real com um comando a partir de fontes públicas (Wikidata, openfootball, transfermarkt-datasets, escudos), em duas fases (`fetch` com cache, `build` offline determinístico), completando lacunas por geração determinística (seed fixa). Cada dado registra a fonte. `pack validate` falha se algum clube tiver menos de 23 profissionais (3 GOL, 8 DEF, 7 MEI, 5 ATA) + 7 juniores. O build gera relatório de cobertura (% de jogadores reais por clube) e de conflitos, e casos ambíguos são gerados. Patrocinadores e árbitros são sempre fictícios. Cobertura: ~160 clubes nacionais + demais clubes dos estaduais. Formato intermediário CSV (`.csv.gz`).
- FR-23 [0.1]: Quem pedir remoção (clube, atleta, técnico) entra na lista de exclusão (`exclusoes.ron`, chaveada pelo identificador da fonte). O data-builder troca nome, slug, cores e escudo por dados fictícios no próximo release. O processo de pedido está documentado no README e num issue template.

**Mundo vivo [0.2]**

- FR-24 [0.2]: Jogadores evoluem por curva de idade (sobe até ~27, estável até ~30, cai depois) rumo ao potencial, acelerada por minutos, nível da liga, estrutura e média ≥ 7 em jovens ≤ 23. Aposentam a partir de ~33. Cada clube gera regens anuais proporcionais à base, com nomes por nacionalidade. Estrangeiros gerados também evoluem e se aposentam. Em 20 temporadas, o nível médio de cada liga se mantém estável.
- FR-25 [0.2]: O usuário define o foco de treino do elenco e individual (intensidade da semana, plano por dia: físico, tático, técnico, bolas paradas, recuperação, folga). O risco de lesão depende de condição e sequência de jogos, e a duração vai de dias a meses. A base sub-21 permite promover juniores a qualquer momento e marcar amistosos. Torneios amistosos de pré-temporada e de verão rendem receita e ritmo. Telas: Treinos e Base.
- FR-26 [0.2]: Clubes têm caixa, receitas (bilheteria, TV, premiação, vendas) e despesas (folha, manutenção, juros), com relatório mensal. A diretoria define orçamento de transferências e teto salarial a cada temporada. Saldo negativo prolongado leva a salários atrasados, venda forçada e transfer ban. Finanças passam a pesar na confiança (FR-4) e na nota da temporada, e o bicho dobrado do craque passa a afetar o caixa. Sem quebradeira generalizada da IA em 20 temporadas.

**Mercado [0.3]**

- FR-27 [0.3]: Duas janelas por ano. Compra, empréstimo (com/sem opção), troca, jogador livre, pré-contrato nos últimos 6 meses, percentual de revenda e parcelamento. Contratação de juniores de outros clubes com compensação de formação. Contratos de jogador com salário, duração, multa, bônus e cláusula de aumento, com alertas aos 12 e 6 meses. Limites de inscritos e estrangeiros do pack. Orçamento mínimo de transferências do contrato do técnico passa a valer. Telas: Contratações e Central de contratos.
- FR-28 [0.3]: Negociação interativa. O usuário propõe ao clube (valor, parcelas, bônus) e recebe aceite, recusa ou contraproposta com prazo na Caixa de entrada. Depois negocia com jogador e empresário (salário, duração, luvas, multa), e o empresário tem personalidade (ganancioso, leal, apressado).
- FR-29 [0.3]: Clubes da IA avaliam carências por posição, idade e orçamento e negociam entre si. Rumores antecedem parte das negociações e podem não se confirmar, e tudo aparece no feed. A IA mantém elencos completos e plausíveis por 20 temporadas.
- FR-30 [0.3]: Jogadores têm satisfação 0–100 (minutos × status, promessas, improviso, resultados, salário × colegas) e fazem pedidos (aumento, renovação, saída, rescisão). O técnico aceita, promete (ex.: titular em 5 jogos), recusa ou põe à venda. Promessa descumprida derruba a satisfação dele e dos amigos. Líderes espalham ou seguram a insatisfação. Titulares com média < 30 derrubam a moral e a confiança da diretoria. Gestão de elenco reduz as quedas. A insatisfação por número de camisa passa a valer.

**Clube [0.4]**

- FR-31 [0.4]: Estádio com capacidade e preço por setor (arquibancada, cadeiras, camarotes, visitante) e por competição, sócio-torcedor, obras com custo e prazo (podem reduzir a capacidade), gramado que se desgasta (afeta lesões e rendimento), manutenção mensal, exigências mínimas por competição (senão, estádio emprestado), fator casa ligado ao público e aluguel fora das datas de jogo. Obras de CT e base melhoram treino e regens. Tela Meu clube (finanças, estádio, patrocínio, diretoria, galeria de troféus).
- FR-32 [0.4]: Cotas de patrocínio (master, material esportivo, secundárias, naming rights) com fixo e bônus por meta, multa por rescisão e saída automática em caso de rebaixamento. As propostas variam com reputação, divisão e campanha, e podem ser aceitas, recusadas ou negociadas. A tela mostra o fixo, o bônus de cada meta, o pago e o que falta. As metas aparecem no Início.

**Internacionais [0.5]**

- FR-33 [0.5]: Clubes classificados disputam Libertadores, Sul-Americana e Recopa com o mesmo motor. Clubes estrangeiros são gerados, sem simular as ligas deles. As continentais rodam no calendário sem conflito de datas, e clubes nelas ficam fora das copas regionais.

**Carreira avançada e editor [1.0.0]**

- FR-34 [1.0.0]: Cursos de licença (meses, com custo) elevam licença e atributos. Atributos do técnico também sobem com experiência. Prêmios: técnico do mês, Melhor Técnico (do ano) e revelação, Melhor Clube, Melhor País, Melhor Jogador de cada uma das 12 posições, Bola de Ouro, prêmio ao clube pelo artilheiro de cada competição, histórico permanente de premiações por ano e galeria de troféus. Histórico de carreira por décadas (títulos, prêmios, clubes, aproveitamento, nota média, ranking, recordes), com troca de seleção ao longo da carreira.
- FR-35 [1.0.0]: O usuário edita times, jogadores e competições dentro do app e salva no formato de pack aberto. Um pack editado gera um save jogável.

### NonFunctional Requirements

- NFR-1 Desempenho: no desktop com 8 threads, dia cheio (~200 partidas) ≤ 100 ms, temporada sem UI ≤ 30 s, novo jogo ≤ 3 s, carregar save ≤ 2 s e memória ≤ 8 GB (era 1 GB; decisão de 17/12/2026: o jogo roda com 2 GB e pode chegar a 8 GB). No navegador (single-thread): temporada ≤ 2 min, dia cheio ≤ 500 ms e Worker ≤ 2 GB (era 512 MB; decisão de 17/12/2026). A UI nunca espera a simulação.
- NFR-2 Determinismo: mesma seed + mesmos comandos ⇒ mesmo hash de save com 1 ou N threads e entre Windows, Linux e navegador. Salvar-carregar-continuar, simular direto, assistir e pular dão o mesmo hash. Vence qualquer otimização.
- NFR-3 Offline: nenhum conteúdo remoto em tempo de jogo (fontes, ícones, escudos e pack locais). Sem conta, sem servidor e sem telemetria. Funciona sem internet depois de carregado/instalado (Service Worker na web).
- NFR-4 Tamanho do save: histórico completo só das 2 últimas temporadas, o resto vira resumo. Save de 30 temporadas ≤ 50 MB.
- NFR-5 Acessibilidade: tema claro/escuro, nada depende só de cor, contraste AA, escala de fonte, navegação completa por teclado, alvos ≥ 36 px (44 px nos principais).
- NFR-6 Tela: web responsiva a partir de 360×640; desktop com janela mínima 1366×768; HiDPI; nenhum conteúdo cortado.
- NFR-7 Idioma: pt-BR no lançamento, com todos os textos externalizados (i18next). Linguagem coloquial de boleiro, sem regionalizar.
- NFR-8 Reproduzir bugs: relatório de erro (zip com último autosave + log de replay + log `tracing`) reproduz o problema via `uaifoot replay`.
- NFR-9 Plataformas e distribuição: navegador desktop (2 últimas versões de Chrome, Firefox e Safari), Windows `.msi` (WebView2, Win10+), Linux `.AppImage`/`.deb` (WebKitGTK 4.1). Gratuito, open source, sem monetização, desktop sem assinatura de código. A CLI é só ferramenta.
- NFR-10 Identidade e marca: nome UaiFoot em todo código e UI ("Prancheta" não aparece). Nenhum nome, arte, dado ou código do Brasfoot, e a palavra "sucessor" não aparece na comunicação.
- NFR-11 Qualidade de marco: dentro de cada marco, o core funciona e é testado pela CLI antes da UI correspondente. Critérios de pronto por marco: 0.1 (10 temporadas sem erro, calibragem, hash idêntico, UJ-1..UJ-5 jogáveis nas duas plataformas); 0.2 (20 temporadas com ligas estáveis, sem quebradeira da IA); 0.3 (elencos da IA plausíveis por 20 temporadas, negociação jogável); 0.4 (estádio e patrocínio visíveis e calibrados); 0.5 (continentais sem conflito de datas); 1.0.0 (tudo verde, pack editado jogável, formato de save congelado).

### Additional Requirements

**Starter / estrutura inicial (impacta o Épico 1, História 1):** não há starter template de terceiros. O projeto nasce do **Structural Seed** do spine: workspace Cargo com `crates/{rules,core,pack,save,engine,cli,web,data-builder}`, `app/src-tauri`, `app/ui` (React + Vite), `data/sample/` (Git), `data/generated/` (`.gitignore`), `tests/`, além de `rust-toolchain.toml` (Rust 1.100.1, edition 2024), `clippy.toml`, `deny.toml` e `CLAUDE.md`.

- AD-1: grafo de dependências fechado (rules ← core ← pack/save ← engine ← cli/tauri/web; data-builder → pack). Core sem I/O, com lints `disallowed_methods`/`disallowed_types` banindo `std::fs/net/time/thread` e um teste de grep no CI. Hosts e UI só falam com o engine.
- AD-2: escrita única. Sistemas `System: Sync` leem `&World` e devolvem `Vec<Command>`, e só `apply` tem `&mut World`. Etapas-barreira com ordenação estável por `order_key = (etapa, tipo, id_entidade, SystemTag, idx_emissão_local)`, e chave duplicada é `debug_assert`. Ciclo fixo `ComandosDoUsuario → MatchDay → PostMatch → Market → Club → Career → Aggregate → DayReport → MonthStart → Virada`. A Virada segue a ordem acesso/rebaixamento → Ranking CBF → relatórios/metas → aposentadoria/regens → novas `CompetitionDef` → compactação. O dia é atômico. Tabela de dono por campo (doc + teste) e comandos-pedido. Acumuladores só por delta com `checked_*`/saturação. Disponibilidade vale de D+1.
- AD-3: determinismo bit a bit. `SeedTree::stream(seed, SystemTag, propósito, data, id[, minuto]) → ChaCha8`, sem estado e nunca salvo. Enum `SystemTag` único e nunca renumerado. Derivação SplitMix64 própria, amostragem própria (sem `gen_range`) e teste de vetor dourado. Sem float no core (`float_arithmetic`/`float_cmp` deny; probabilidades em pontos-base; curvas em tabelas). `HashMap`/`HashSet`/`hashbrown`/`ahash` banidos. Versões exatas de `rand_chacha`, `postcard`, `lz4_flex`, `ron` e `blake3`. Lints: `unsafe_code=forbid`; `unwrap_used`/`expect_used`/`panic`/`todo`/`dbg_macro`/`print_stdout`=deny.
- AD-4: engine síncrono e puro (`new_game`, `load`, `send`, `advance`, `match_step`, `view`, `save`), sem threads, canais ou timers. `advance` simula ≤ 1 dia e devolve `Bloqueado | PreMatch | DiaFechado{eventos, autosave_devido} | Para`. `engine::run_until` é o único laço multi-dia (progresso + cancelamento). Partida ao vivo como `MatchState` no `World`. `match_step` avança todas as partidas do dia juntas, e toda intervenção é `UserCommand`. `match_step(1)×N` ≡ `match_step(Fim)`. Uma partida ao vivo por dia. `save` com partida aberta é recusado, e o autosave é decidido pelo engine. Host nativo com thread própria, web em Web Worker, ritmo 1×/2×/4× no relógio do host.
- AD-5: interface TS `GameClient` (grupos jogo / saves / settings / pack[1.0.0]) com adaptadores `TauriClient` e `WorkerClient`, que carregam a mesma string JSON do `serde_json`. Regras de DTO: u64 como string, `Money` em centavos com |v| < 2^53, mapas como pares, `None`→`null`. Teste de contrato entre os adaptadores. Views só em `engine::view` (paginadas e filtradas no engine). Eventos por pull, push só de progresso. `bindings.ts` gerado por `specta` e o CI falha se estiver desatualizado. Nenhuma tela importa `@tauri-apps/*`, Worker, `localStorage` ou IndexedDB.
- AD-6: `GameEvent { date, minute, seq, priority, kind }` só com tipo + IDs + números. A UI monta o texto pelo catálogo i18n (chave `events.<kind>.<variante>`), com RNG local restrito a `i18n/`. Zona, nota, confiança e elegibilidade vêm prontas na View. A prioridade é decidida no core.
- AD-7: competições como `CompetitionDef` declarativa (`stages`, `entrants`, desempates, premiação, `valid_from/until`) num motor genérico único. Leis em `RuleSet`. `pack validate` rejeita ciclos e vagas sem origem. Fixtures e `MatchId` são criados juntos na ordem `(competição, fase, chave)`.
- AD-8: pack `.uaipack` (tar sem compressão, entradas em ordem lexicográfica) com `manifest.ron` (`schema_version`, `pack_id = nome@data+blake3`). IDs textuais estáveis (`jog-<fonte>-<id>`, slugs de clube legíveis, gerados por seed + caminho). `new_game` embute tudo no `World` e gera estrangeiros com `SystemTag::GeracaoInicial`. Escudos `assets/escudos/<slug>.png` nunca vão para o save (`Escudo::Pack | Gerado`). Pack e save importados são entrada não confiável (limite de tamanho, validação, erro em vez de pânico). Teste: carregar save sem o pack presente.
- AD-9: `SimState` canônico (fora dele: log, slot, timestamps, versão, caches). Arquivo `.uaifoot` = `SaveHeader { format_version, app_version, pack_id, seed, content_hash }` + `SimState` + log de replay, em `postcard` + `lz4_flex`, com `content_hash = blake3(postcard(SimState))`. O log de replay guarda as entradas desde o último autosave, e `uaifoot replay` as reaplica. Sem atributos serde `tag`/`untagged`/`flatten`/`skip_serializing_if` no `SimState`, e há teste de ida e volta. Desktop grava em temporário + `sync_all` + `rename` e mantém 2 autosaves. Web usa transação única no IndexedDB pelo Worker, Web Locks por save e `persist()`. Compressão fora da thread do engine.
- AD-10: `rayon` atrás da feature `parallel` (só nativo), via helper único `par_map_sorted`. O wasm compila só `-p uaifoot-web`, single-thread, com toolchain estável. Nº de threads é configuração do host nativo.
- AD-11: nomes `uaifoot-{rules,core,pack,save,engine,cli,web}` + `data-builder`; binário `uaifoot`; `.uaifoot`; `.uaipack`.
- AD-12: o Git versiona só `data/sample/`. O data-builder separa `fetch` (rede, cache) de `build` (offline, determinístico). O release aplica `exclusoes.ron`, roda `pack validate` e gera um único `.uaipack`. Release sem validate verde não publica.
- AD-13: sem `fetch` externo em jogo. Tauri 2 com capabilities mínimas e CSP `script-src 'self' 'wasm-unsafe-eval'`. Web com CSP por `<meta>` (GitHub Pages), Service Worker com precache por versão e ativação só em reload confirmado, cada release em `/vX.Y.Z/` e raiz redirecionando para a última. Vite com `base` relativo.
- AD-14: `thiserror` em core/pack/save/engine e `anyhow` só em hosts/data-builder. `tracing` em arquivo rotativo (desktop) ou buffer em memória (web). Pânico no Worker vira erro tratado com oferta de relatório (zip).
- AD-15: CI em todo PR (ubuntu + windows): `fmt`, `clippy -D warnings`, `cargo test`, `cargo deny`, `pack validate` em `data/sample`, build Tauri, `bindings.ts` atualizado e save dourado. Job wasm: determinismo em Chrome e Firefox headless. Sessão de referência com hash igual em Linux 1T, Linux N, Windows N e WASM. `uaifoot calibrate` obrigatório quando o diff toca `core/match` ou `rules`. Semanal/pré-release: `criterion` + `uaifoot bench`, tamanho de save de 30 temporadas, memória e 10 temporadas sem erro. E2E com Playwright (Chromium, Firefox, WebKit) e tauri-driver (WebView2, WebKitGTK).
- AD-16: `Coach.controle: Usuario | Ia`. Decisões pendentes são entidades (`InboxItemId`, prazo, estado) respondidas por `UserCommand`. Uma `politica_padrao` única para partida pulada, pausa sem ação, item vencido e clube delegado. `Delegacao { clube, motivo }` no lugar do auxiliar-entidade. `Contract.empregador: Clube | Selecao`. Ficha e opções fixas entram em `new_game`, e a escolha de clube é `UserCommand` do dia 0.
- AD-17: só `apply` aloca IDs (contadores monotônicos por tipo no `SimState`). Criação via `Command::Create { tmp: TmpRef(n) }`. IDs nunca reutilizados.
- AD-18: semver único (workspace + UI). A tag `vX.Y.Z` dispara o release, e os 0.x saem como pre-release. `format_version` e `schema_version` sobem a cada mudança de layout, guardados pelo teste de save dourado. Desktop e web saem do mesmo commit e do mesmo `.uaipack`. Tela "Sobre" com versão e `pack_id`.
- Convenções: domínio em português sem acento e infraestrutura em inglês. IDs newtype `u32` em `Arena`. `Money(i64)` em centavos, atributos `u8`, `Date` próprio. Nomes internados (`NameTable`). DTOs `camelCase` com enum adjacente. Um `GameEventKind` por fato, no passado. Um `enum Error` por crate. Pack fonte com `.ron` para regras/competições/calendário e `.json` para clubes/estádios/seleções. UI com uma pasta por rota em `screens/`, TanStack Query sobre `GameClient`, Zustand só para estado efêmero, `shortcuts.ts` único, `theme/tokens.ts`, TanStack Virtual e deep links. Testes com fixtures só de `data/sample`, `proptest` (dinheiro conservado, elenco mínimo, 3/1/0) e `insta` para Views.
- Stack fixada: Rust 1.100.1; rand_chacha =0.10.x; rayon 1.x; ron =0.12.3; postcard =1.2.0; lz4_flex =0.14.0; blake3 exato; wasm-bindgen =0.2.130; specta 2.0.0-rc / specta-typescript =0.0.15; Tauri 2.13.0; React 19.3; TypeScript 7.0 (alias TS 6 no ESLint); Vite 8; TanStack Router 1 / Query 5 / Table 9 / Virtual 3; Zustand; i18next; Vitest; Playwright; GitHub Actions + Pages.
- Dados reais (pendências que viram histórias de levantamento): 8 consultas SPARQL, rebaixados da Série A, campeão da Copa do Brasil, 12º clube da Sul-Sudeste, estaduais AP/MT/MS/RN, pontuação dos 235 clubes do Ranking CBF e formato real dos 27 estaduais 2027. Wikidata com `User-Agent` identificado, lotes de 30 e `Retry-After`. Casamento de jogadores entre fontes na ordem do doc de extração.
- Pack fictício `data/sample/` com nomes inventados, cobrindo todas as competições, usado por todos os testes e pelo CI.
- Questões abertas que bloqueiam histórias específicas: licença do código, fonte/formato dos escudos (PNG assumido), metodologia do Ranking CBF, definição do "nível de caos" (inteiro em `RuleSet`/opções), dimensões da grade tática (5×6 sugerido) e lista final de características.

### UX Design Requirements

Fonte: **protótipo final funcional de referência em `Docs/prototipo-final-uaifoot.html`** (e `Docs/prototipo-campo-2d.html` para o Campo 2D) + FR-18 e NFR-5/6/7. Todo o frontend real (Web/Tauri) deve seguir `Docs/prototipo-final-uaifoot.html` como referência visual, de fluxo, de transições e de retorno visual. No marco `0.1`, itens de marcos futuros (caixa, folha, salário, satisfação, mercado, treinos, estádio) continuam ocultos pela feature flag de marco.

**Tokens e base visual**

- UX-DR1: Tokens de cor do tema escuro esverdeado em `theme/tokens.ts`: fundos `#0F1512` / `#17201B` / `#1E2A23`; bordas `#2A3830` / `#22302A`; texto `#E8EFEA` e secundário `#9FB0A5`; acento verde-gramado `#4ADE80`; âmbar `#F5B841` (alerta); vermelho `#F87171` (erro/rebaixamento); azul `#93C5FD` (info/Sul-Americana). Papéis semânticos (sucesso, alerta, perigo, info, zonas de tabela) mapeados sobre esses valores.
- UX-DR2: Tema claro derivado dos mesmos papéis semânticos, com alternância nas configurações globais. Os dois temas passam contraste AA (texto e componentes) em uma auditoria automatizada.
- UX-DR3: Tipografia Inter (texto) e Space Grotesk (números, títulos, números de camisa), servidas localmente (sem Google Fonts em tempo de jogo). Escala tipográfica com ajuste de tamanho de fonte nas configurações globais, sem quebrar o layout em 1366×768.
- UX-DR4: Escala de espaçamento e de raios e alvos mínimos de 36 px (44 px nos controles principais: Avançar, ações da Caixa, controles da partida).

**Shell e navegação**

- UX-DR5: Layout de gestão com sidebar fixa em grupos: Principal (Início, Caixa de entrada com badge de pendências, Calendário), Time (Elenco, Tática, Partidas; Treinos a partir do 0.2), Mundo (Competições, Clubes, Técnicos; Contratações a partir do 0.3), Gestão (Seleção, Carreira; Meu clube a partir do 0.4). Itens de marcos futuros ficam ocultos.
- UX-DR6: Barra superior com clube/temporada, data atual, próximo compromisso ("Clube x Clube, dom 14/03"), busca global, botão `?` e botão **Avançar** (dica de contexto; estado bloqueado com o motivo "Avanço pausado: há N decisões…" e link para a Caixa). Menu do Avançar: dia a dia / até o próximo jogo.
- UX-DR7: Layout de partida separado (tela cheia de jogo) com saída para o layout de gestão.
- UX-DR8: Registro único de atalhos (`shortcuts.ts`): Espaço avança, Esc fecha ou volta, Ctrl+K busca, números 1–0 navegam pelas seções e `?` mostra a lista. Overlay de atalhos listável.
- UX-DR9: Busca global (Ctrl+K) em overlay, com resultados tipados (clube, jogador, técnico, competição), subtítulo, navegação por teclado e abertura da ficha. Resultados paginados vindos do engine.
- UX-DR10: Roteamento com deep link para toda entidade (jogador, clube, técnico, competição, partida), botão voltar e histórico de navegação. Todo nome renderizado é um link acessível.
- UX-DR11: Ticker do feed no rodapé durante o avanço e as rodadas, sem itens Silenciosos.

**Componentes reutilizáveis**

- UX-DR12: Pílulas/abas como componente de filtro e de navegação interna, acessíveis por teclado (padrão ARIA tabs).
- UX-DR13: Camisa desenhada (CSS/SVG) com cores e padrão de uniforme do pack (lisa, listras, faixa, diagonal, meio) e número em Space Grotesk.
- UX-DR14: Escudo: imagem do pack quando o host tem aquele `pack_id`, senão escudo gerado com cores e iniciais (`Escudo::Pack | Gerado`). Também bandeira de país desenhada.
- UX-DR15: Barra de progresso/medidor (condição %, confiança 0–100, progresso de carregamento) com valor numérico e rótulo textual além da cor (ex.: "48 · alerta").
- UX-DR16: Estrelas de nota (0,5–10 em meias estrelas, "s/n") com valor numérico acessível e painel expansível com o cálculo item a item.
- UX-DR17: Badge de zona de tabela (título, Libertadores, Pré-Libertadores, Sul-Americana, acesso, playoff, rebaixamento) com texto + cor + ícone.
- UX-DR18: Tabela de dados (TanStack Table + Virtual): colunas escolhíveis, ordenação, filtros salvos, marcar como observado, seleção de 2–3 jogadores para comparação lado a lado e estado vazio explicativo.
- UX-DR19: Gaveta da ficha de jogador (overlay lateral): camisa, bandeira, nome, posição, idade, características, força, clube, média ★, atributos por grupo, estado e (no 0.1) sem salário ou satisfação. Abre de qualquer lugar e fecha com Esc.
- UX-DR20: Diálogo de confirmação genérico com resumo do efeito (valores, multa, consequência) para ações irreversíveis, focado e com retorno de foco.
- UX-DR21: Card de item da Caixa de entrada: tag, título, prazo visível, marcação de urgente, corpo, ações diretas (aceitar/negociar/recusar ou "Ciente") e estado resolvido com o resultado.
- UX-DR22: Toast/banner de avisos (ex.: autosave, armazenamento do navegador em risco, nova versão disponível com reload).
- UX-DR23: Estados de carregamento com progresso (novo jogo, avançar vários dias, simular temporada) e cancelamento quando o engine permite. Estados vazios com explicação do porquê.
- UX-DR24: Tooltips/dicas de atributos e tutorial opcional (desligável) nas primeiras telas.
- UX-DR25: Campo tático em grade (5 faixas × 6 de profundidade, a confirmar) com arrastar e soltar e alternativa sem mouse (clicar origem e depois destino; setas + Enter). Bloqueia suspensos e lesionados e mostra a familiaridade ("improvisado −25%").

**Telas do 0.1 (com base no protótipo)**

- UX-DR26: Início: card Próximo jogo (adversário, data, hora, estádio, competição/rodada; botões "Ajustar tática" e "Rodada ao vivo"), card Confiança (diretoria e torcida com rótulo e meta curta), Sua posição (linha da tabela, **sem caixa/folha no 0.1**), Feed do mundo com tags e mini-tabela da competição principal com "Ver todas".
- UX-DR27: Caixa de entrada: lista de cards (UX-DR21), contagem de pendentes, filtro urgentes/todos e banner de bloqueio do Avançar.
- UX-DR28: Calendário: grade mensal Dom–Sáb, filtros "Meu clube / Todas", legenda por tipo (competições, Data FIFA, prazos), detalhe do dia ao clicar e lista "Próximos compromissos". Marcar amistoso fica para o 0.2.
- UX-DR29: Elenco: abas Profissionais/Juniores, filtro por posição, ordenação (Nº, Força, Idade, Condição), colunas Nº (troca de numeração), Pos, Jogador (C capitão, traços), Caract., Idade, Força, Média ★, Condição, Moral e Situação (suspenso, lesionado N dias, dúvida, pendurado). Juniores mostram faixa de potencial. Sem Contrato/Salário/Satisfação/Ações de mercado no 0.1.
- UX-DR30: Tática: campo (UX-DR25) + painéis Formação e estilo (força do time), Postura, Marcação, Concentrar ataques, Capitão e cobradores (ordem de pênalti ↑↓, C, FAL, ESC), Jogador selecionado, Banco e reservas, botões Escalação automática e Sugestão de rodízio.
- UX-DR31: Partidas/rodada ao vivo: placar com escudos, minuto e fase, barra de progresso, Iniciar/Pausar, 1×/2×/4×, "Substituições e tática", "Pular para o resultado" e Sair. Narração com filtro e badges por tipo de evento (gol, chute, desarme, escanteio, falta, cartão, impedimento, pênalti, VAR, lesão, substituição, apito). Painel de estatísticas, outros jogos da rodada, contador de trocas/paradas e regras de substituição visíveis. Intervalo com resumo, formação/postura e preleção com reação de jogador. Pré-jogo com provável escalação do adversário. Pós-jogo com notas (UX-DR16), craque do jogo e tabela atualizada.
- UX-DR32: Competições: abas por competição (Série A–D, Copa do Brasil, regionais, Supercopa, Estaduais), info do regulamento, tabela (#, Clube, P, J, V, E, D, GP, SG, Zona), grupos, chave de mata-mata, artilharia, última rodada, seleção da rodada/campeonato (campo com camisas e média ★) e Estaduais por UF (Campeão, Vice, Final, Clubes).
- UX-DR33: Clubes: abas por divisão + Todas, busca e colunas Clube, Divisão, UF, Técnico, Estádio, Força média, Reputação. A ficha do clube traz fatos, elenco (com Observar) e últimos jogos.
- UX-DR34: Técnicos: ranking nacional (#, Técnico, Clube, Idade, Estilo, Nota, Pontos). A ficha traz carreira, títulos e reputação.
- UX-DR35: Seleção: seleção-alvo com reputação atual × exigida (medidor), situação do cargo, seleções que observam o técnico e, quando empregado, convocação por data FIFA e agenda de conflitos.
- UX-DR36: Carreira: ficha do técnico, 6 atributos (escala 1–20), contrato (salário do técnico, duração, multa), nota da temporada × esperado e posição no ranking.

**Telas do 0.1 sem protótipo (desenhar no mesmo sistema visual)**

- UX-DR37: Assistente de novo jogo em etapas (pack → ficha do técnico → opções do save → propostas ou escolha livre de clube), com seed visível/copiável e botão "aleatória", validação por etapa, progresso na criação e voltar sem perder dados.
- UX-DR38: Ficha do técnico: formulário com distribuição dos 30 pontos (contador restante, limites 1–20), reputação inicial prevista vinda do engine e seleção-alvo.
- UX-DR39: Propostas: comparação de 3–5 propostas (clube, divisão, meta, salário, duração, multa, bônus, exclusividade) com Aceitar / Negociar / Recusar e estado "recusar todas → aguardar próxima leva".
- UX-DR40: Salvar/carregar: lista de slots (nome, clube, data do jogo, versão, pack), salvar em slot, carregar, excluir com confirmação, exportar/importar arquivo e aviso de save de versão incompatível.
- UX-DR41: Configurações em três seções (fixas só leitura; ajustáveis do save; globais), com ocultação de threads e pasta no navegador. Mais a tela "Sobre" (versão, `pack_id`, licença, processo de remoção).
- UX-DR42: Fim de temporada: relatório com nota da temporada, comentários da diretoria, meta seguinte, campeões, acessos e rebaixamentos e prêmios.
- UX-DR43: Demissão: tela de efeito (multa recebida, reputação) e caminho direto para as novas propostas.
- UX-DR44: Tela de erro e relatório de bug: erro tratado com oferta de gerar o zip (NFR-8), download na web e pasta de saves no desktop.

**Adaptação e modernização (2026-12-03, story 8.0)**

- UX-DR53: Três faixas (celular < 600; intermediária 600–1023 ou altura < 500; desktop ≥ 1024) conforme AD-28.
- UX-DR54: No celular, barra inferior (Início, Caixa, Elenco, Calendário, Mais), barra superior compacta e Avançar fixo; voltar fecha folha, diálogo ou gaveta.
- UX-DR55: No celular, tabelas viram lista de cartões, propostas empilham, calendário abre pela lista e a gaveta ocupa a tela.
- UX-DR56: Alvos ≥ 44 px no celular; campos com 16 px; nenhum texto abaixo de 11 px; áreas seguras respeitadas.
- UX-DR57: Ícones SVG no lugar de emojis, transições com `prefers-reduced-motion` e esqueletos de carregamento.
- UX-DR58: Início e tela inicial com a hierarquia do protótipo; formulários sem aparência crua do navegador.
- UX-DR59: Menu só com telas prontas; mensagens e textos do feed específicos e corretos.
- UX-DR60: Paridade web/desktop; desktop começa um jogo sem configuração manual; verificação nos tamanhos do AD-28.
- UX-DR61: Tema derivado das cores do clube dirigido, suave, nos modos escuro e claro, com contraste AA calculado; alerta, perigo e gramado fixos.
- UX-DR62: Visual minimalista: sem sombras, brilhos, gradientes decorativos ou emojis no texto (bandeiras à parte).
- UX-DR63: Uso rápido: ação principal visível sem rolar, animações até 200 ms, pendência a um toque.
- UX-DR64: Tipografia e ritmo conforme as tabelas do `DESIGN.md`: texto ≥ 11 px, sem palavra partida ou conteúdo cortado, rótulos acentuados, valor sem repetição, nenhum rótulo interno.
- UX-DR65: axe (WCAG 2 A e AA) sem violações nos dois temas; campos com nome acessível; áreas roláveis focáveis; cabeçalho sem atalhos repetidos do menu.
- UX-DR66: Em todo estado alcançável (abas, diálogos, fichas, partida), na web desktop (Chrome), no desktop (WebKitGTK/WebView2) e na web no celular, não há texto cortado, fora do quadro, sobreposto ou seletor truncado, nem fichas de campo umas sobre as outras.

**Telas de marcos seguintes**

- UX-DR45 [0.2]: Treinos (intensidade da semana, plano por dia, painel de efeito previsto, treino individual) e Base (juniores, promover, amistosos) + marcar amistoso no Calendário.
- UX-DR46 [0.2]: Caixa e folha no Início, relatório financeiro mensal.
- UX-DR47 [0.3]: Contratações (abas Busca/Observados/Propostas, filtros por tipo, posição, idade, força, valor, divisão/livres, Propor) e Central de contratos (vencimentos, multas, bônus, alertas). Colunas Contrato/Salário/Satisfação e menu Ações no Elenco.
- UX-DR48 [0.4]: Meu clube (setores de estádio com preço −/+, ocupação, público, renda; obras; patrocínios com metas e progresso; diretoria; galeria de troféus).
- UX-DR49 [1.0.0]: Editor de packs (times, jogadores, competições) e histórico de carreira/prêmios ampliado.

**Acessibilidade transversal**

- UX-DR50: Navegação completa por teclado com ordem de foco lógica, foco visível (indicador próprio no acento verde), traps corretos em overlays e retorno de foco.
- UX-DR51: Nenhuma informação só por cor (zonas, situação, confiança, urgência e eventos sempre com texto ou ícone). Paleta segura para daltonismo.
- UX-DR52: Layout funcional de 360 px até HiDPI, sem scroll horizontal no shell e sem conteúdo cortado. Todos os textos vindos do catálogo i18n pt-BR.

### FR Coverage Map

- FR-1: Épico 1 (core `new_game`, seed, opções) + Épico 6 (assistente de novo jogo)
- FR-2: Épico 4 (ficha e reputação inicial) + Épico 6 (tela da ficha)
- FR-3: Épico 4 (propostas, contratos, dança das cadeiras) + Épico 6 (tela de propostas); orçamento mínimo efetivo no Épico 11
- FR-4: Épico 4 (confiança, alerta, ultimato, demissão) + Épico 6 (telas de fim de temporada e demissão); finanças no Épico 10
- FR-5: Épico 4 (ranking mensal) + Épico 8 (tela Técnicos)
- FR-6: Épico 5 (convite, dupla função, delegação) + Épico 8 (tela Seleção)
- FR-7: Épico 5 (convocação, estrangeiros gerados, competições de seleções) + Épico 8 (convocação na UI)
- FR-8: Épico 1 (avanço dia a dia, `run_until`) + Épico 4 (interruptores, urgentes, política padrão) + Épico 6 (botão Avançar)
- FR-9: Épico 3 (todas as competições nacionais) + Épico 8 (tela Competições); datas continentais no Épico 13
- FR-10: Épico 3 (Ranking CBF na virada)
- FR-11: Épico 2 (motor minuto a minuto + calibrate)
- FR-12: Épico 2 (Leis IFAB, árbitro, VAR)
- FR-13: Épico 7 (rodada ao vivo, `match_step`, intervenções)
- FR-14: Épico 2 (cálculo das notas) + Épico 7 (pós-jogo com o cálculo); bicho no caixa no Épico 10
- FR-15: Épico 2 (modelo de jogador) + Épico 7/8 (Elenco, gaveta do jogador)
- FR-16: Épico 2 (tática aplicada no motor) + Épico 7 (tela Tática); insatisfação por número no Épico 11
- FR-17: Épico 6 (mesma UI, dois hosts, exportar/importar entre plataformas)
- FR-18: Épico 6 (shell e telas de carreira) + Épico 7 (telas de jogo) + Épico 8 (telas do mundo, busca, tabelas avançadas)
- FR-50: Épico 8, story 8.0 (mantido por todas as telas seguintes)
- FR-19: Épico 4 (eventos e prioridade no core) + Épico 8 (feed, filtros e ticker)
- FR-20: Épico 1 (formato, gravação, replay) + Épico 6 (slots, IndexedDB, exportar/importar) + Épico 15 (migração 1.0.0)
- FR-21: Épico 9 (pack real no release)
- FR-22: Épico 9 (data-builder + `pack validate`)
- FR-23: Épico 9 (lista de exclusão + processo documentado)
- FR-24: Épico 10 (evolução, aposentadoria, regens)
- FR-25: Épico 10 (treino, lesões, base, amistosos)
- FR-26: Épico 10 (finanças básicas)
- FR-27: Épico 11 (transferências e contratos)
- FR-28: Épico 11 (negociação interativa)
- FR-29: Épico 11 (IA dos clubes e rumores)
- FR-30: Épico 11 (satisfação e promessas)
- FR-31: Épico 12 (estádio)
- FR-32: Épico 12 (patrocínio)
- FR-33: Épico 13 (Libertadores, Sul-Americana, Recopa)
- FR-34: Épico 14 (cursos, prêmios, histórico)
- FR-35: Épico 15 (editor de packs)
- FR-36: Épico 1 (opções do save no `SimState`) + Épico 6 (tela de configurações, globais no host)

NFRs: NFR-1 (Épicos 3 e 6), NFR-2 (Épico 1, mantido por todos), NFR-3 (Épico 6), NFR-4 (Épico 3), NFR-5/6/7 (Épico 6, mantidos por 7 e 8), NFR-8 (Épicos 1 e 6), NFR-9 (Épicos 6 e 9), NFR-10 (todos), NFR-11 (critério de fechamento de cada marco: Épicos 9, 10, 11, 12, 13 e 15).

## Epic List

### Marco 0.1

### Epic 1: Mundo reproduzível pela seed
O autor cria um mundo a partir do pack fictício pela CLI, avança dias, salva, carrega e reproduz o log, com hash idêntico em 1×N threads, Linux, Windows e wasm. Inclui o workspace (Structural Seed), lints, CI, `SeedTree`, `Command`/`apply`, ciclo do dia, `.uaipack`, `.uaifoot`, `replay` e save dourado.
**FRs covered:** FR-1 (core), FR-8 (avanço básico), FR-20 (core), FR-36 (opções do save). **NFRs:** NFR-2, NFR-8.

### Epic 2: Partidas que valem
O autor roda `uaifoot calibrate` com 10 mil partidas dentro das faixas, usando o motor minuto a minuto com Leis da IFAB, VAR e árbitro, notas em estrelas, atributos e familiaridade, e tática aplicada (formação, postura, funções, escalação automática).
**FRs covered:** FR-11, FR-12, FR-14 (core), FR-15, FR-16 (core).

### Epic 3: Calendário nacional completo
O mundo roda 10 temporadas sem erro com Séries A–D, Copa do Brasil, copas regionais, Supercopa Rei, 27 estaduais, Ranking CBF e virada de temporada, sobre um motor genérico de `CompetitionDef`, com compactação de histórico e benchmark.
**FRs covered:** FR-9, FR-10. **NFRs:** NFR-1, NFR-4.

### Epic 4: Carreira do técnico
Pela CLI, o técnico monta a ficha, recebe propostas, assina contrato e vive confiança, alerta, ultimato e demissão. Também entram o ranking mensal, a dança das cadeiras da IA, a Caixa de entrada como entidade, a política padrão e os eventos com prioridade.
**FRs covered:** FR-2, FR-3, FR-4, FR-5, FR-8 (interruptores/urgentes), FR-19 (core).

### Epic 5: Seleções nacionais
O técnico é convidado por reputação, dirige clube e seleção (com delegação ao auxiliar), convoca em data FIFA, e as seleções disputam amistosos, eliminatórias, torneio continental e Copa do Mundo com estrangeiros gerados.
**FRs covered:** FR-6, FR-7.

### Epic 6: Jogar a carreira no navegador e no desktop
UJ-1, UJ-3 e UJ-5 jogáveis nas duas plataformas: `GameClient`, host Tauri e Web Worker, shell (tokens, sidebar, Avançar, atalhos), assistente de novo jogo, ficha, propostas, Início, Caixa de entrada, Calendário, salvar/carregar/exportar, configurações, Sobre, fim de temporada, demissão, relatório de erro, Service Worker e i18n.
**FRs covered:** FR-1, FR-17, FR-18 (shell e telas de carreira), FR-20 (UI/web), FR-36. **NFRs:** NFR-3, NFR-5, NFR-6, NFR-7, NFR-9.

### Epic 7: Dia de jogo na tela
UJ-2 completa: Elenco, Tática (grade com arrastar e alternativa por teclado), rodada ao vivo (`match_step`, intervenções, preleção, pular) e pós-jogo com o cálculo das notas.
**FRs covered:** FR-13, FR-14 (UI), FR-15 (UI, incluindo a gaveta do jogador), FR-16 (UI), FR-18 (telas de jogo).

### Epic 8: Explorar o mundo
UJ-4 na tela e o mundo navegável: Competições (tabelas, zonas, chaves, artilharia, seleção da rodada), Clubes, Técnicos, Seleção (painel e convocação), Carreira, busca Ctrl+K, tabelas avançadas (colunas, filtros salvos, observados, comparar) e feed com ticker.
**FRs covered:** FR-5 (UI), FR-6 (UI), FR-7 (UI), FR-9 (UI), FR-18 (telas do mundo), FR-19 (UI), FR-50 (story 8.0, antes das demais).

### Epic 9: Pack real e release
O mantenedor gera o pack real com um comando, aplica as exclusões, valida e publica o release 0.1 (`.msi`, `.AppImage`, `.deb` e o site em `/vX.Y.Z/`) com o mesmo `.uaipack`. Inclui histórias de levantamento das pendências de dados.
**FRs covered:** FR-21, FR-22, FR-23. **NFRs:** NFR-10, NFR-11 (fechamento do 0.1).

### Marcos 0.2 a 1.0.0

### Epic 10: Mundo vivo (0.2)
O mundo se sustenta por décadas: evolução, aposentadoria, regens, treino, base, amistosos e finanças, com as telas Treinos, Base e finanças no Início. Pronto quando 20 temporadas rodam com ligas estáveis e sem quebradeira da IA.
**FRs covered:** FR-24, FR-25, FR-26 (e efeitos adiados de FR-4 e FR-14).

### Epic 11: Mercado (0.3)
O usuário negocia jogadores em duas janelas, e a IA negocia entre si com rumores. Inclui satisfação e promessas e as telas Contratações e Central de contratos.
**FRs covered:** FR-27, FR-28, FR-29, FR-30 (e efeitos adiados de FR-3 e FR-16).

### Epic 12: Meu clube (0.4)
O usuário administra estádio (setores, preços, obras, gramado, aluguel) e patrocínios com metas, além da galeria de troféus.
**FRs covered:** FR-31, FR-32.

### Epic 13: Competições continentais (0.5)
Clubes classificados disputam Libertadores, Sul-Americana e Recopa no calendário, sem conflito de datas.
**FRs covered:** FR-33 (e datas continentais de FR-9).

### Epic 14: Carreira de décadas (1.0.0)
O técnico faz cursos de licença, ganha prêmios e acumula um histórico de carreira por décadas.
**FRs covered:** FR-34.

### Epic 15: Editor de packs e formato 1.0.0
O usuário edita times, jogadores e competições no app e gera saves a partir do pack editado. O formato de save fica congelado, com migração automática e backup.
**FRs covered:** FR-35, FR-20 (migração).

## Epic 1: Mundo reproduzível pela seed

O autor cria um mundo a partir do pack fictício pela CLI, avança dias, salva, carrega e reproduz o log, com hash idêntico em 1×N threads, Linux, Windows e wasm. É a fundação determinística sobre a qual todos os outros épicos escrevem.

### Story 1.1: Workspace UaiFoot com portões de CI

As a autor do UaiFoot,
I want o workspace do Structural Seed com lints, toolchain fixado e CI rodando em Linux e Windows,
So that toda mudança futura já nasça sob as regras de determinismo e qualidade.

**Acceptance Criteria:**

**Given** um repositório vazio
**When** o workspace é criado
**Then** existem `Cargo.toml` (workspace), `rust-toolchain.toml` (1.100.1, edition 2024, alvos linux/windows/wasm32), `clippy.toml`, `deny.toml`, `.gitignore` (com `data/generated/` e cache do data-builder) e os crates vazios `uaifoot-{rules,core,pack,save,engine,cli,web}` + `data-builder`, com o grafo de dependências do AD-1 e nenhuma outra aresta
**And** o binário da CLI se chama `uaifoot` e "prancheta" não aparece em nenhum identificador (AD-11)

**Given** os lints de workspace
**When** alguém usa `unsafe`, `unwrap`, `expect`, `panic!`, `todo!`, `dbg!` ou `println!` em crate de biblioteca
**Then** `cargo clippy -D warnings` falha
**And** em `uaifoot-core`, aritmética/comparação de float, `std::fs`, `std::net`, `std::time`, `std::thread`, `HashMap`, `HashSet`, `hashbrown` e `ahash` são negados por lint (`disallowed_*`), com um teste de grep no CI cobrindo o que o lint não alcança; `HashMap`/`HashSet` também são banidos em pack, save e engine

**Given** um PR aberto
**When** o GitHub Actions roda
**Then** `fmt --check`, `clippy -D warnings`, `cargo test --workspace` e `cargo deny check` passam em `ubuntu-latest` e `windows-latest`
**And** o `CLAUDE.md` do repositório é atualizado com os comandos reais de build, lint e teste

### Story 1.2: Tipos base e RNG determinístico

As a autor,
I want IDs tipados, arenas, dinheiro, datas e um RNG por árvore de seeds sem estado,
So that qualquer sistema possa sortear sem correlacionar streams nem depender da ordem das threads.

**Acceptance Criteria:**

**Given** o crate `uaifoot-core`
**When** os tipos base são definidos
**Then** existem newtypes `u32` por entidade (`PlayerId`, `ClubId`, `CoachId`, `CompetitionId`, `MatchId`, `NationId`, `RefereeId`, `ContractId`, `InboxItemId`), `Arena<Id, T>`, `Money(i64)` em centavos com aritmética `checked_*`/saturação documentada, `Date` próprio do jogo (com dia da semana e soma de dias) e `NameTable`/`NameId`
**And** nenhuma entidade guarda `Rc`, `RefCell` ou referência a outra entidade

**Given** `SeedTree::stream(seed, SystemTag, propósito, data, id[, minuto])`
**When** chamado duas vezes com os mesmos argumentos
**Then** devolve streams `ChaCha8` idênticos, derivados por SplitMix64 encadeado e `from_seed` (nunca `seed_from_u64` de biblioteca)
**And** mudar qualquer argumento muda o stream

**Given** a amostragem do core (`below(n)`, intervalo, chance em pontos-base)
**When** um teste de vetor dourado roda
**Then** a saída bate com valores congelados no repositório, sem uso de `gen_range` nem distribuições do `rand`
**And** `SystemTag` é um enum único com variantes explícitas e um comentário proibindo renumeração

### Story 1.3: Pack fictício e formato `.uaipack`

As a autor,
I want um pack fictício mínimo no Git e o leitor/empacotador `.uaipack` com validação básica,
So that todos os testes tenham um mundo de entrada estável e verificável.

**Acceptance Criteria:**

**Given** `data/sample/` com nomes inventados (1 país, ao menos 8 clubes com elencos, técnicos, árbitros, cores/uniformes, um `RuleSet` mínimo e um calendário vazio de competições)
**When** `uaifoot pack build data/sample` roda
**Then** gera um `.uaipack` (tar sem compressão, entradas em ordem lexicográfica de caminho) com `manifest.ron` contendo `schema_version` e `pack_id = <nome>@<data>+<blake3 do conteúdo>`
**And** fontes seguem a convenção `.ron` (regras, competições, calendário) e `.json` (clubes com elenco, estádios, seleções), com nome de arquivo = `id`

**Given** o crate `uaifoot-pack` recebendo `BTreeMap<Caminho, Vec<u8>>`
**When** lê o pack
**Then** toda referência é por `id` textual estável e IDs numéricos são alocados em ordem do `id` textual
**And** ler o mesmo pack duas vezes produz estruturas idênticas, seja qual for a ordem de leitura dos arquivos no disco

**Given** `uaifoot pack validate <pack>`
**When** o pack tem referência para `id` inexistente, `id` duplicado, `schema_version` desconhecida, clube com menos de 23 profissionais (3 GOL, 8 DEF, 7 MEI, 5 ATA) + 7 juniores, ou excede o limite de tamanho descomprimido
**Then** o comando falha com mensagem clara apontando o registro, sem pânico
**And** o CI roda `pack validate` em `data/sample` em todo PR

### Story 1.4: Novo jogo a partir de pack e seed

As a autor,
I want criar um mundo pela CLI informando pack e seed,
So that o mesmo pack + mesma seed sempre produza o mesmo mundo, independente do pack depois.

**Acceptance Criteria:**

**Given** um `.uaipack` válido e uma seed u64
**When** `uaifoot new --pack <arquivo> --seed <n> --out <save>` (via `engine::new_game(pack_bytes, seed, opcoes_fixas)`; a ficha do técnico entra como parâmetro na Story 4.1) roda
**Then** o `World` embute tudo que a simulação usa (regras, competições com todas as faixas de validade, calendário, cores, `origem: Option<Slug>` de cada entidade) e o `SimState` guarda contadores de ID por tipo
**And** duas criações com o mesmo pack e a mesma seed têm o mesmo `content_hash`, e seeds diferentes têm hashes diferentes

**Given** um save recém-criado
**When** o pack original é removido do disco e o save é carregado
**Then** o mundo carrega e simula normalmente (nenhum código lê pack depois de `new_game`)

**Given** a seed omitida no comando
**When** a CLI cria o jogo
**Then** a seed vem do host (`getrandom`) e é impressa para reprodução
**And** criar um save a partir do pack fictício leva ≤ 3 s em build release no desktop

### Story 1.5: Ciclo do dia com escrita única

As a autor,
I want avançar o mundo dia a dia pela CLI, com sistemas que só emitem comandos aplicados em etapas-barreira,
So that a ordem das escritas nunca dependa do escalonamento e o hash seja igual com 1 ou N threads.

**Acceptance Criteria:**

**Given** a trait `System: Sync` que lê `&World` e devolve `Vec<Command>`, e `apply(&mut World, Command)` como único ponto de escrita
**When** uma etapa termina
**Then** os comandos de todos os sistemas da etapa (lidos do snapshot do início dela) são ordenados com sort estável por `order_key = (etapa, tipo, id_entidade, SystemTag, idx_emissão_local)` e aplicados antes da próxima etapa
**And** chave duplicada dispara `debug_assert`, e nenhum `seq` vem de contador compartilhado

**Given** o ciclo fixo `ComandosDoUsuario → MatchDay → PostMatch → Market → Club → Career → Aggregate → DayReport → MonthStart (dia 1) → Virada (data do pack)`
**When** `engine.advance()` é chamado
**Then** simula no máximo um dia e devolve `DiaFechado { eventos, autosave_devido }`
**And** `engine::run_until(modo, progresso)` é o único laço multi-dia, aceita "até a data X", emite progresso e aceita cancelamento entre dias

**Given** só `apply` aloca IDs via `Command::Create { tmp: TmpRef(n) }`
**When** um lote cria entidades e as referencia
**Then** os `TmpRef` são resolvidos em ordem de `order_key` e IDs nunca são reutilizados

**Given** o helper `par_map_sorted` atrás da feature `parallel` (rayon, só nativo)
**When** `uaifoot sim --days 60 --threads 1` e `--threads 8` rodam sobre o mesmo save
**Then** os hashes finais são idênticos
**And** um documento + teste lista o dono de cada campo mutável, e `proptest` cobre que comandos delta de acumuladores saturam em vez de estourar

### Story 1.6: Salvar e carregar `.uaifoot`

As a autor,
I want salvar e carregar o estado num arquivo canônico e compacto,
So that salvar → carregar → continuar dê o mesmo hash que simular direto, e o save nunca corrompa.

**Acceptance Criteria:**

**Given** um mundo em andamento
**When** `engine.save()` é chamado
**Then** produz bytes `SaveHeader { format_version, app_version, pack_id, seed, content_hash }` + `SimState` em `postcard` comprimido com `lz4_flex`, com `content_hash = blake3(postcard(SimState))`, sem mudar o estado
**And** log, nome de slot, timestamps, versão do app e índices/caches ficam fora do `SimState` e são reconstruídos em ordem de ID no `load`

**Given** um save
**When** o fluxo "simular 30 dias → salvar → carregar → simular mais 30" roda
**Then** o hash final é igual ao de simular 60 dias direto
**And** um teste de ida e volta em `postcard` cobre todos os tipos do `SimState`, que não usam `tag`/`untagged`/`flatten`/`skip_serializing_if`

**Given** um arquivo com `format_version` diferente, truncado, maior que o limite descomprimido ou com hash que não confere
**When** `load` é chamado
**Then** devolve erro tipado (`thiserror`) com mensagem clara, sem pânico

**Given** o host CLI gravando um save
**When** o processo é morto no meio da gravação
**Then** o arquivo anterior continua íntegro (temporário + `sync_all` + `rename`)

**Given** o teste de save dourado (sessão fixa de `data/sample` → bytes e hash commitados)
**When** o layout do `SimState` muda sem incrementar `format_version`
**Then** o teste falha no CI

### Story 1.7: Opções ajustáveis do save e autosave

As a autor,
I want opções do save que só mudam por comando e um autosave decidido pelo engine,
So that as configurações façam parte do replay e o autosave seja igual em todos os hosts.

**Acceptance Criteria:**

**Given** opções fixas (pack, seed, modo, seleção-alvo) e ajustáveis (VAR por competição, nível de caos como inteiro, tipos de evento que interrompem, frequência de autosave em dias) no `SimState`
**When** o usuário envia `UserCommand::DefinirOpcao`
**Then** só as ajustáveis mudam, e tentar mudar uma fixa devolve erro
**And** o core nunca lê configurações globais do host

**Given** frequência de autosave N dias
**When** `dias_desde_autosave >= N` ao fim de um dia
**Then** `advance` devolve `autosave_devido = true` e o host CLI grava mantendo os 2 últimos autosaves

### Story 1.8: Log de replay e reprodução de bugs

As a autor,
I want um log de replay no save e o comando `uaifoot replay`,
So that qualquer relatório de erro reproduza o mesmo estado (NFR-8).

**Acceptance Criteria:**

**Given** um save
**When** o engine recebe entradas mutantes (`Send(UserCommand)`, `Advance`; a variante `MatchStep(until)` é acrescentada na Story 7.5)
**Then** cada uma entra no log carimbada com `(data, etapa, minuto)` desde o último autosave, e o log é serializado no `.uaifoot` fora do `SimState`

**Given** um autosave com log
**When** `uaifoot replay <save>` roda
**Then** carrega o save, reaplica o log e imprime um hash igual ao do estado original
**And** a CLI registra com `tracing` (arquivo rotativo) e usa `anyhow` só no host

### Story 1.9: Determinismo também no navegador

As a autor,
I want o engine compilado para wasm e testado nos navegadores com a mesma sessão de referência,
So that o hash seja idêntico entre Linux, Windows e navegador desde o primeiro marco (NFR-2).

**Acceptance Criteria:**

**Given** o crate `uaifoot-web` (wasm-bindgen =0.2.130)
**When** o job wasm do CI compila `-p uaifoot-web` para `wasm32-unknown-unknown` (nunca `--workspace`), com toolchain estável e sem a feature `parallel`
**Then** o build passa sem nightly nem atomics

**Given** a sessão de referência (seed fixa, pack fictício, N dias, salvar-carregar-continuar e replay do log)
**When** ela roda em Linux com 1 thread (pool forçado), Linux com N threads, Windows com N threads e wasm em Chrome e Firefox headless (`wasm-bindgen-test`)
**Then** os quatro hashes finais são idênticos, e o CI falha se algum divergir
**And** a sessão é extensível: épicos seguintes acrescentam partidas, partida ao vivo com intervenção e competições sem trocar o mecanismo

## Epic 2: Partidas que valem

O autor simula partidas minuto a minuto com Leis da IFAB, árbitro que erra, VAR, tática aplicada e notas em estrelas, e prova pela CLI (`uaifoot calibrate`) que 10 mil partidas caem nas faixas de FR-11.

### Story 2.1: Jogadores com atributos, posições e estado

As a autor,
I want o modelo completo de jogador no core e no pack fictício,
So that o motor de partida tenha força efetiva por posição para ponderar os lances (FR-15).

**Acceptance Criteria:**

**Given** o pack fictício
**When** um jogador é carregado
**Then** ele tem atributos `u8` 1–99 (técnicos: finalização, passe, drible, cruzamento, desarme, cabeceio; físicos: velocidade, resistência, força; mentais: posicionamento, decisão, liderança, temperamento; goleiro: reflexo, posicionamento, saída do gol), potencial oculto, até 2 características da lista do `RuleSet` (lista provisória de 10, questão em aberto), posições com familiaridade e estado (moral, condição, forma, lesão, suspensão)
**And** a lista de posições é GOL, ZAG, LD, LE, ALA, VOL, MC, MEI, PD, PE, SA, CA

**Given** um jogador escalado numa posição
**When** a força efetiva é calculada
**Then** a perda é 0% (natural), ~10% (adaptado) ou ~25% (improvisado), com valores no `RuleSet` e aritmética inteira (pontos-base)
**And** a View de jogador mostra para juniores só a faixa qualitativa de potencial (médio/alto/muito alto), nunca o valor

### Story 2.2: Árbitros e Leis do Jogo como dados

As a autor,
I want as Leis IFAB 2026/27 e o protocolo do VAR em `RuleSet` e árbitros como entidades,
So that regras mudem por pack sem recompilar (FR-12, AD-7).

**Acceptance Criteria:**

**Given** o `RuleSet` em `.ron`
**When** o pack é lido
**Then** ele declara substituições (5 em 3 paradas, +1/+1 na prorrogação, intervalo não conta), limite em amistosos de seleção (8, ou 11 com acordo), acúmulo de amarelos para suspensão (3), W.O. com menos de 7, contagens de 5 s/8 s, minuto fora após atendimento, lances revisáveis pelo VAR (incluindo novidades 2026/27 e escanteio como opção da competição) e se o VAR está disponível por competição
**And** `pack validate` rejeita valores fora de faixa

**Given** árbitros fictícios no pack
**When** o mundo é criado
**Then** cada árbitro tem precisão, rigor com cartões e condicionamento, e é escalado por competição com sorteio determinístico
**And** o VAR efetivo de uma competição é `opção_do_save.unwrap_or(pack)`, e a opção só liga onde o `RuleSet` declara disponível

### Story 2.3: Motor de partida minuto a minuto

As a autor,
I want simular uma partida como máquina de estados minuto a minuto e ver os eventos pela CLI,
So that a força defina a probabilidade e nunca o resultado (FR-11).

**Acceptance Criteria:**

**Given** dois clubes com XI escalado e um `MatchId`
**When** `uaifoot match --home A --away B --seed N` roda
**Then** a partida percorre 90 minutos + acréscimos sorteados (1–6 por tempo), com posse disputada pelo meio-campo, chance por ataque × defesa e finalização × goleiro, cada um com sorteio próprio do stream `(seed, SystemTag::Partida, MatchId, minuto)`
**And** emite `GameEvent`s estruturados (gol, assistência, chute, desarme, escanteio, falta, defesa difícil, gol contra, pênalti, impedimento), só com tipo + IDs + números

**Given** a força efetiva = atributos × encaixe tático × moral × condição × fator casa
**When** a partida começa
**Then** fatores do dia por jogador (±10%), "dia do goleiro", trave, desvio e "jogo da vida" (bônus do pequeno contra grande, maior em copa e clássico) entram como probabilidades em pontos-base
**And** não existe nenhum código de roteiro, limitador ou equilíbrio de campeonato

**Given** `Fixture`/`Match` como entidades e partidas avulsas (amistosos) declaradas no calendário do pack fictício
**When** o dia tem partidas
**Then** a etapa `MatchDay` simula todas em paralelo via `par_map_sorted`, com resultado igual com 1 ou N threads

### Story 2.4: Cartões, lesões, substituições e W.O.

As a autor,
I want as Leis aplicadas durante a partida, com decisões de IA pela política padrão,
So that suspensões, lesões e trocas sigam a regra e sejam reproduzíveis (FR-12).

**Acceptance Criteria:**

**Given** uma partida em andamento
**When** ocorrem faltas e lesões
**Then** 2 amarelos viram vermelho, expulso não é substituído, técnico e comissão podem levar cartão (expulso, o auxiliar comanda), jogador atendido fica 1 minuto fora, vantagem em chance clara sem cartão se sair o gol e contagens de 5 s/8 s geram lateral/escanteio ao adversário
**And** o time com menos de 7 em campo perde por W.O.

**Given** um time controlado pela IA (ou pelo usuário sem decisão)
**When** precisa trocar
**Then** `politica_padrao(&World, decisao)` em `core` decide a substituição, respeitando 5 trocas em 3 paradas, quem saiu não volta e suspensos/lesionados/não inscritos não entram
**And** sem trocas disponíveis, o lesionado segue "no sacrifício" (−40%) ou o time fica com 10, conforme a política

**Given** o fim da partida
**When** `PostMatch` roda
**Then** suspensões (vermelho, 3 amarelos) e lesões (duração em dias) entram com `desde = D+1`, e a condição física cai conforme os minutos jogados

### Story 2.5: Árbitro que erra e protocolo do VAR

As a autor,
I want separar a verdade do lance da decisão do árbitro e aplicar o VAR,
So that erros e correções aconteçam como na regra 2026/27 (FR-12).

**Acceptance Criteria:**

**Given** um lance revisável (gol, impedimento, pênalti, vermelho direto, identidade errada, segundo amarelo errado)
**When** o árbitro decide
**Then** a decisão pode divergir da verdade (`Truth`) com chance definida pela precisão dele
**And** com VAR ativo, há checagem silenciosa em todo lance revisável: erro factual (impedimento, bola fora) é corrigido direto, e erro subjetivo gera revisão no monitor

**Given** uma revisão do VAR
**When** ela termina
**Then** é emitido `GameEvent` de VAR com tempo de checagem e decisão final, e o tempo entra nos acréscimos
**And** com VAR desligado para a competição, os erros do árbitro ficam como estão, e o impedimento semiautomático segue a mesma chave

### Story 2.6: Prorrogação e pênaltis

As a autor,
I want prorrogação e disputa de pênaltis em partidas de mata-mata,
So that copas tenham sempre um vencedor conforme o regulamento.

**Acceptance Criteria:**

**Given** uma partida marcada como mata-mata com regra de desempate "prorrogação + pênaltis" ou "pênaltis direto"
**When** termina empatada (no jogo ou no agregado informado)
**Then** roda a prorrogação (2×15 + acréscimos, +1 troca e +1 parada) quando exigida, depois a disputa de pênaltis (5 cobranças alternadas e alternadas sucessivas), na ordem de cobradores definida
**And** cada cobrança é um evento com cobrador, goleiro e resultado

### Story 2.7: Tática aplicada no motor

As a autor,
I want formação, postura, estilo, funções e posição na grade influenciando a força,
So that a tática pese no resultado sem virar planilha (FR-16 core).

**Acceptance Criteria:**

**Given** uma `Escalacao` com formação (4-4-2, 4-3-3, 4-2-3-1, 3-5-2, 5-3-2, 4-5-1 e variações do pack), postura (retranca, defensiva, equilibrada, ofensiva, tudo ao ataque), estilo (marcação alta/média/baixa, toque curto/bola longa, contra-ataque, concentrar ataques pelo meio/laterais), capitão, cobradores de pênalti/falta/escanteio, função por jogador e instruções individuais (subir ao ataque, ficar na defesa, marcar adversário)
**When** o usuário envia `UserCommand::DefinirEscalacao`
**Then** a célula da grade (5×6, dimensão no `RuleSet`) define a posição real (lateral avançado vira ala, volante recuado vira terceiro zagueiro), e escalar suspenso ou lesionado devolve erro
**And** formação contra formação aplica o encaixe do `RuleSet`, e o atributo Tática do técnico aumenta o bônus

**Given** a escalação automática
**When** é pedida
**Then** o engine monta o melhor XI pela condição atual e devolve também a sugestão de rodízio (titulares abaixo de 70% de condição)
**And** o técnico define a numeração por `UserCommand`, sem números repetidos no clube

### Story 2.8: Notas em estrelas e efeitos na moral

As a autor,
I want a nota de cada jogador calculada pela tabela do doc de regras, com o detalhamento guardado,
So that a UI mostre o cálculo e a nota mexa na moral (FR-14 core).

**Acceptance Criteria:**

**Given** uma partida encerrada
**When** `PostMatch` calcula as notas
**Then** cada jogador recebe 0,5–10 em meias estrelas: base 5,5 (±0,5 a cada 5 pontos de força em relação a 72), gol +1,5, assistência +1,0, sofreu pênalti +0,5, finalização no alvo/desarme/corte +0,25, passe-chave/cruzamento/falta sofrida +0,1, defesa do goleiro +0,5, gol sofrido −0,5 (goleiro) e −0,25 (defensores), pênalti perdido −1,0, falta −0,1, amarelo −0,5, expulsão −2,0, gol contra −1,5, vitória +0,5, derrota −0,5, terminar com < 40% de condição −0,5
**And** quem jogou < 15 minutos sem participar de lance fica "s/n", e os pontos vêm do `RuleSet` em inteiros

**Given** as notas calculadas
**When** os efeitos são aplicados
**Then** nota ≥ 8 sobe a moral um nível e põe o jogador na seleção da rodada, o craque do jogo (maior nota) sobe a moral e fica marcado para dobro do bicho (efeito no caixa só no 0.2), e nota ≤ 4 baixa a moral
**And** a View pós-jogo traz a lista de itens e pontos de cada nota, e a média da temporada (mín. 10 jogos) fica disponível por jogador

### Story 2.9: Recuperação diária, moral e forma

As a autor,
I want condição, moral e forma evoluindo entre os jogos,
So that sequência de jogos e resultados pesem nas partidas seguintes.

**Acceptance Criteria:**

**Given** um dia sem jogo para um jogador
**When** o dia fecha
**Then** a condição física recupera conforme resistência e idade, lesões e suspensões contam para baixo e a forma recente reflete as últimas notas
**And** a moral sobe com vitórias e titularidade e cai com derrotas e banco, sempre por comando delta com saturação

### Story 2.10: Calibragem com 10 mil partidas

As a autor,
I want `uaifoot calibrate` rodando 10 mil partidas e conferindo as faixas,
So that a calibragem seja um portão automático (SM-1).

**Acceptance Criteria:**

**Given** pares favorito × azarão (XI do favorito ≥ 10 pontos acima, campo neutro) gerados a partir do pack fictício
**When** `uaifoot calibrate --n 10000` roda
**Then** relata vitória/empate/derrota do favorito, média de gols por jogo e taxa de vitória do mandante (em partidas com mando), e sai com erro se ficar fora de 55–60% / ~20% / 20–25%, 2,8–3,3 gols e ~45% de mandante (tolerâncias do "~" documentadas no comando)
**And** o CI torna `calibrate` obrigatório antes do merge em `main` quando o diff toca `core/match` ou `rules`

**Given** a sessão de referência de determinismo
**When** o épico fecha
**Then** ela inclui dias com partidas, e o hash segue idêntico em Linux 1T/NT, Windows e wasm

## Epic 3: Calendário nacional completo

O mundo roda todo o calendário brasileiro (Séries A–D, Copa do Brasil, copas regionais, Supercopa Rei, 27 estaduais) a partir de `CompetitionDef` declarativas, recalcula o Ranking CBF e vira temporadas por 10 anos sem erro, dentro das metas de desempenho e tamanho de save.

### Story 3.1: Liga em pontos corridos com desempates do pack

As a autor,
I want um motor genérico de competição que rode uma liga definida só por dados,
So that qualquer liga seja configurada no pack, nunca em código (FR-9, AD-7).

**Acceptance Criteria:**

**Given** uma `CompetitionDef` com `stages: League` (turno ou turno e returno), `entrants: Fixed`, desempates ordenados, zonas e `valid_from`/`valid_until`
**When** a temporada começa
**Then** fixtures e `MatchId` são criados juntos na ordem `(competição, fase, chave)`, e cada rodada acontece inteira numa única data do calendário
**And** a tabela soma 3/1/0 (coberto por `proptest`), aplica os desempates na ordem do pack (vitórias, saldo, gols pró, confronto direto, menos vermelhos, menos amarelos, sorteio determinístico) e expõe a zona de cada posição pronta na View, com rótulo textual

**Given** uma competição com artilharia
**When** uma rodada termina
**Then** a View de artilharia lista os goleadores com gols por competição

### Story 3.2: Mata-mata, playoffs e finais

As a autor,
I want fases eliminatórias genéricas com sorteios determinísticos,
So that Copa do Brasil, playoffs e finais rodem pelo mesmo motor.

**Acceptance Criteria:**

**Given** `stages: Knockout | Playoff | Final` com jogo único ou ida e volta, critério de mando (sorteio, melhor campanha, sede neutra) e desempate (pênaltis direto, sem gol fora)
**When** a fase é sorteada ou montada
**Then** o sorteio usa stream próprio `(seed, SystemTag::Sorteio, competição, fase)` e respeita as restrições do pack (pote único, cruzamentos)
**And** empate no jogo único ou no agregado vai aos pênaltis, e o vencedor avança para a fase seguinte

### Story 3.3: Grupos, fases encadeadas e entradas por origem

As a autor,
I want grupos, quadrangulares e entradas que vêm do resultado de outras competições,
So that formatos como Série C, Série D e copas regionais sejam só dados.

**Acceptance Criteria:**

**Given** `entrants: FromOutcome | StateQualifiers | CbfRanking` e fases de grupos (com jogos cruzados entre grupos, conferências e pontuação zerada por fase)
**When** uma fase depende de outra
**Then** os classificados entram na fase seguinte na data certa
**And** os grupos regionalizados respeitam restrições do pack (ex.: no máximo 3 clubes do mesmo estado por grupo na Série D)

**Given** `pack validate`
**When** uma `CompetitionDef` tem ciclo de dependência ou vaga sem origem
**Then** a validação falha apontando a competição e a vaga

### Story 3.4: Calendário integrado e datas

As a autor,
I want o calendário da temporada gerado a partir das datas do pack, com conflitos resolvidos,
So that todas as competições convivam como no calendário real.

**Acceptance Criteria:**

**Given** as janelas de datas do pack (estaduais em jan–mar com até 11 datas, 12 no Paulista; Série A a partir de 28/01; Série B a partir de 21/03; Séries C e D a partir de 5/04; copas regionais de 25/03 a 7/06; Copa do Brasil em dias de semana; final em dezembro)
**When** a temporada é montada
**Then** cada rodada recebe uma data, nenhum clube joga duas vezes no mesmo dia, e competições diferentes ocupam datas diferentes conforme o pack
**And** em ano de Copa do Mundo a Série A para e a Série B não, conforme flag do pack

**Given** clubes classificados para competições da Conmebol
**When** a temporada é montada (antes do 0.5)
**Then** eles ficam fora das copas regionais e com as datas continentais vazias

### Story 3.5: Virada de temporada, acesso e rebaixamento

As a autor,
I want a etapa `Virada` aplicando o fim de temporada em ordem fixa,
So that acessos, rebaixamentos, vagas e novos formatos passem de um ano para o outro sem intervenção.

**Acceptance Criteria:**

**Given** a data de virada do pack
**When** `Virada` roda
**Then** executa nesta ordem: acesso/rebaixamento → Ranking CBF → relatórios e metas → aposentadoria/regens → novas `CompetitionDef` → compactação do histórico, como etapas nomeadas; nesta história só acesso/rebaixamento e novas `CompetitionDef` têm conteúdo, e as demais são preenchidas por 3.6, 3.8, 4.6 (avaliação) e 10.2 sem mudar a ordem
**And** as entradas da temporada seguinte (Série C 24 em 2027 → 28 a partir de 2028, com 6 rebaixados; Copa do Brasil 126 → 128 com a Sul-Sudeste) vêm da `CompetitionDef` válida para o ano, e depois do último formato conhecido o formato se repete

**Given** as vagas de Libertadores e Sul-Americana
**When** a Série A e a Copa do Brasil terminam
**Then** elas são calculadas com repasse pela tabela (finalistas já no G5, classificado rebaixado perde a vaga) e afetam só calendário e reputação até o 0.5
**And** a Supercopa Rei pega campeão brasileiro × campeão da Copa do Brasil, ou o vice do Brasileirão se o mesmo clube ganhou as duas

### Story 3.6: Ranking CBF

As a autor,
I want o Ranking CBF recalculado a cada virada e usado nas entradas,
So that a Copa do Brasil e a Série D do ano seguinte reflitam a temporada simulada (FR-10).

**Acceptance Criteria:**

**Given** a pontuação do ano-base no pack e a fórmula do ranking como dado (metodologia oficial é questão em aberto; o pack fictício usa uma fórmula provisória documentada)
**When** a `Virada` roda
**Then** o ranking é recalculado e gravado no `World`
**And** as entradas `CbfRanking` da Copa do Brasil (ex.: os 28 piores na 1ª fase) e da Série D usam o ranking novo

### Story 3.7: Pack fictício com o calendário nacional

As a autor,
I want um pack fictício com a estrutura completa das competições brasileiras,
So that testes e CI exercitem o calendário real sem dados reais (AD-12).

**Acceptance Criteria:**

**Given** o gerador determinístico de pack fictício (`data-builder sample`, seed fixa)
**When** ele roda
**Then** produz `data/sample` com clubes inventados suficientes para Séries A (20), B (20), C (24), D (96), copas regionais, Supercopa e 27 estaduais (formato genérico até o levantamento real), cada um com 23 profissionais + 7 juniores
**And** cada competição real 2027 está modelada como `CompetitionDef` com os regulamentos do doc de regras, e `pack validate` passa

### Story 3.8: Histórico compacto e tamanho do save

As a autor,
I want histórico completo só das 2 últimas temporadas e resumo das anteriores,
So that saves de décadas fiquem pequenos (NFR-4).

**Acceptance Criteria:**

**Given** a última etapa da `Virada`
**When** a compactação roda
**Then** partidas e eventos de temporadas com mais de 2 anos viram resumos (campeões, tabelas finais, artilheiros, estatísticas agregadas)
**And** o job semanal mede o save de 30 temporadas do pack fictício e falha acima de 50 MB

### Story 3.9: Dez temporadas e metas de desempenho

As a autor,
I want simular 10 temporadas sem erro e medir o desempenho,
So that o critério do 0.1 e o NFR-1 sejam verificados continuamente.

**Acceptance Criteria:**

**Given** o pack fictício completo
**When** `uaifoot sim --seasons 10` roda
**Then** termina sem erro, sem pânico e com todas as competições concluídas a cada ano
**And** a sessão de referência de determinismo passa a incluir uma virada de temporada

**Given** `uaifoot bench` + `criterion`
**When** o job semanal e o de pré-release rodam no desktop com 8 threads
**Then** dia cheio (~200 partidas) ≤ 100 ms, temporada sem UI ≤ 30 s, novo jogo ≤ 3 s, carregar ≤ 2 s e memória ≤ 1 GB; no build wasm, temporada ≤ 2 min e dia cheio ≤ 500 ms
**And** uma regressão acima da meta falha o job

## Epic 4: Carreira do técnico

Pela CLI e por testes de integração, o técnico monta a ficha, recebe propostas, assina contrato e vive a confiança da diretoria e da torcida até alerta, ultimato e demissão, enquanto técnicos da IA disputam o ranking mensal e a dança das cadeiras.

### Story 4.1: Técnico e ficha

As a usuário,
I want criar meu técnico com ficha e 30 pontos de atributos,
So that minha reputação inicial defina quais clubes me querem (FR-2).

**Acceptance Criteria:**

**Given** a entidade `Coach` (mesmo tipo para usuário e IA) com `controle: Usuario | Ia`
**When** `new_game` recebe a ficha (nome, idade, nacionalidade, estado natal, passado como atleta + posição, licença CBF C/B/A/Pro, estilo, formação preferida, pretensões, apresentação, seleção-alvo opcional e 6 atributos 1–20)
**Then** a ficha é validada (exatamente 30 pontos distribuídos, limites de escala) e erros voltam tipados
**And** a reputação inicial = f(passado, licença, atributos) com pesos do `RuleSet`, e a seleção-alvo fica registrada como objetivo

**Given** uma View `PrevisaoReputacao(ficha)`
**When** a UI pede a previsão durante a criação
**Then** o engine devolve a reputação inicial prevista sem criar o mundo

### Story 4.2: Caixa de entrada e política padrão

As a usuário,
I want decisões pendentes com prazo que bloqueiam o avanço quando urgentes,
So that nada importante passe sem eu ver (FR-8, AD-16).

**Acceptance Criteria:**

**Given** `InboxItem` como entidade com `InboxItemId`, tipo, prazo, urgência e estado
**When** existe item urgente pendente
**Then** `advance()` devolve `Bloqueado(Vec<InboxItemId>)` sem simular nada
**And** a resposta é `UserCommand::Responder { id, opcao }`, validada contra as opções do item

**Given** um item cujo prazo venceu
**When** o dia fecha
**Then** a `politica_padrao` responde o item com a regra padrão e registra o evento

### Story 4.3: Eventos, prioridade e feed

As a usuário,
I want eventos com prioridade Interrompe/Feed/Silencioso configurável,
So that o avanço pare só no que eu considero importante (FR-19 core, FR-8).

**Acceptance Criteria:**

**Given** `GameEvent { date, minute, seq, priority, kind }`, com um `GameEventKind` por fato no passado
**When** um evento é emitido
**Then** a prioridade vem das opções do save por tipo (padrões do pack), e evento `Interrompe` no dia D faz `advance`/`run_until` devolver `Para(interruptor)` só depois do fim de D
**And** `Interrompe` sempre para o avanço, mesmo dentro de "até o próximo jogo"

**Given** `ViewRequest::Feed { filtro_clube, filtro_competicao, filtro_tipo, offset, limit }`
**When** a UI pede o feed
**Then** recebe eventos da temporada atual e da anterior, paginados, excluindo `Silencioso` da lista do ticker

### Story 4.4: Propostas iniciais de clubes

As a usuário,
I want receber de 3 a 5 propostas compatíveis com minha ficha,
So that eu escolha onde começar a carreira (FR-3, UJ-1).

**Acceptance Criteria:**

**Given** o modo carreira, o dia 0 e clubes sem técnico
**When** a `Career` gera a leva
**Then** saem 3–5 propostas como `InboxItem`s, de clubes compatíveis por reputação, estilo × perfil do clube, salário pedido × orçamento e região (bônus do estado natal), cada uma com clube, divisão, meta, salário, duração 1–4 anos, multa nos dois sentidos, bônus por meta, orçamento de transferências, autonomia e cláusula de exclusividade quando houver
**And** técnico sem passado recebe só propostas de Série D e estaduais

**Given** as propostas
**When** o usuário aceita uma
**Then** um `Contract { empregador: Clube }` é criado pela `Career`, as outras expiram e o técnico assume o clube no dia seguinte
**And** negociar (salário, duração, orçamento) gera contraproposta do clube, e recusar todas faz o tempo passar até a próxima leva

**Given** o modo livre
**When** o usuário envia `UserCommand::EscolherClube` no dia 0
**Then** assume qualquer clube, sem avaliação, com contrato padrão do pack

### Story 4.5: Confiança, alerta, ultimato e demissão

As a usuário,
I want que a diretoria e a torcida reajam aos meus resultados,
So that eu viva a pressão do cargo (FR-4, UJ-3).

**Acceptance Criteria:**

**Given** confiança 0–100 de diretoria e torcida
**When** os resultados acontecem
**Then** elas mudam por resultados × meta, × expectativa de força, sequência e clássicos (no 0.1 sem finanças), com velocidade pelo perfil da diretoria (paciente, exigente, política) e margem extra por título ou acesso recente
**And** as 6 primeiras rodadas do contrato são protegidas, salvo goleadas em sequência

**Given** diretoria < 50
**When** o dia fecha
**Then** sai alerta (`InboxItem`, interruptor) com reunião, notícia e meta curta (ex.: 4 pontos em 3 jogos)
**And** < 30 gera ultimato ("os próximos 2 jogos decidem", feed noticia sondagens), e < 15 ou ultimato não cumprido gera demissão com multa paga ao técnico e retorno ao mercado com nova leva de propostas

**Given** torcida < 30
**When** cada semana fecha
**Then** há protesto (evento), o público cai e a diretoria perde pontos

### Story 4.6: Avaliação e relatório de fim de temporada

As a usuário,
I want uma nota da temporada e a meta do ano seguinte,
So that eu saiba como fui avaliado (FR-4).

**Acceptance Criteria:**

**Given** a `Virada`
**When** os relatórios rodam
**Then** cada técnico empregado recebe nota da temporada 0–10 (cumprimento da meta, resultados × expectativa; finanças só no 0.2), comentários estruturados da diretoria e meta da temporada seguinte
**And** uma View `RelatorioTemporada` traz isso pronto para a UI, e a nota alimenta renovação e confiança inicial

### Story 4.7: Contrato e troca de clube do técnico

As a usuário,
I want propostas durante a temporada, renovação, aumento e pedido de demissão,
So that eu gerencie minha carreira como um técnico de verdade (FR-3).

**Acceptance Criteria:**

**Given** um clube que demite o técnico durante a temporada
**When** procura substituto
**Then** pode enviar proposta inclusive ao usuário empregado; aceitar exige multa (o clube atual pode negociar com o interessado) e reduz a reputação de fidelidade
**And** cláusula de exclusividade, quando existe, impede acumular seleção

**Given** nota da temporada boa
**When** o usuário pede renovação ou aumento
**Then** a diretoria responde (aceita, contrapropõe ou recusa) pela Caixa de entrada
**And** pedir demissão exige pagar a multa, salvo cláusula de saída, e exige confirmação com o valor

### Story 4.8: Dança das cadeiras da IA

As a usuário,
I want que técnicos da IA sejam demitidos e contratados,
So that o mundo de técnicos viva sozinho (FR-3).

**Acceptance Criteria:**

**Given** técnicos com `controle: Ia`
**When** a confiança deles cai abaixo do limite
**Then** são demitidos pela mesma regra do usuário, e o clube contrata um técnico livre compatível (o usuário pode receber proposta)
**And** cada troca gera evento de feed ("dança das cadeiras"), e o mercado de técnicos é reposto por técnicos gerados quando escasso (ex-jogadores aposentados entram a partir do 0.2)

### Story 4.9: Ranking nacional de técnicos

As a usuário,
I want um ranking mensal de todos os técnicos,
So that minha reputação e minhas propostas reflitam meu desempenho (FR-5).

**Acceptance Criteria:**

**Given** o 1º dia de cada mês
**When** `MonthStart` roda
**Then** o ranking é recalculado por vitórias ponderadas (força do adversário e peso da competição), títulos, acessos e campanhas acima do esperado, com as 2 últimas temporadas pesando mais
**And** com os demais fatores iguais, quem tem mais títulos e vitórias ponderadas nas 2 últimas temporadas fica à frente (teste)

**Given** o ranking novo
**When** é aplicado
**Then** reputação e salário de mercado dos técnicos são atualizados por comando delta

### Story 4.10: Jornadas UJ-1 e UJ-3 verificadas no core

As a autor,
I want testes de integração que dirigem a carreira só por `UserCommand`s,
So that as jornadas funcionem antes de existir UI.

**Acceptance Criteria:**

**Given** um roteiro de comandos sobre o pack fictício
**When** o teste UJ-1 roda
**Then** cria ficha sem passado, recebe 3–5 propostas de Série D/estaduais, recusa todas, recebe nova leva, aceita uma e chega ao primeiro jogo
**And** o teste UJ-3 força sequência ruim e verifica alerta → ultimato → demissão → nova leva de propostas, com hash determinístico

## Epic 5: Seleções nacionais

O técnico com reputação é convidado por uma seleção, dirige clube e seleção ao mesmo tempo com delegação ao auxiliar, convoca em data FIFA, e as seleções disputam amistosos, eliminatórias, torneio continental e Copa do Mundo com jogadores estrangeiros gerados.

### Story 5.1: Seleções e jogadores do exterior gerados

As a usuário,
I want todas as seleções com elencos plausíveis,
So that o futebol de seleções exista sem simular ligas estrangeiras (FR-7).

**Acceptance Criteria:**

**Given** nações no pack com força, confederação e listas de nomes por nacionalidade
**When** `new_game` roda
**Then** o core gera jogadores que atuam fora do Brasil (inclusive brasileiros no exterior) com `SystemTag::GeracaoInicial`, nomes fictícios por nacionalidade e nível proporcional à força da seleção
**And** o data-builder não gera estrangeiros, e o mesmo pack + seed gera os mesmos estrangeiros

### Story 5.2: Competições de seleções e datas FIFA

As a usuário,
I want amistosos, eliminatórias, torneios continentais e Copa do Mundo no calendário,
So that a seleção tenha agenda própria.

**Acceptance Criteria:**

**Given** `CompetitionDef`s de seleções e as datas FIFA no calendário do pack
**When** a temporada roda
**Then** amistosos (até 8 trocas, ou 11 com acordo), eliminatórias de todas as confederações, torneio continental e Copa do Mundo rodam com o mesmo motor
**And** seleções da IA são dirigidas pela política padrão

### Story 5.3: Cargo vago e convite por reputação

As a usuário,
I want ser convidado quando uma seleção procura técnico e minha reputação basta,
So that eu avance rumo à seleção-alvo (FR-6, UJ-4).

**Acceptance Criteria:**

**Given** uma seleção cujo cargo vaga (demissão, fim de ciclo de Copa, saída)
**When** ela procura técnico
**Then** avalia o ranking exigindo reputação mínima proporcional à força dela, com preferência por técnicos do próprio país
**And** se o usuário qualifica, recebe convite (`InboxItem`, interruptor); senão, a vaga vai para um técnico da IA

**Given** o usuário recusa um convite
**When** a mesma seleção vagar de novo dentro do período de resfriamento do `RuleSet`
**Then** a chance de novo convite dela é reduzida

### Story 5.4: Clube e seleção ao mesmo tempo

As a usuário,
I want dirigir clube e seleção com contratos independentes,
So that eu viva a dupla função (FR-6, AD-16).

**Acceptance Criteria:**

**Given** o usuário aceita a seleção
**When** o contrato é criado
**Then** existe no máximo um `Contract` por tipo de empregador (`Clube`, `Selecao`), os salários se somam, e metas, confiança, avaliação e demissão são separadas
**And** perder um cargo não encerra o outro, e os dois afetam reputação e ranking

**Given** um jogo do clube em data de compromisso da seleção
**When** a `Career` do dia anterior detecta o conflito
**Then** cria `Delegacao { clube, motivo }` e o auxiliar comanda o clube pela política padrão, salvo `UserCommand::EscolherPartida`

### Story 5.5: Convocação

As a usuário,
I want convocar a lista em cada data FIFA,
So that eu monte minha seleção e os clubes sintam o desfalque (FR-7).

**Acceptance Criteria:**

**Given** uma data FIFA próxima e o usuário técnico de seleção
**When** chega o prazo de convocação
**Then** surge `InboxItem` de convocação, e `UserCommand::Convocar(lista)` valida tamanho e elegibilidade (nacionalidade)
**And** sem resposta no prazo, a política padrão convoca

**Given** jogadores convocados
**When** a janela começa
**Then** ficam indisponíveis para os clubes a partir de D+1 até o fim da janela
**And** convocar do próprio clube do usuário gera reação na confiança da diretoria e da torcida

### Story 5.6: Progresso rumo à seleção-alvo e jornada UJ-4

As a usuário,
I want ver minha reputação contra a exigida e quem me observa,
So that eu saiba quanto falta para a seleção-alvo.

**Acceptance Criteria:**

**Given** `ViewRequest::ProgressoSelecao`
**When** a UI pede o painel
**Then** recebe a seleção-alvo, reputação atual × exigida, se o cargo está ocupado (e até quando) e as seleções que observam o técnico com a reputação que cada uma exige

**Given** um roteiro de comandos
**When** o teste UJ-4 roda
**Then** a reputação sobe, chega convite de uma seleção menor, o usuário aceita, convoca numa data FIFA e o auxiliar assume o clube num conflito, com hash determinístico

## Epic 6: Jogar a carreira no navegador e no desktop

As jornadas UJ-1, UJ-3 e UJ-5 jogáveis no navegador e no app desktop: novo jogo, propostas, Início, Caixa de entrada, Calendário, Avançar, salvar/carregar/exportar, configurações, fim de temporada e demissão, sobre o mesmo `GameClient`, com o sistema visual do protótipo e funcionando offline.

### Story 6.1: App nas duas plataformas com `GameClient`

As a usuário,
I want abrir o UaiFoot no navegador e no app desktop e ver a mesma tela,
So that eu jogue onde preferir (FR-17, AD-5).

**Acceptance Criteria:**

**Given** `app/ui` (React 19 + TypeScript strict + Vite 8 com `base` relativo, TanStack Router/Query) e `app/src-tauri` (Tauri 2.13)
**When** o app abre
**Then** a UI fala só com a interface `GameClient` (grupos jogo, saves, settings), implementada por `TauriClient` (`invoke`; engine numa thread própria) e `WorkerClient` (`postMessage`; `uaifoot-web` num Web Worker)
**And** nenhuma tela importa `@tauri-apps/*`, o Worker, `localStorage` ou IndexedDB (regra de lint)

**Given** os dois transportes
**When** carregam uma View
**Then** ambos entregam a mesma string JSON do `serde_json` do engine, obedecendo às regras de DTO (u64 como string, `Money` em centavos < 2^53, mapas como pares, `None` → `null`), e um teste de contrato compara as duas
**And** `app/ui/src/bindings.ts` é gerado por `specta`/`specta-typescript`, e o CI falha se estiver desatualizado e compila o app Tauri em Linux e Windows

**Given** a tela "Sobre"
**When** é aberta nas duas plataformas
**Then** mostra versão do app e `pack_id`

### Story 6.2: Tokens, temas e tipografia

As a usuário,
I want o visual do protótipo em tema escuro e claro, com fonte ajustável,
So that o jogo seja bonito e legível para mim (UX-DR1–4, NFR-5).

**Acceptance Criteria:**

**Given** `theme/tokens.ts`
**When** o tema escuro é aplicado
**Then** usa os fundos `#0F1512`/`#17201B`/`#1E2A23`, bordas `#2A3830`/`#22302A`, texto `#E8EFEA`/`#9FB0A5`, acento `#4ADE80`, âmbar `#F5B841`, vermelho `#F87171` e azul `#93C5FD`, por papéis semânticos (sucesso, alerta, perigo, info, zonas)
**And** existe tema claro com os mesmos papéis, e uma auditoria automatizada (axe no Playwright) confirma contraste AA nos dois

**Given** Inter (texto) e Space Grotesk (números, títulos, camisas) servidas localmente
**When** o usuário ajusta a escala de fonte
**Then** o layout continua funcional em 1366×768 sem scroll horizontal no shell
**And** há escala de espaçamento e raios, alvos ≥ 36 px e ≥ 44 px nos controles principais, foco visível com o acento verde, micro-interações alinhadas ao protótipo `Docs/prototipo-final-uaifoot.html` (barra superior translúcida, cards com luz superior sutil, pílulas de força por faixa, card Hero do próximo jogo com gradiente das cores dos clubes, indicador pulsante `● AO VIVO`) e suporte a `prefers-reduced-motion: reduce`

### Story 6.3: Layout de gestão, navegação e atalhos

As a usuário,
I want sidebar, barra superior com Avançar, atalhos e deep links,
So that eu chegue a qualquer ação comum em até 2 cliques (FR-18, UX-DR5–8, 10, 52).

**Acceptance Criteria:**

**Given** o layout de gestão
**When** um save está aberto
**Then** a sidebar mostra os grupos Principal, Time, Mundo e Gestão a partir de um registro de seções; cada seção aparece quando a tela dela existe e o marco a libera (Treinos, Contratações e Meu clube ficam ocultos no 0.1)
**And** a barra superior mostra clube/temporada, data atual, próximo compromisso, `?` e o botão Avançar

**Given** o registro único `shortcuts.ts`
**When** o usuário pressiona Espaço, Esc, 1–0 ou `?`
**Then** respectivamente avança, fecha/volta, navega pelas seções e mostra o overlay de atalhos (Ctrl+K e o campo de busca entram na Story 8.8)
**And** atalhos não disparam dentro de campos de texto

**Given** o roteador
**When** qualquer entidade é aberta
**Then** ela tem rota com deep link, e voltar e histórico funcionam
**And** todos os textos vêm do catálogo i18next pt-BR (NFR-7), um layout de partida separado existe para a rodada ao vivo, e transições animadas de entrada disparam **apenas na troca de tela/seção** (atualizações de estado dentro da mesma tela ocorrem in-place preservando `scrollTop`, sem piscamento)

### Story 6.4: Componentes de identidade visual

As a usuário,
I want camisas, escudos e bandeiras desenhados,
So that eu reconheça clubes e países em todo lugar (UX-DR13, 14).

**Acceptance Criteria:**

**Given** cores e padrão de uniforme da View (lisa, listras, faixa, diagonal, meio)
**When** o componente Camisa renderiza com um número
**Then** desenha a camisa em SVG/CSS com o número em Space Grotesk

**Given** `Escudo::Pack { pack_id, slug } | Gerado { cores, padrao }`
**When** o host tem aquele `pack_id`
**Then** mostra a imagem do pack; senão, o escudo gerado com cores e iniciais
**And** a Bandeira de país é desenhada localmente, e todos têm nome acessível (texto alternativo)

### Story 6.5: Componentes de interação e feedback

As a usuário,
I want abas, medidores, confirmações, avisos e estados claros,
So that a interface seja consistente e nunca dependa só de cor (UX-DR12, 15, 20, 22, 23, 24, 50, 51).

**Acceptance Criteria:**

**Given** os componentes Pílulas/Abas, Medidor, Diálogo de confirmação, Toast/Banner, Carregamento com progresso, Estado vazio e Dica/Tutorial
**When** são usados
**Then** abas seguem o padrão ARIA tabs com teclado, o medidor sempre mostra valor e rótulo textual (ex.: "48 · alerta"), o diálogo prende e devolve o foco e mostra o resumo do efeito, o carregamento mostra progresso e cancelamento quando suportado, e o estado vazio explica o porquê
**And** modais e gavetas reutilizam o container já aberto ao atualizar seu conteúdo interno (sem piscar nem perder o scroll), toasts exibem barra regressiva de fechamento, avanços de data destacam visualmente a nova data, variações financeiras exibem feedback flutuante (`+R$`/`-R$`), o tutorial é opcional/desligável e as dicas de atributo aparecem ao passar o mouse e ao focar

### Story 6.6: Assistente de novo jogo e ficha do técnico

As a usuário,
I want criar um jogo em etapas e montar meu técnico,
So that eu comece uma carreira em poucos minutos (FR-1, FR-2, UX-DR37, 38).

**Acceptance Criteria:**

**Given** o assistente
**When** o usuário avança pelas etapas pack → ficha do técnico → opções do save → criar
**Then** pode informar a seed ou gerar uma aleatória (vinda do host, `crypto.getRandomValues` ou `getrandom`), copiá-la, escolher modo carreira ou livre e ajustar VAR por competição, nível de caos, interrupções e frequência de autosave
**And** voltar uma etapa não perde dados, e cada etapa valida antes de seguir

**Given** a etapa da ficha
**When** o usuário distribui os pontos
**Then** um contador mostra os pontos restantes de 30, limita cada atributo a 1–20 e exibe a reputação inicial prevista vinda do engine (`PrevisaoReputacao`)
**And** a criação mostra progresso e termina em ≤ 3 s no desktop

### Story 6.7: Início

As a usuário,
I want um painel com o próximo jogo, a confiança, minha posição e as notícias,
So that eu saiba o que fazer a seguir (UX-DR26).

**Acceptance Criteria:**

**Given** um save em andamento
**When** o Início abre
**Then** mostra Próximo jogo (adversário com escudo, data, hora, estádio, competição/rodada; os botões "Ajustar tática" e "Rodada ao vivo" entram nas Stories 7.4 e 7.7), Confiança (diretoria e torcida com valor, rótulo e meta curta ativa), Sua posição (linha da tabela) e Feed do mundo com tags, além da mini-tabela da competição principal com "Ver todas"
**And** no 0.1 não aparecem caixa, folha, salário, satisfação nem propostas de mercado

### Story 6.8: Propostas e escolha do clube

As a usuário,
I want comparar as propostas e escolher meu clube,
So that eu decida onde começar (FR-3, UX-DR39, UJ-1).

**Acceptance Criteria:**

**Given** 3–5 propostas
**When** a tela de propostas abre
**Then** mostra lado a lado clube (escudo), divisão, meta, salário, duração, multa, bônus, orçamento e exclusividade, com Aceitar, Negociar e Recusar
**And** recusar todas mostra o estado "aguardando a próxima leva" com opção de avançar o tempo

**Given** o modo livre
**When** o usuário chega à escolha
**Then** vê a lista de clubes filtrável por divisão e UF e escolhe qualquer um
**And** depois de aceitar, cai no Início com próximo jogo, meta da diretoria e elenco

### Story 6.9: Caixa de entrada

As a usuário,
I want decidir tudo que pede resposta num só lugar,
So that eu resolva pendências e libere o avanço (UX-DR21, 27, FR-8).

**Acceptance Criteria:**

**Given** itens da Caixa (propostas ao técnico, convites, alertas, ultimatos, convocações)
**When** a tela abre
**Then** cada item mostra tag, título, prazo, marcação de urgente, corpo e ações diretas, e depois de decidir mostra o resultado
**And** há contagem de pendentes, filtro urgentes/todos e o banner "Avanço pausado: há N decisões…"

**Given** uma ação irreversível (ex.: aceitar proposta que exige multa)
**When** o usuário clica
**Then** o diálogo de confirmação mostra o efeito (valores, multa) antes de enviar o `UserCommand`

### Story 6.10: Avançar o tempo sem travar a UI

As a usuário,
I want avançar dia a dia ou até o próximo jogo, vendo o progresso,
So that eu feche semanas rápido sem a tela congelar (FR-8, NFR-1).

**Acceptance Criteria:**

**Given** o botão Avançar e seu menu (dia a dia / até o próximo jogo)
**When** o usuário avança
**Then** o host chama `engine::run_until` fora da thread de renderização, a UI mostra progresso e permite cancelar entre dias, e os dados (TanStack Query) são invalidados ao fim de cada dia
**And** com urgentes pendentes o botão fica bloqueado mostrando o motivo, e `Para(interruptor)` leva à Caixa de entrada

**Given** `autosave_devido = true`
**When** o dia fecha
**Then** o host grava o autosave sem pausar o jogo e mostra um toast discreto

### Story 6.11: Calendário

As a usuário,
I want ver o mês com meus jogos e as datas importantes,
So that eu planeje a sequência de jogos (UX-DR28).

**Acceptance Criteria:**

**Given** a tela Calendário (referência `Docs/prototipo-final-uaifoot.html`)
**When** abre
**Then** mostra layout em duas colunas: grade mensal Dom–Sáb com indicação visual de dias livres, filtros ("Todos / Competições / Só Amistosos"), navegação entre meses + botão "Hoje", legenda por tipo com texto (competições, Data FIFA, amistosos, prazos) e, na coluna lateral, o **Detalhe do Dia selecionado** (com escudos, estádio, placar ou ação direta de marcar amistoso no 0.2+) e a lista "Próximos compromissos" sincronizada ao clique com a grade
**And** navegação entre meses funciona por teclado

### Story 6.12: Salvar e carregar no desktop

As a usuário,
I want salvar em slots e carregar minhas carreiras no PC,
So that eu continue de onde parei (FR-20, UX-DR40).

**Acceptance Criteria:**

**Given** o host Tauri
**When** o usuário salva num slot
**Then** a compressão e a gravação rodam fora da thread do engine (temporário + `sync_all` + `rename`) na pasta de `directories` ou na configurada, mantendo os 2 últimos autosaves
**And** a lista de slots mostra nome, clube, data do jogo, versão e pack, e excluir pede confirmação

**Given** um save de `format_version` diferente
**When** o usuário tenta carregar
**Then** vê mensagem clara de versão incompatível, sem travar

**Given** exportar e importar
**When** o usuário usa o diálogo de arquivo
**Then** o `.uaifoot` é exportado e importado (validado como entrada não confiável), e as capabilities do Tauri liberam só comandos do jogo, diálogo de arquivo e a pasta de saves/config

### Story 6.13: Salvar e carregar no navegador

As a usuário,
I want salvar no navegador e levar o save para o PC,
So that eu jogue no intervalo e continue em casa (FR-20, FR-17, UJ-5).

**Acceptance Criteria:**

**Given** o host web
**When** o usuário salva
**Then** o Worker é o único dono do IndexedDB e grava cada save numa única transação, com Web Locks por save (uma aba dona por vez; a segunda aba vê aviso)
**And** o jogo chama `navigator.storage.persist()` e, se negado, mostra banner avisando que o navegador pode apagar dados e sugerindo exportar

**Given** um save exportado no navegador
**When** é importado no desktop (e vice-versa)
**Then** abre no mesmo dia com o mesmo hash, e um teste e2e cobre esse caminho

### Story 6.14: Configurações e Sobre

As a usuário,
I want ajustar o jogo em três níveis,
So that eu adapte o UaiFoot ao meu jeito (FR-36, UX-DR41).

**Acceptance Criteria:**

**Given** a tela de configurações
**When** abre com um save carregado
**Then** mostra as fixas do save (pack, seed, modo, seleção-alvo) só para leitura, as ajustáveis (VAR, nível de caos, o que interrompe, autosave), que enviam `DefinirOpcao`, e as globais via `GameClient.settings` (idioma, tema, escala de fonte, velocidade da rodada ao vivo, nº de threads, pasta de saves)
**And** no navegador, nº de threads e pasta de saves não aparecem, e as globais ficam no armazenamento local do Worker

**Given** a tela Sobre
**When** abre
**Then** mostra versão, `pack_id`, licença e o link do repositório

### Story 6.15: Fim de temporada e demissão

As a usuário,
I want telas próprias para o fim da temporada e para a demissão,
So that esses momentos tenham peso e um próximo passo claro (UX-DR42, 43, UJ-3).

**Acceptance Criteria:**

**Given** a `Virada`
**When** a temporada fecha
**Then** a tela de fim de temporada mostra a nota da temporada, comentários da diretoria, a meta seguinte, campeões, acessos, rebaixamentos, craque e seleção do campeonato

**Given** uma demissão
**When** ela acontece
**Then** a tela mostra a multa recebida e o efeito na reputação e leva direto às novas propostas

### Story 6.16: Erros tratados e relatório de bug

As a usuário,
I want que um erro não derrube o jogo e que eu possa enviar um relatório,
So that o autor consiga reproduzir o problema (NFR-8, AD-14, UX-DR44).

**Acceptance Criteria:**

**Given** um erro do engine ou um pânico no Worker
**When** acontece
**Then** o `GameClient` o converte em erro tratado, a UI mostra a mensagem (chave i18n) e oferece gerar o relatório
**And** o relatório é um zip com último autosave, log de replay e log `tracing` (arquivo rotativo no desktop, buffer em memória na web), salvo na pasta de saves no desktop e baixado no navegador

### Story 6.17: Site offline, seguro e versionado

As a usuário,
I want jogar sem internet e sem perder meu save quando sair versão nova,
So that o jogo seja confiável (NFR-3, AD-13).

**Acceptance Criteria:**

**Given** o build web
**When** é publicado
**Then** a CSP `script-src 'self' 'wasm-unsafe-eval'` vai por `<meta>` (e no Tauri pela config), sem `unsafe-inline` para script, e nenhum `fetch` sai da origem
**And** um Service Worker faz precache por versão de HTML/JS/WASM/`.uaipack`/fontes, e o jogo abre sem rede depois da primeira visita

**Given** uma versão nova publicada em `/vX.Y.Z/`
**When** o usuário está jogando
**Then** um banner oferece recarregar, a versão nova só ativa no reload confirmado, e a versão antiga segue acessível no caminho dela

### Story 6.18: Jornadas UJ-1, UJ-3 e UJ-5 de ponta a ponta

As a autor,
I want testes e2e das jornadas de carreira nas duas plataformas,
So that o 0.1 seja jogável de verdade, não só em partes.

**Acceptance Criteria:**

**Given** Playwright (Chromium, Firefox, WebKit) e tauri-driver (WebView2, WebKitGTK)
**When** a suíte roda em janela 1366×768
**Then** UJ-1 (novo jogo → propostas → Início), UJ-3 (sequência forçada → alerta → ultimato → demissão → novas propostas, com save preparado) e UJ-5 (avançar até o próximo jogo várias vezes, salvar, exportar no navegador, importar no desktop) passam
**And** a auditoria de acessibilidade (axe) passa nas telas visitadas, e a navegação por teclado completa cada jornada

## Epic 7: Dia de jogo na tela

A jornada UJ-2 completa: o usuário ajusta elenco e tática, assiste à rodada ao vivo com narração, intervém no intervalo e nas pausas, e vê as notas com o cálculo no fim.

### Story 7.1: Elenco

As a usuário,
I want ver meu elenco com força, condição, moral e situação,
So that eu decida quem escalar (FR-15, UX-DR29).

**Acceptance Criteria:**

**Given** a tela Elenco
**When** abre
**Then** mostra abas Profissionais/Juniores, filtro por posição (Todos, GOL, DEF, MEI, ATA), ordenação (Nº, Força, Idade, Condição) e as colunas Nº, Pos, Jogador (C de capitão, traços), Caract., Idade, Força, Média ★, Condição (valor + barra), Moral e Situação (suspenso, lesionado N dias, dúvida, pendurado) em texto
**And** juniores mostram faixa de potencial, e no 0.1 não há colunas de contrato, salário ou satisfação nem ações de mercado

**Given** a coluna Nº
**When** o usuário troca o número de um jogador
**Then** envia o `UserCommand` de numeração, com troca automática se o número estiver em uso

### Story 7.2: Ficha do jogador em gaveta

As a usuário,
I want abrir a ficha de qualquer jogador numa gaveta,
So that eu veja os detalhes sem perder o contexto (UX-DR19).

**Acceptance Criteria:**

**Given** qualquer nome de jogador na UI
**When** é clicado (ou ativado por teclado)
**Then** abre a gaveta com camisa e número, bandeira, nome, posição, idade, características, força, clube/divisão, média ★ (jogos), atributos por grupo e estado
**And** Esc fecha e devolve o foco, a gaveta tem deep link, e no 0.1 não mostra salário nem satisfação

### Story 7.3: Campo tático em grade

As a usuário,
I want posicionar os titulares numa grade arrastando ou pelo teclado,
So that eu monte o time do meu jeito (FR-16, UX-DR25).

**Acceptance Criteria:**

**Given** o campo em grade (dimensão do `RuleSet`)
**When** o usuário arrasta um jogador para uma célula, ou seleciona origem e destino por clique ou setas + Enter
**Then** a posição real da célula é aplicada via `DefinirEscalacao`, e a View devolve a familiaridade ("improvisado −25%")
**And** suspensos e lesionados não podem ser soltos no campo, com o motivo exibido

### Story 7.4: Painéis de tática

As a usuário,
I want ajustar formação, postura, estilo, funções e cobradores,
So that a tática pese no resultado (FR-16, UX-DR30).

**Acceptance Criteria:**

**Given** a tela Tática
**When** abre
**Then** mostra os painéis Formação e estilo (com força do time vinda do engine), Postura, Marcação, Concentrar ataques, Capitão e cobradores (ordem de pênalti ↑↓, C, FAL, ESC), Jogador selecionado (função e instruções individuais) e Banco e reservas
**And** os botões Escalação automática e Sugestão de rodízio (< 70% de condição) aplicam o resultado do engine com confirmação, e o card Próximo jogo do Início ganha o botão "Ajustar tática"

### Story 7.5: Partida ao vivo no engine

As a autor,
I want o `MatchDay` do usuário rodando passo a passo com intervenções,
So that assistir e pular deem o mesmo resultado (FR-13, AD-4).

**Acceptance Criteria:**

**Given** um dia com partida do usuário
**When** `advance()` é chamado
**Then** devolve `PreMatch(match_id)`, e a partir daí `match_step(until: Minuto | Fim)` avança todas as partidas do dia juntas, e `PostMatch` só roda quando todas terminam
**And** sem intervenção, `match_step(1)` × N e `match_step(Fim)` dão o mesmo hash

**Given** uma partida aberta
**When** o usuário envia substituição, tática, postura, preleção ou "seguir no sacrifício"
**Then** o `UserCommand` é aplicado no minuto atual e entra no log de replay
**And** o engine pausa sozinho no intervalo e em lesão que exige troca, `save` com partida aberta é recusado, e a sessão de referência de determinismo passa a incluir uma partida ao vivo com intervenção

### Story 7.6: Pré-jogo

As a usuário,
I want ver a provável escalação do adversário antes do apito,
So that eu ajuste minha tática (FR-13).

**Acceptance Criteria:**

**Given** `PreMatch`
**When** a tela de pré-jogo abre
**Then** mostra minha escalação e a provável escalação do adversário (formação, força média, últimos jogos, XI com força), com atalho para a Tática e o botão Iniciar

### Story 7.7: Tela da rodada ao vivo

As a usuário,
I want acompanhar meu jogo em narração e os placares da rodada,
So that eu viva a partida (FR-13, UX-DR31).

**Acceptance Criteria:**

**Given** o layout de partida
**When** o jogo roda
**Then** mostra placar com escudos, minuto, fase, barra de progresso, Iniciar/Pausar, velocidade 1×/2×/4× (relógio do host decidindo quando chamar `match_step`), "Pular para o resultado" e Sair
**And** a narração é montada na UI a partir dos eventos pelo catálogo i18n, com variação sorteada por RNG local de `i18n/`, filtro Completa / Só lances importantes e badges por tipo com texto

**Given** o Avançar recebendo `PreMatch`
**When** chega o dia do jogo
**Then** a UI leva ao pré-jogo, e o card Próximo jogo do Início ganha o botão "Rodada ao vivo"

**Given** um lance revisado pelo VAR
**When** aparece na narração
**Then** é destacado com "VAR em análise", tempo de checagem e decisão

**Given** os painéis laterais
**When** o jogo roda
**Then** mostram estatísticas (posse, finalizações, no alvo, escanteios, faltas, cartões) e os placares dos outros jogos da rodada mudando juntos

**Given** o alternador "Minha partida / Todas as partidas" na tela ao vivo
**When** o usuário ativa "Todas as partidas"
**Then** vê todos os jogos da rodada rodando simultaneamente em grade (escudos, placares, autores de gols, expulsões e minuto), com destaque na própria partida e controles de intervenção habilitados **somente na partida do usuário** (demais jogos são somente leitura)

### Story 7.8: Substituições, intervalo e preleção

As a usuário,
I want trocar jogadores, mudar a tática e falar com o time,
So that eu mude o rumo do jogo (FR-13).

**Acceptance Criteria:**

**Given** uma pausa ou o intervalo (referência `Docs/prototipo-final-uaifoot.html`)
**When** o usuário abre "Substituições e tática"
**Then** vê uma **prancheta visual estilo Brasfoot** com o **mapa do campo dos 11 titulares** posicionados na formação atual (cada card exibindo tag colorida de posição `GOL/ZAG/LAT/VOL/MEI/ATA`, camisa, força, gols/cartões e barra de cansaço/energia em tempo real `⚡%`) ao lado do **banco de reservas ordenado por posição**
**And** ao selecionar um titular no mapa (clique, arrastar ou teclado), ele é marcado como "SAINDO" e o banco destaca automaticamente a compatibilidade de cada reserva (`Natural`, `Adaptado`, `Improvisado −25%`), exibindo o contador de trocas (`0/5`), paradas e regras de substituição visíveis
**And** no intervalo (`45'`) abre o **Vestiário unificado** já contendo o mapa de substituições + banco, ajuste de formação/postura e a **preleção** (*Motivar / Cobrar / Calma*) com efeito/reação vindos do engine; escolher uma preleção **apenas aplica e destaca a escolha sem iniciar o 2º tempo automaticamente**, e o usuário pode minimizar o vestiário para ver a Live Table antes de clicar explicitamente em **"Confirmar e Iniciar 2º Tempo"**

**Given** lesão sem trocas disponíveis
**When** o jogo pausa
**Then** o usuário escolhe "seguir no sacrifício" (−40%) ou ficar com 10

### Story 7.9: Pós-jogo com notas e cálculo

As a usuário,
I want ver as notas em estrelas com o cálculo de cada uma,
So that eu entenda o desempenho de cada jogador (FR-14, UX-DR16).

**Acceptance Criteria:**

**Given** o fim da partida
**When** a tela pós-jogo abre
**Then** cada jogador tem estrelas de 0,5 a 10 (ou "s/n") com valor numérico acessível, e um painel expansível mostra item a item o cálculo vindo da View
**And** o craque do jogo é destacado, os jogadores da seleção da rodada são marcados, e a classificação resumida da competição (o mesmo componente do Início) aparece atualizada
**And** exibe o resumo de impacto da partida em **4 blocos estruturados** (referência `Docs/prototipo-final-uaifoot.html`): (1) Campeonato & Posição com pontos ganhos e variação de posição (ou classificação/eliminação em mata-mata), (2) Destaques da Partida (craque + posse/finalizações/gols), (3) Torcida & Diretoria com deltas de confiança e avaliação, e (4) Estádio com lotação %, renda bruta, despesas e lucro líquido (quando finanças estiverem ativas a partir do 0.2/0.4)

### Story 7.10: Jornada UJ-2 de ponta a ponta

As a autor,
I want um teste e2e da semana de jogo nas duas plataformas,
So that a UJ-2 continue jogável a cada mudança.

**Acceptance Criteria:**

**Given** um save preparado com urgente pendente e jogo no sábado
**When** a suíte e2e roda (Playwright + tauri-driver)
**Then** resolve a Caixa, ajusta escalação por teclado, avança até o jogo, assiste com intervenção no intervalo, enfrenta lesão sem trocas (time com 10) e chega às notas com o cálculo
**And** pular o mesmo jogo num save idêntico produz o mesmo placar

## Epic 8: Explorar o mundo

O usuário navega pelo mundo inteiro: competições, clubes, técnicos, sua carreira e a seleção, com busca global, tabelas avançadas e o feed com ticker, cumprindo a UJ-4 na tela.

### Story 8.0: Adequação e modernização da UI/UX

As a usuário,
I want uma interface moderna que funcione igual no celular, no navegador e no desktop,
So that eu consiga jogar em qualquer aparelho (FR-17, FR-18, FR-50, NFR-5, NFR-6, AD-28, UX-DR53–60).

**Acceptance Criteria:**

**Given** o app desktop compilado, sem `UAIFOOT_PACKS_DIR` e aberto de qualquer pasta
**When** o usuário cria um novo jogo
**Then** o pack de exemplo é encontrado e a carreira é criada

**Given** as telas existentes em 360×800, 390×844, 844×390, 768×1024 e 1366×768
**When** o usuário percorre novo jogo, propostas, Início, Caixa, Calendário, Elenco e Configurações só com toque
**Then** nada fica cortado ou fora de alcance, a navegação segue a faixa (UX-DR53–56) e os valores não quebram linha

**Given** Configurações, Propostas e Caixa de entrada
**When** são exibidas
**Then** as seções ficam legíveis em sequência ou grade 2×2, e uma proposta recusada ao assinar com outro clube não diz "Prazo vencido"

**Given** o menu e o feed
**When** uma seção ainda não tem tela ou um evento ocorre
**Then** a seção não aparece e o evento tem texto específico

**Given** uma carreira em um clube
**When** o usuário vê qualquer tela, no tema escuro ou claro
**Then** acento e superfícies usam tons suaves das cores do clube, com contraste AA, inclusive em clube preto e branco (UX-DR61–63)

**Given** o contrato visual (`DESIGN.md`, `EXPERIENCE.md`, `mockups/inicio.html`)
**When** a story é concluída
**Then** ícones, Início, tela inicial, formulários, movimento, carregamento, tipografia e espaços seguem o contrato (UX-DR57–58, UX-DR64)
**And** o CI mede elementos fora de alcance e compara screenshots nos tamanhos do AD-28
**And** axe passa nos temas escuro e claro, e as jornadas rodam em WebKit com perfil de iPhone (UX-DR65)

### Story 8.1: Tabela de dados avançada

As a usuário,
I want escolher colunas, ordenar, salvar filtros, observar e comparar jogadores,
So that eu ache rápido quem procuro (FR-18, UX-DR18).

**Acceptance Criteria:**

**Given** uma tabela de jogadores (TanStack Table + Virtual) com dados paginados e filtrados no engine
**When** o usuário escolhe colunas, ordena e salva um filtro com nome
**Then** o filtro salvo reaparece nas próximas sessões (configuração global por save)
**And** listas longas rolam sem travar, e estados vazios explicam o porquê

**Given** a ação Observar
**When** o usuário marca um jogador
**Then** ele entra na lista de observados do save (via `UserCommand`)
**And** selecionar 2–3 jogadores abre a comparação lado a lado de atributos e estado

### Story 8.2: Competições: tabelas, zonas e artilharia

As a usuário,
I want ver as tabelas de todas as competições com as zonas,
So that eu acompanhe o campeonato (FR-9, UX-DR17, 32).

**Acceptance Criteria:**

**Given** a tela Competições
**When** abre
**Then** tem abas Série A, B, C, D, Copa do Brasil, Copa do Nordeste, Copa Sul-Sudeste, Copa Verde, Supercopa e Estaduais, com o resumo do regulamento
**And** a tabela mostra #, Clube, P, J, V, E, D, GP, SG e Zona, com badge de zona em texto + cor + ícone (título, Libertadores, Pré-Libertadores, Sul-Americana, acesso, playoff, rebaixamento) vinda pronta da View, além da artilharia e da última rodada

### Story 8.3: Competições: grupos, chaves e seleção da rodada

As a usuário,
I want ver grupos, mata-matas, estaduais e a seleção da rodada,
So that eu entenda cada formato (UX-DR32).

**Acceptance Criteria:**

**Given** competições com grupos ou mata-mata
**When** a aba abre
**Then** mostra grupos, chave do mata-mata com placares (ida e volta, pênaltis) e cards de campeão e vice quando encerrada
**And** a seleção da rodada e do campeonato aparece num campo com camisas e média ★, e a aba Estaduais lista as 27 UFs com Campeão, Vice, Final e Clubes

### Story 8.4: Clubes e ficha do clube

As a usuário,
I want navegar por todos os clubes e abrir a ficha de cada um,
So that eu conheça adversários e o mundo (UX-DR33).

**Acceptance Criteria:**

**Given** a tela Clubes
**When** abre
**Then** tem abas por divisão + Todas, busca e colunas Clube, Divisão, UF, Técnico, Estádio, Força média e Reputação
**And** a ficha do clube (deep link) mostra fatos (técnico, estádio/capacidade, posição), elenco com Observar e últimos jogos

### Story 8.5: Técnicos e ranking

As a usuário,
I want ver o ranking nacional de técnicos e a ficha de cada um,
So that eu compare minha carreira com a dos outros (FR-5, UX-DR34).

**Acceptance Criteria:**

**Given** a tela Técnicos
**When** abre
**Then** lista #, Técnico, Clube, Idade, Estilo, Nota e Pontos do ranking mensal
**And** a ficha do técnico mostra idade, estilo, ranking, nota, títulos, reputação e histórico de clubes

### Story 8.6: Carreira

As a usuário,
I want ver minha ficha, meus atributos, meu contrato e minha avaliação,
So that eu acompanhe minha evolução como técnico (UX-DR36).

**Acceptance Criteria:**

**Given** a tela Carreira
**When** abre
**Then** mostra a ficha do técnico, os 6 atributos (1–20) com dicas, contrato(s) (salário do técnico, duração, multa, bônus, cláusulas), nota da temporada × esperado e posição no ranking
**And** as ações pedir renovação/aumento e pedir demissão ficam a ≤ 2 cliques, com confirmação do efeito

### Story 8.7: Seleção: progresso e convocação

As a usuário,
I want acompanhar a seleção-alvo e convocar quando for técnico,
So that eu persiga e exerça o cargo (FR-6, FR-7, UX-DR35).

**Acceptance Criteria:**

**Given** a tela Seleção sem cargo
**When** abre
**Then** mostra a seleção-alvo com medidor de reputação atual × exigida, situação do cargo e seleções que observam o técnico

**Given** o usuário técnico de seleção
**When** abre a convocação de uma data FIFA
**Then** monta a lista numa tabela filtrável de elegíveis (com clube, força e condição), vê os jogos da data e os conflitos com o clube (com opção de escolher qual partida dirigir)

### Story 8.8: Busca global

As a usuário,
I want buscar qualquer jogador, clube, técnico ou competição com Ctrl+K,
So that eu chegue a qualquer ficha em segundos (UX-DR9).

**Acceptance Criteria:**

**Given** o overlay de busca
**When** o usuário pressiona Ctrl+K (registrado em `shortcuts.ts`) ou clica no campo de busca da barra superior e digita
**Then** recebe resultados paginados do engine, agrupados por tipo com subtítulo, navegáveis por setas e Enter, abrindo a ficha correspondente
**And** Esc fecha e devolve o foco

### Story 8.9: Feed e ticker

As a usuário,
I want ler as notícias do mundo e ver o ticker enquanto o tempo passa,
So that eu sinta o mundo vivo (FR-19, UX-DR11).

**Acceptance Criteria:**

**Given** a tela de feed (no Início e em página própria)
**When** abre
**Then** lista eventos montados pelo catálogo i18n com filtros por clube, competição e tipo, e cada nome é link para a ficha
**And** o ticker no rodapé mostra os eventos durante o avanço e as rodadas, nunca os `Silencioso`

**Given** a configuração de prioridade por tipo
**When** o usuário muda um tipo para Interrompe, Feed ou Silencioso
**Then** a mudança vai por `DefinirOpcao` e vale a partir do dia seguinte

### Story 8.10: Jornada UJ-4 e regra dos 2 cliques

As a autor,
I want um teste e2e da UJ-4 e uma verificação da regra dos 2 cliques,
So that a navegação do 0.1 fique garantida.

**Acceptance Criteria:**

**Given** um save preparado com reputação perto da exigida
**When** a suíte e2e roda
**Then** recebe o convite na Caixa, aceita, convoca na tela Seleção, avança e vê o auxiliar assumir o clube no conflito
**And** um teste percorre as ações comuns (escalar, responder item, ver tabela, abrir ficha, salvar, avançar) e confirma que cada uma fica a ≤ 2 cliques do Início

## Epic 9: Pack real e release

O mantenedor gera o pack real 2027 a partir de fontes públicas com um comando, aplica a lista de exclusão, valida e publica o release 0.1 nas duas plataformas com o mesmo `.uaipack`, fechando o critério de pronto do marco.

### Story 9.1: Levantamento dos dados pendentes

As a mantenedor,
I want os dados que faltam levantados e curados,
So that o pack real modele o futebol brasileiro de 2027 (FR-9, FR-10, FR-22).

**Acceptance Criteria:**

**Given** as pendências de `real-data.md`
**When** o levantamento termina
**Then** `crates/data-builder/curated/` contém, com fonte registrada: formato 2027 e vagas dos 27 estaduais (incluindo AP, MT, MS, RN), pontuação dos 235 clubes do Ranking CBF e a metodologia (ou a fórmula provisória marcada), rebaixados da Série A, campeão da Copa do Brasil, 12º clube da Sul-Sudeste e as 8 consultas SPARQL escritas e executadas
**And** Wikipédia e BID da CBF não aparecem como fonte

### Story 9.2: data-builder `fetch`

As a mantenedor,
I want baixar as fontes públicas uma vez para um cache,
So that o build seja offline e reproduzível (FR-22, AD-12).

**Acceptance Criteria:**

**Given** `data-builder fetch`
**When** roda
**Then** baixa Wikidata (`User-Agent` identificado do projeto, sem dados pessoais, lotes de 30, respeitando `Retry-After`), openfootball/south-america e transfermarkt-datasets para o cache (no `.gitignore`)
**And** reexecutar só baixa o que falta ou expirou

### Story 9.3: data-builder `build`

As a mantenedor,
I want gerar o pack real offline e determinístico a partir do cache,
So that o mesmo cache sempre produza o mesmo pack (FR-22).

**Acceptance Criteria:**

**Given** o cache e os dados curados
**When** `data-builder build` roda
**Then** casa jogadores entre fontes na ordem do doc de extração, usa CSV `.csv.gz` como intermediário, filtra vínculos antigos, gera slugs estáveis (`jog-<fonte>-<id>`; clubes legíveis) e registra `source` em cada registro
**And** completa lacunas por geração determinística (seed fixa) para garantir 23 profissionais (3/8/7/5) + 7 juniores por clube, gera patrocinadores e árbitros sempre fictícios e cobre ~160 clubes nacionais + demais clubes dos estaduais

**Given** casos ambíguos
**When** o build termina
**Then** eles ficam fora do pack e são gerados, e o build escreve relatório de cobertura (% de jogadores reais por clube) e de conflitos
**And** rodar o build duas vezes com o mesmo cache produz `.uaipack` com o mesmo `pack_id`

### Story 9.4: Escudos reais com fallback

As a mantenedor,
I want escudos reais no pack quando houver fonte,
So that cada clube seja reconhecível (FR-21).

**Acceptance Criteria:**

**Given** a fonte de escudos decidida (questão em aberto; esta história fica bloqueada até a decisão)
**When** o build roda
**Then** grava `assets/escudos/<slug>.png` dentro do `.uaipack` com fonte registrada, e clubes sem escudo ficam com o gerado a partir das cores e do padrão do uniforme
**And** escudos nunca vão para o save

### Story 9.5: Lista de exclusão e processo de remoção

As a pessoa ou clube que pediu remoção,
I want que meus dados reais saiam do próximo release,
So that meu pedido seja respeitado (FR-23).

**Acceptance Criteria:**

**Given** uma entrada em `exclusoes.ron`, chaveada pelo identificador da fonte
**When** o build roda
**Then** nome, slug, cores, escudo e imagem daquela entidade são trocados por fictícios, e um teste confirma que o item excluído não aparece real no pack
**And** o README e um issue template documentam como pedir remoção

### Story 9.6: Pipeline de release

As a mantenedor,
I want que uma tag publique desktop e web com o mesmo pack,
So that cada release seja consistente e validado (FR-21, AD-12, AD-18).

**Acceptance Criteria:**

**Given** a tag `vX.Y.Z`
**When** o job de release roda no GitHub Actions
**Then** executa `data-builder build` (cache do job), aplica `exclusoes.ron`, roda `uaifoot pack validate`, produz um único `brasil-2027.uaipack` e o empacota sem alteração no `.msi`, `.AppImage`, `.deb` e no site em `/vX.Y.Z/` do GitHub Pages, com a raiz redirecionando para a última versão
**And** sem `pack validate` verde nada é publicado, os 0.x saem como GitHub pre-release, desktop e web saem do mesmo commit, e o pack real nunca é commitado

**Given** a licença do código (questão em aberto)
**When** é decidida
**Then** o arquivo de licença entra no repositório e na tela Sobre antes do primeiro release público

### Story 9.7: Fechamento do marco 0.1

As a autor,
I want verificar todos os critérios de pronto do 0.1 com o pack real,
So that o marco seja fechado com evidência (NFR-11, SM-1, SM-2).

**Acceptance Criteria:**

**Given** o candidato a release com o pack real
**When** o checklist do 0.1 roda
**Then** 10 temporadas rodam sem erro, `calibrate` fica nas faixas, a sessão de referência dá o mesmo hash em Linux 1T/NT, Windows e navegador, o `bench` cumpre o NFR-1 e as suítes e2e UJ-1 a UJ-5 passam nas duas plataformas
**And** uma verificação automática confirma que "Prancheta", "Brasfoot" e "sucessor" não aparecem em código, UI nem textos distribuídos (NFR-10)

## Epic 10: Mundo vivo (0.2)

O mundo se sustenta por décadas: jogadores evoluem, se aposentam e dão lugar a regens; o usuário treina o elenco, cuida da base e marca amistosos; os clubes têm finanças que pesam na diretoria. Pronto quando 20 temporadas rodam com ligas estáveis e sem quebradeira generalizada da IA.

### Story 10.1: Evolução por idade e potencial

As a usuário,
I want que meus jogadores evoluam com a idade e os minutos,
So that apostar em jovens valha a pena (FR-24).

**Acceptance Criteria:**

**Given** a curva de idade do `RuleSet` em tabela inteira (sobe até ~27, estável até ~30, cai depois) e o potencial oculto
**When** o processamento periódico de evolução roda
**Then** os atributos de cada jogador se movem rumo ao potencial, acelerados por minutos jogados, nível da liga, estrutura de treino e média ≥ 7 em jogadores ≤ 23, com variação aleatória por jogador (stream próprio)
**And** estrangeiros gerados evoluem pela mesma regra, e o atributo Desenvolvimento do técnico acelera os jovens do clube dele

### Story 10.2: Aposentadoria e regens

As a usuário,
I want jogadores se aposentando e jovens da base chegando todo ano,
So that o mundo não envelheça (FR-24).

**Acceptance Criteria:**

**Given** a `Virada`
**When** o passo aposentadoria/regens roda
**Then** jogadores se aposentam com probabilidade crescente a partir de ~33 (antes com queda de rendimento), e cada clube recebe regens em quantidade e qualidade proporcionais à base, com nomes das listas por nacionalidade, criados via `Command::Create`, podendo regens raros de potencial `Generational` já nascerem com o título permanente de **Craque** (escalado pelo nível da base)
**And** aposentados podem virar técnicos da IA, e IDs de aposentados nunca são reutilizados

### Story 10.3: Lesões por condição e sequência

As a usuário,
I want que o desgaste aumente o risco de lesão,
So that o rodízio do elenco importe (FR-25).

**Acceptance Criteria:**

**Given** jogadores com condição baixa e sequência de jogos
**When** jogam
**Then** o risco de lesão cresce conforme o `RuleSet`, e a duração vai de dias a meses
**And** lesões em treino físico intenso também podem ocorrer

### Story 10.4: Treinos

As a usuário,
I want definir a intensidade e o plano de treino da semana e treinos individuais,
So that eu prepare o time para o próximo jogo (FR-25, UX-DR45).

**Acceptance Criteria:**

**Given** a tela Treinos (sidebar libera o item no 0.2)
**When** o usuário define intensidade (Leve/Normal/Forte), o plano por dia (Físico, Tático, Técnico, Bolas paradas, Recuperação, Folga; dia de jogo fixo) e treinos individuais
**Then** o engine aplica os efeitos (condição, entrosamento, grupos de atributos, risco de lesão) e a View mostra o efeito previsto para o próximo jogo com avisos (físico na véspera, sem tático com formação nova, intensidade forte com time desgastado)
**And** sem plano definido, a política padrão aplica um plano equilibrado

### Story 10.5: Base sub-21

As a usuário,
I want gerir os juniores e promovê-los a qualquer momento,
So that eu revele talentos (FR-25, UX-DR45).

**Acceptance Criteria:**

**Given** a tela Base
**When** abre
**Then** lista os juniores com posição, características, idade, força, faixa de potencial e selo **Craque** (quando o júnior já nasceu com o título), com o botão Promover (efeito imediato no elenco profissional)
**And** juniores podem ser escalados em amistosos

### Story 10.6: Amistosos e torneios de pré-temporada

As a usuário,
I want marcar amistosos e disputar torneios de pré-temporada e de verão,
So that eu ganhe ritmo e renda (FR-25, UX-DR45).

**Acceptance Criteria:**

**Given** o Calendário (referência `Docs/prototipo-final-uaifoot.html`)
**When** o usuário clica num dia livre ou no botão "Marcar Amistoso"
**Then** abre um modal completo permitindo escolher **a data exata** (com validação em tempo real bloqueando datas passadas ou já ocupadas por outro jogo), o **mando de campo** (Casa com estimativa de público/renda ou Fora) e **qualquer clube adversário do mundo** (Séries A–D e estrangeiros) com filtro por divisão e busca por nome/sigla
**And** o amistoso entra na agenda jogável (inclusive no Campo 2D ao vivo), pode ser cancelado antes de ocorrer, gera bilheteria/desgaste/notas, mas **não altera pontos nem saldo na tabela oficial ou Live Table**; torneios de pré-temporada e de verão aparecem como convites opcionais com renda e ritmo

### Story 10.7: Finanças do clube

As a usuário,
I want caixa, receitas e despesas com relatório mensal,
So that dinheiro passe a ser uma restrição real (FR-26, UX-DR46).

**Acceptance Criteria:**

**Given** clubes com caixa inicial do pack
**When** os dias passam
**Then** entram bilheteria (público × preço), TV por divisão e posição, premiação e vendas, e saem folha, manutenção e juros, tudo por comando delta em `Money`, e o bicho do craque do jogo é pago em dobro
**And** `proptest` confirma conservação do dinheiro, e o relatório mensal sai no `MonthStart` com histórico

**Given** a UI
**When** o usuário abre o Início
**Then** vê caixa e folha, e uma tela de relatório financeiro mostra o mês e o histórico

### Story 10.8: Orçamento da diretoria e crise financeira

As a usuário,
I want orçamento de transferências e teto salarial definidos pela diretoria,
So that eu gerencie dentro dos limites (FR-26).

**Acceptance Criteria:**

**Given** a `Virada`
**When** a diretoria define a temporada
**Then** fixa orçamento de transferências e teto salarial conforme caixa e receitas

**Given** saldo negativo prolongado
**When** os meses passam
**Then** vêm salários atrasados (moral cai), venda forçada (no 0.2, venda simplificada para clube gerado ou da IA) e, no limite, transfer ban, cada um com evento no feed e item na Caixa quando for o clube do usuário

### Story 10.9: Finanças na confiança e na nota

As a usuário,
I want que a gestão financeira pese na minha avaliação,
So that gastar mal tenha consequência (FR-4, FR-26).

**Acceptance Criteria:**

**Given** a confiança da diretoria
**When** as finanças pioram ou o orçamento é desrespeitado
**Then** a diretoria perde confiança com peso alto (doc de regras), e a nota da temporada passa a incluir finanças e evolução de jovens
**And** os testes UJ-3 seguem verdes

### Story 10.10: Fechamento do marco 0.2

As a autor,
I want simular 20 temporadas e medir a saúde do mundo,
So that o 0.2 tenha evidência de estabilidade (NFR-11).

**Acceptance Criteria:**

**Given** `uaifoot sim --seasons 20 --report`
**When** roda com o pack fictício e com o real
**Then** o relatório mostra o nível médio de cada liga por temporada dentro de uma faixa de estabilidade documentada, e a fração de clubes da IA em crise abaixo do limite definido
**And** os critérios do 0.1 seguem verdes, e a UJ-5 (décadas) roda completa

## Epic 11: Mercado (0.3)

O usuário compra, vende e empresta jogadores em duas janelas, negocia com clube, jogador e empresário, e lida com satisfação e promessas, enquanto a IA mantém elencos plausíveis negociando entre si, com rumores no feed.

### Story 11.1: Contratos de jogador e Central de contratos

As a usuário,
I want ver vencimentos, multas e bônus do elenco com alertas,
So that eu não perca jogadores por descuido (FR-27, UX-DR47).

**Acceptance Criteria:**

**Given** contratos de jogador com salário, duração, multa, bônus (gol, jogo, título) e cláusula de aumento
**When** faltam 12 e 6 meses para o fim
**Then** saem alertas (evento + item na Caixa para o clube do usuário)
**And** a Central de contratos lista vencimentos, multas e bônus com filtros, e o Elenco ganha as colunas Contrato e Salário

### Story 11.2: Janelas, inscrição e limites

As a usuário,
I want janelas de transferência e limites de inscrição do pack,
So that o mercado siga o regulamento (FR-27).

**Acceptance Criteria:**

**Given** duas janelas por ano no pack
**When** a janela está fechada
**Then** só jogadores sem contrato podem ser contratados
**And** limites de inscritos por competição (ex.: teto de 50 na Série A, 12 jogos para trocar de clube na mesma competição) e de estrangeiros (8 por partida) são aplicados na escalação e na inscrição

### Story 11.3: Proposta ao clube

As a usuário,
I want propor compra, empréstimo ou troca com parcelas e bônus,
So that eu reforce meu elenco (FR-27, FR-28).

**Acceptance Criteria:**

**Given** um jogador de outro clube
**When** o usuário propõe (compra definitiva, empréstimo com/sem opção, troca; valor, parcelas, percentual de revenda, bônus)
**Then** a proposta é validada contra orçamento e transfer ban, e a resposta (aceite, recusa ou contraproposta com prazo) chega na Caixa em até N dias
**And** propostas recebidas por jogadores do usuário também chegam na Caixa com Aceitar, Contrapropor e Recusar

### Story 11.4: Negociação com jogador e empresário

As a usuário,
I want negociar salário, duração, luvas e multa com o jogador e o empresário,
So that eu feche a contratação (FR-28).

**Acceptance Criteria:**

**Given** um acordo com o clube
**When** começa a negociação pessoal
**Then** o empresário tem personalidade (ganancioso, leal, apressado) que altera exigências e prazos, e o atributo Negociação do técnico melhora os valores
**And** acordo fechado cria o contrato e move o jogador na data certa, e confirmações mostram o efeito no orçamento e na folha

### Story 11.5: Livres, pré-contrato e juniores de outros clubes

As a usuário,
I want contratar livres, assinar pré-contratos e buscar juniores de outros clubes,
So that eu monte elenco com pouco dinheiro (FR-27).

**Acceptance Criteria:**

**Given** um jogador nos últimos 6 meses de contrato
**When** o usuário oferece pré-contrato
**Then** pode assinar, e o jogador chega ao fim do contrato atual; antes dos 6 meses a opção não existe

**Given** um júnior de outro clube
**When** é contratado
**Then** a compensação de formação é paga ao clube formador

### Story 11.6: Tela de Contratações e ações no Elenco

As a usuário,
I want buscar, observar e propor num só lugar,
So that o mercado fique a ≤ 2 cliques (FR-27, UX-DR47).

**Acceptance Criteria:**

**Given** a tela Contratações (sidebar libera no 0.3)
**When** abre
**Then** mostra o cabeçalho da janela (prazo, orçamento, estrangeiros por jogo), abas Busca / Observados / Propostas, filtros (compra/empréstimo, posição, idade, força, valor, divisão, Livres) e colunas com Observar e Propor
**And** o Elenco ganha o menu Ações (renovar, disponibilizar para empréstimo, colocar à venda, vender agora), e a gaveta do jogador ganha Fazer proposta / Oferecer contrato

### Story 11.7: IA de mercado

As a usuário,
I want que os clubes da IA contratem e vendam entre si,
So that o mundo se mova sem mim (FR-29).

**Acceptance Criteria:**

**Given** a etapa `Market`
**When** roda em paralelo por clube
**Then** cada clube avalia carências por posição, idade do elenco e orçamento e gera intenções, e os conflitos são resolvidos em sequência por `order_key`
**And** transferências e renovações da IA aparecem no feed, e o hash segue idêntico com 1 e N threads

### Story 11.8: Rumores

As a usuário,
I want rumores que antecedem negociações,
So that o feed fique vivo e imprevisível (FR-29).

**Acceptance Criteria:**

**Given** uma negociação da IA ou uma sondagem
**When** é iniciada
**Then** parte delas gera rumor no feed antes, e parte dos rumores não se confirma (probabilidade no `RuleSet`)

### Story 11.9: Satisfação e pedidos dos jogadores

As a usuário,
I want que meus jogadores fiquem satisfeitos ou não e façam pedidos,
So that a gestão do grupo importe (FR-30).

**Acceptance Criteria:**

**Given** satisfação 0–100 por jogador
**When** os dias passam
**Then** ela muda por minutos × status esperado, posição improvisada, resultados e salário × colegas, e o atributo Gestão de elenco reduz as quedas
**And** o Elenco e a gaveta do jogador ganham a coluna/campo Satisfação, e gatilhos (jogar bem ganhando abaixo da média, sondagem, banco prolongado) geram pedidos de aumento, renovação, saída ou rescisão na Caixa, com Aceitar, Prometer, Recusar e Colocar à venda

### Story 11.10: Promessas, líderes e número de camisa

As a usuário,
I want promessas registradas e líderes influenciando o grupo,
So that minhas decisões tenham memória (FR-30, FR-16).

**Acceptance Criteria:**

**Given** uma promessa (ex.: titular em 5 jogos)
**When** é descumprida
**Then** a satisfação do jogador e dos amigos dele cai, e líderes espalham ou seguram a insatisfação
**And** titulares com satisfação média < 30 derrubam a moral do time e a confiança da diretoria, e o jogador que pediu um número e não ganhou fica insatisfeito

### Story 11.11: Fechamento do marco 0.3

As a autor,
I want verificar que a IA mantém elencos plausíveis por 20 temporadas,
So that o 0.3 tenha evidência (NFR-11).

**Acceptance Criteria:**

**Given** `uaifoot sim --seasons 20 --report`
**When** roda
**Then** todo clube termina cada janela com elenco mínimo válido e distribuição de idade e força plausível (limites documentados)
**And** uma negociação completa (clube → jogador → empresário) é coberta por teste e2e, e os critérios anteriores seguem verdes

## Epic 12: Meu clube (0.4)

O usuário administra o estádio (setores, preços, obras, gramado, aluguel) e os patrocínios com metas, e vê a galeria de troféus, com efeitos visíveis e calibrados no caixa e no público.

### Story 12.1: Setores, preços e público

As a usuário,
I want ajustar preços por setor e por competição,
So that eu equilibre público e renda (FR-31).

**Acceptance Criteria:**

**Given** um estádio com setores (arquibancada, cadeiras, camarotes, visitante) e capacidade
**When** o usuário ajusta o preço de um setor para uma competição
**Then** o público projetado depende de preço, fase do time, rival e capacidade, e sócio-torcedor dá desconto e público garantido
**And** o fator casa cresce com público e lotação e entra na força da partida, e preço do ingresso pesa na torcida

### Story 12.2: Obras e estrutura

As a usuário,
I want obras de estádio, CT e base com custo e prazo,
So that eu invista no futuro do clube (FR-31).

**Acceptance Criteria:**

**Given** a lista de obras (ampliação de setores, cobertura, gramado, iluminação, camarotes, CT, base)
**When** o usuário inicia uma obra com confirmação de custo e prazo
**Then** o custo sai do caixa, a capacidade pode cair durante a execução e o efeito entra ao fim
**And** CT melhora o treino e base melhora quantidade e qualidade dos regens

### Story 12.3: Gramado, clima, altitude, manutenção, exigências e aluguel

As a usuário,
I want cuidar do gramado, cumprir as exigências das competições e sentir o peso do clima e da altitude no jogo,
So that as condições do campo alterem de forma realista o rendimento, o desgaste, as lesões e a renda (FR-31).

**Acceptance Criteria:**

**Given** o gramado (`0..=100`), a altitude do estádio (`altitude_m`), o clima determinístico da partida (`Normal`, `Chuva`, `ChuvaForte`, `CalorIntenso`) e a manutenção mensal proporcional ao tamanho
**When** há jogos seguidos, chuva, calor intenso, altitude elevada ou falta de manutenção
**Then** a qualidade do gramado cai (agravada por chuva e sequência), elevando lesões e reduzindo o rendimento técnico/aumentando variância em `match_sim` e reduzindo público; chuva forte aumenta faltas/escorregões e reduz precisão de passe/finalização; calor intenso e altitude elevada (acima do limiar do `RuleSet`, com aclimatação do mandante) aumentam o desgaste físico (`queda_condicao`) e reduzem vigor do visitante na partida
**And** sem capacidade mínima ou iluminação exigidas, o clube joga em estádio emprestado e perde parte da renda; o estádio pode ser alugado fora das datas de jogo e, de forma probabilística determinística (`SeedTree`), a diretoria também pode alugar o estádio para shows em datas livres — gerando receita extra no caixa, desgaste acentuado no gramado e aviso na Caixa de Entrada

### Story 12.4: Patrocínio

As a usuário,
I want negociar cotas de patrocínio com fixo e bônus por meta,
So that as metas pesem nas minhas decisões (FR-32).

**Acceptance Criteria:**

**Given** cotas master, material esportivo, secundárias e naming rights
**When** chegam propostas por reputação, divisão e campanha
**Then** o usuário aceita, recusa ou negocia valor e duração pela Caixa, e cada contrato tem fixo, bônus por meta, multa por rescisão e saída automática em caso de rebaixamento
**And** os pagamentos e bônus entram no caixa pelas regras de cada cota

### Story 12.5: Tela Meu clube

As a usuário,
I want uma tela com estádio, patrocínios, diretoria e troféus,
So that eu administre o clube a ≤ 2 cliques (FR-18, UX-DR48).

**Acceptance Criteria:**

**Given** a tela Meu clube (sidebar libera no 0.4)
**When** abre
**Then** mostra setores com preço −/+, ocupação, público projetado e renda por jogo; obras disponíveis e em andamento; patrocínios com fixo, bônus de cada meta, pago e a conquistar; diretoria (perfil, confiança, metas); e galeria de troféus
**And** as metas de patrocínio aparecem no Início (ex.: "terminar no G5 rende bônus de R$ 4 mi")

### Story 12.6: Fechamento do marco 0.4

As a autor,
I want comprovar que estádio e patrocínio afetam caixa e público de forma calibrada,
So that o 0.4 tenha evidência (NFR-11).

**Acceptance Criteria:**

**Given** o relatório de simulação de 20 temporadas
**When** roda
**Then** mostra a contribuição de bilheteria e patrocínio no caixa por divisão dentro de faixas documentadas, e variação de público com preço e fase
**And** os critérios anteriores seguem verdes

## Epic 13: Competições continentais (0.5)

Clubes classificados disputam Libertadores, Sul-Americana e Recopa com o mesmo motor e clubes estrangeiros gerados, e o calendário roda sem conflito de datas.

### Story 13.1: Clubes estrangeiros gerados

As a usuário,
I want adversários estrangeiros plausíveis nas continentais,
So that as copas existam sem simular ligas de fora (FR-33).

**Acceptance Criteria:**

**Given** parâmetros de força por país no pack
**When** `new_game` roda
**Then** o core gera clubes estrangeiros com elencos (jogadores estrangeiros já existentes ou novos) via `SystemTag::GeracaoInicial`, sem ligas simuladas
**And** a classificação estrangeira de cada ano é sorteada pelo pack/força, de forma determinística

### Story 13.2: Libertadores

As a usuário,
I want disputar a Libertadores quando me classificar,
So that eu busque o título continental (FR-33).

**Acceptance Criteria:**

**Given** a `CompetitionDef` da Libertadores (fase prévia, grupos, mata-mata, final) e as vagas calculadas no Épico 3
**When** a temporada roda
**Then** os clubes brasileiros classificados e os estrangeiros gerados disputam todas as fases com o mesmo motor
**And** a tela Competições ganha a aba Libertadores

### Story 13.3: Sul-Americana e Recopa

As a usuário,
I want disputar a Sul-Americana e a Recopa,
So that o calendário continental esteja completo (FR-33).

**Acceptance Criteria:**

**Given** as `CompetitionDef` da Sul-Americana e da Recopa
**When** a temporada roda
**Then** ambas rodam com entradas brasileiras e estrangeiras, e a Recopa usa os campeões do ano anterior
**And** as abas aparecem em Competições

### Story 13.4: Calendário sem conflito

As a autor,
I want as datas continentais preenchidas sem conflito,
So that o 0.5 feche (FR-9, NFR-11).

**Acceptance Criteria:**

**Given** clubes em continentais
**When** o calendário é montado
**Then** as datas continentais são preenchidas, ninguém joga duas vezes no mesmo dia, e esses clubes continuam fora das copas regionais
**And** 10 temporadas rodam sem conflito de datas, e os critérios anteriores seguem verdes

### Story 13.5: Mundial e Super Mundial de Clubes

As a usuário,
I want disputar o Mundial de Clubes (anual) e o Super Mundial (quadrienal) após vencer a Libertadores,
So that a campanha continental tenha o clímax internacional contra campeões de outros continentes (FR-33).

**Acceptance Criteria:**

**Given** o campeão da Libertadores definido na temporada
**When** a janela do Mundial (ou ano de ciclo do Super Mundial) chega
**Then** a competição roda no motor declarativo contra clubes estrangeiros gerados das demais confederações, sem conflito de datas, creditando premiação, troféu e pontos no ranking de técnicos

## Epic 14: Carreira de décadas (1.0.0)

O técnico evolui com experiência e cursos de licença, ganha prêmios e acumula um histórico de carreira por décadas.

### Story 14.1: Atributos do técnico evoluem com a experiência

As a usuário,
I want que meus atributos de técnico subam com jogos e títulos,
So that minha carreira tenha progressão (FR-34).

**Acceptance Criteria:**

**Given** os 6 atributos do técnico (1–20)
**When** acumula jogos e títulos
**Then** os atributos sobem conforme o `RuleSet`, com teto 20, e o mesmo vale para técnicos da IA

### Story 14.2: Cursos de licença

As a usuário,
I want fazer cursos para subir de licença,
So that clubes e seleções maiores se interessem por mim (FR-34).

**Acceptance Criteria:**

**Given** a tela Carreira
**When** o usuário se inscreve num curso (duração em meses; custo sempre pago pelo técnico, do patrimônio pessoal (FR-57), nunca pelo clube)
**Then** ao concluir, a licença sobe (C → B → A → Pro) e atributos ganham pontos, e licenças mais altas liberam clubes maiores nas propostas
**And** o curso não impede de trabalhar, mas pode exigir ausência em datas marcadas (delegação ao auxiliar)
**And** enquanto empregado, o técnico paga do patrimônio uma taxa anual por nível de licença para mantê-la; sem saldo, a licença fica suspensa (as propostas consideram o nível abaixo) até o pagamento, com aviso e prazo na Caixa de entrada

### Story 14.3: Prêmios

As a usuário,
I want prêmios mensais e anuais para técnicos, clubes, países e jogadores (incluindo o melhor de cada posição), com histórico permanente por ano,
So that grandes temporadas sejam reconhecidas e consultáveis ao longo do tempo (FR-34).

**Acceptance Criteria:**

**Given** o `MonthStart` e a `Virada`
**When** rodam
**Then** saem técnico do mês (em `MonthStart`) e, na `Virada`, Melhor Técnico (técnico do ano), técnico revelação, Melhor Clube, Melhor País, Melhor Jogador de cada uma das 12 posições (`Position::ALL`, pela posição natural), Bola de Ouro e prêmio ao clube pelo artilheiro de cada competição, com eventos estruturados no feed
**And** cada prêmio anual é salvo permanentemente no histórico de premiações com o ano da conquista, vencedor, vínculo e métricas, consultável por ano e por entidade (técnico, clube, país e jogador), e prêmios do usuário entram na galeria de troféus
**And** atletas que ainda não possuem o título permanente de **Craque** conquistam-no na `Virada` ao atingir força efetiva ≥ 85, média ≥ 8,0 em ≥ 15 jogos ou vencer Bola de Ouro / Melhor Jogador da Posição (com evento no feed)

### Story 14.4: Histórico de carreira por décadas

As a usuário,
I want um histórico completo da minha carreira e das premiações,
So that eu reveja décadas de trabalho (FR-34, UX-DR49).

**Acceptance Criteria:**

**Given** resumos compactados no `SimState`
**When** o usuário abre o histórico na Carreira
**Then** vê títulos, histórico permanente de premiações por ano e por entidade (preservado sem poda na compactação), clubes e seleções (incluindo trocas de seleção ao longo da carreira), aproveitamento, nota média, posição no ranking ao longo do tempo e recordes
**And** o save de 30 temporadas segue ≤ 50 MB

## Epic 15: Editor de packs e formato 1.0.0

O usuário edita times, jogadores e competições dentro do app e gera saves a partir do pack editado; o formato de save fica congelado com migração automática e backup, fechando o 1.0.0.

### Story 15.1: Abrir um pack no editor

As a usuário,
I want abrir um pack dentro do app,
So that eu possa editá-lo (FR-35, AD-5).

**Acceptance Criteria:**

**Given** o grupo `pack` do `GameClient` (`open/edit/view/export`) implementado nos dois transportes
**When** o usuário abre um `.uaipack` (instalado ou importado, tratado como entrada não confiável)
**Then** o editor lista clubes, jogadores e competições com busca, por Views calculadas no engine

### Story 15.2: Editar clubes e jogadores

As a usuário,
I want editar nomes, cores, uniformes, elencos e atributos,
So that eu crie minhas próprias ligas e elencos (FR-35, UX-DR49).

**Acceptance Criteria:**

**Given** o editor aberto
**When** o usuário edita um clube (nome, UF, cores, padrão, estádio) ou um jogador (nome, idade, posições, atributos, características, clube)
**Then** cada edição é validada em tempo real (faixas, referências, composição mínima do elenco), e IDs textuais existentes não mudam
**And** criar entidade nova gera slug estável

### Story 15.3: Editar competições

As a usuário,
I want editar participantes e formatos de competição,
So that eu monte campeonatos personalizados (FR-35).

**Acceptance Criteria:**

**Given** uma `CompetitionDef`
**When** o usuário altera participantes, fases, desempates ou vagas
**Then** o editor valida com as mesmas regras do `pack validate` (ciclos, vagas sem origem) e aponta o erro

### Story 15.4: Exportar pack e criar save a partir dele

As a usuário,
I want salvar o pack editado e começar um jogo com ele,
So that minhas edições virem carreiras jogáveis (FR-35).

**Acceptance Criteria:**

**Given** um pack editado válido
**When** o usuário exporta
**Then** o `.uaipack` sai no formato aberto com novo `pack_id`, e o assistente de novo jogo o oferece como opção
**And** um teste cria um save a partir de pack editado e simula uma temporada sem erro

### Story 15.5: Migração de saves

As a usuário,
I want que saves de versões anteriores sejam migrados automaticamente,
So that eu não perca carreiras ao atualizar (FR-20, AD-9).

**Acceptance Criteria:**

**Given** um save com `format_version` anterior a partir do 1.0.0
**When** é carregado
**Then** passa pela cadeia de migrações `vN → vN+1` (cada uma com teste), e o original é guardado como backup antes
**And** falha de migração mantém o original intacto e mostra mensagem clara

### Story 15.6: Fechamento do 1.0.0

As a autor,
I want verificar todos os critérios e congelar o formato,
So that o 1.0.0 seja lançado com confiança (NFR-11).

**Acceptance Criteria:**

**Given** o candidato 1.0.0
**When** o checklist roda
**Then** todos os critérios de pronto dos marcos 0.1 a 0.7 seguem verdes, um pack editado gera save jogável, o teste de save dourado congela o formato 1.0.0 e a cadeia de migração começa dele
**And** o release sai como versão estável (não pre-release), com a tela Sobre mostrando a versão e o `pack_id`

## Epic 16: Tela inicial e gestão de saves (0.6)

O usuário encontra uma tela inicial clara e direta para continuar o último save em 1 clique, gerenciar e carregar saves existentes (`.uaifoot`) ou iniciar um novo jogo escolhendo qualquer `.uaipack` disponível, com paridade entre desktop e navegador.

### Story 16.1: Tela inicial unificada (Continuar, Carregar e Novo jogo)

As a usuário,
I want abrir o jogo numa tela inicial com Continuar, Carregar jogo e Novo jogo,
So that eu volte para minha carreira em 1 clique ou comece outra sem fricção (FR-17, FR-20, UX-DR40).

**Acceptance Criteria:**

**Given** o app aberto sem save carregado (desktop ou navegador)
**When** a tela inicial renderiza
**Then** exibe o card destacado **Continuar** apontando para o save/autosave mais recente válido (mostrando clube com escudo, técnico, temporada, data do jogo e `pack_id`), além das ações **Carregar jogo**, **Novo jogo** e o ponto de entrada reservado para **Editor** (liberado no marco 0.7)
**And** clicar em **Continuar** carrega o último save em 1 clique e abre direto o Início
**And** quando não há saves locais, **Continuar** fica desabilitado com texto explicativo e **Novo jogo** assume o foco primário

### Story 16.2: Gerenciador de saves dedicado (Carregar, importar e exportar)

As a usuário,
I want listar, filtrar, carregar, importar, exportar e excluir saves numa tela própria,
So that eu gerencie várias carreiras com segurança no PC e no navegador (FR-20, UX-DR40).

**Acceptance Criteria:**

**Given** múltiplos saves e autosaves no armazenamento local (pasta de saves no Tauri; IndexedDB no Worker web)
**When** o usuário abre **Carregar jogo**
**Then** vê a lista ordenada por data de modificação com busca/filtro por nome do save, clube, técnico ou pack, exibindo escudo, temporada, data do jogo, versão do formato e badge de autosave
**And** importar `.uaifoot` valida o arquivo como entrada não confiável (teto de tamanho, checksum `blake3`, `format_version`) antes de copiar para o repositório local
**And** excluir exige `ConfirmDialog` com resumo do save, e todas as ações funcionam por teclado em `1366×768` sem scroll horizontal

### Story 16.3: Seletor de packs no Novo jogo e fechamento do marco 0.6

As a usuário,
I want escolher qual `.uaipack` usar ao iniciar um novo jogo e validar todo o fluxo da tela inicial,
So that eu alterne facilmente entre o pack padrão, packs comunitários e packs importados (FR-1, FR-20).

**Acceptance Criteria:**

**Given** um ou mais `.uaipack` instalados/importados no host
**When** o usuário inicia **Novo jogo** a partir da tela inicial
**Then** a etapa de seleção de pack lista todos os packs disponíveis com nome, data-base, quantidade de clubes/competições, `pack_id` e botão para importar novo `.uaipack` do disco
**And** testes e2e (Playwright + `tauri-driver`) cobrem o ciclo completo **Novo jogo → salvar → voltar à tela inicial → Continuar → Carregar outro slot**, fechando o marco 0.6

## Epic 17: Editor avançado, patches e importador Brasfoot no PC (0.7)

Último marco antes do 1.0.0: entrega o editor de packs integrado à tela inicial (combinado com as Stories 15.1–15.4), suporte a assets PNG de escudos e camisas, sistema de patches/planilhas para atualizações de mercado/temporada/regras, e a importação direta da pasta do Brasfoot na versão PC (dados e saves).

### Story 17.1: Assets PNG opcionais (escudos e camisas) no pack e no editor

As a criador de pack,
I want incluir e editar escudos e camisas 1, 2 e 3 em PNG dentro do `.uaipack` com fallback automático pelas cores,
So that packs comunitários e importados tenham identidade visual fiel sem quebrar packs procedurais (FR-35).

**Acceptance Criteria:**

**Given** um `.uaipack` com arquivos opcionais em `assets/escudos/<id>.png`, `assets/escudos-mini/<id>.png` e `assets/camisas/<id>-<1|2|3>.png`
**When** `uaifoot-pack` valida e carrega o pack
**Then** valida assinatura PNG, slug e referência a clube/seleção existente, expondo os bytes via `Pack::escudo`, `Pack::escudo_mini` e `Pack::camisa`
**And** quando um PNG está ausente, a UI usa o fallback procedural pelas cores/uniformes do clube sem erro
**And** no editor (`screens/editor-pack/`), o usuário pode enviar/substituir/remover PNGs de escudo e camisas 1–3 com pré-visualização imediata

### Story 17.2: Patches/overlays de atualização e edição por planilha (CSV)

As a criador de pack,
I want distribuir atualizações leves de mercado, virada de temporada e novas regras sem reenviar o pack inteiro, e editar elencos em planilha,
So that a comunidade mantenha os dados sempre atualizados com baixo esforço (FR-35).

**Acceptance Criteria:**

**Given** um `.uaipack` base e um patch (pasta/arquivo contendo delta de transferências, sobe/desce em `competicoes/*.ron`, overrides em `regras/*.ron` ou novos `assets/`)
**When** o usuário aplica o patch pelo `data-builder patch` ou pelo editor (`GameClient.pack.applyPatch`)
**Then** o sistema gera um novo `.uaipack` determinístico e validado com novo `pack_id`, sem modificar o pack base
**And** o patch declara o `pack_id` e o SHA-256 do `.uaipack` base que aceita; uma base diferente é recusada com mensagem clara, e a saída registra o próprio hash
**And** patches podem ser aplicados em cadeia sobre uma base antiga, na ordem declarada, com o mesmo resultado de aplicá-los um a um
**And** cada patch gera um relatório de cobertura com contagens, excluídos, valores padrão e a origem de cada campo alterado; um clube sem fonte completa mantém o elenco anterior, e uma fonte parcial não conta como saída de atleta
**And** aplicar um patch nunca altera saves existentes (FR-21)
**And** `uaifoot pack unpack <arquivo> <dir>` desempacota qualquer `.uaipack`, e `data-builder export-csv` / `import-csv` permite editar clubes, jogadores e transferências em planilha (Excel/Google Sheets) e reempacotar com validação e preenchimento opcional de cotas

### Story 17.3: Importador da base do Brasfoot integrado no PC (Tauri)

As a usuário de PC,
I want apontar minha pasta do Brasfoot dentro do UaiFoot para importar clubes, jogadores, competições, escudos e camisas,
So that eu aproveite minha base existente do Brasfoot diretamente no UaiFoot e no Editor (FR-35).

**Acceptance Criteria:**

**Given** a versão desktop (Tauri) no PC e uma pasta válida do Brasfoot (`teams/*.ban`, `conf_ligas_nacionais/*.cfg`, `conf_estadual/*.ces` e PNGs)
**When** o usuário escolhe "Importar do Brasfoot → Base de dados" na tela do Editor ou em Novo jogo
**Then** o app lê os arquivos em Rust puro (sem JVM), permite escolher países (ex.: só Brasil ou todos) e se inclui PNGs de escudos/camisas, exibe progresso em `ProgressModal` sem travar a UI e gera um `.uaipack` validado no repositório local de packs
**And** arquivos `.ban`, `.cfg` e `.ces` com erro são reportados no resumo sem abortar a importação dos demais
**And** os 23 campos do `.cfg` e os campos do `.ces` (fórmula, grupos, mata-mata, ida e volta, desempate, rebaixados, finais) são mapeados para `CompetitionDef`; o que não for suportado aparece no resumo como "formato simplificado"
**And** times com `vid` diferente de 185 geram aviso, e a validade do elenco (1 goleiro e 11 de linha) é recalculada
**And** o `tid` do jogador vira id estável, usado para reconciliar jogadores entre patches; o `hash` vira faixa de potencial, com 0 tratado como desconhecido
**And** a força do jogador usa fórmula própria do UaiFoot, com nível, divisão do clube e força do país como insumos; nenhuma fórmula ou constante do Brasfoot é copiada
**And** troféus e sons da pasta do Brasfoot não são importados
**And** na versão navegador, a ação de leitura direta de pasta local fica oculta ou orienta importar `.uaipack` já convertido

### Story 17.4: Importador de saves do Brasfoot no PC (Tauri)

As a usuário de PC,
I want importar um save do Brasfoot 22-23 (`sav/<nome>.s22` e `sav/<nome>.info`) pela versão desktop,
So that eu continue no UaiFoot uma carreira já avançada com elencos pós-mercado e divisões atualizadas (FR-20, FR-35).

> **Marco: experimental, depois do 1.0.0** (decisão de 15/12/2026). Não bloqueia o fechamento do marco 0.7 (Story 17.5).
>
> Correção de 15/12/2026 (ver `Docs/comparacao-referencias.md` §4.3): o save do 22-23 é `.s22` em Kryo 4.0.2, sem registro de classes e com nomes de classe ofuscados que mudam entre versões do executável. Só o `.info` é Java serialization, e ele traz apenas a pré-visualização. O `.sb19` é legado e não é lido nem pelo próprio jogo.

**Acceptance Criteria:**

**Given** uma pasta do Brasfoot contendo saves em `sav/` (`<nome>.info` + `<nome>.s22`, com `.sbck` opcional)
**When** o usuário escolhe "Importar do Brasfoot → Save" no app PC
**Then** o app lista os saves lendo o `.info` em Java serialization (nome do time, técnico, ano e próximo jogo) sem tocar no `.s22`
**And** o app calcula o SHA-256 do executável do Brasfoot da pasta e só lê o `.s22` com um leitor Kryo mínimo em Rust puro quando esse hash está numa lista de versões conhecidas; com hash desconhecido, explica que a versão não é suportada e oferece importar só a base (Story 17.3)
**And** com versão conhecida, converte o retrato da carreira (ano atual, divisões após acessos e rebaixamentos, elencos pós-transferências, clube do técnico humano e PNGs da pasta) em um `.uaipack` de snapshot e um `.uaifoot` inicial no comando do clube
**And** o save resultante passa em `uaifoot-save` e abre normalmente em **Carregar jogo**, preservando os arquivos originais do Brasfoot intactos (somente leitura)

### Story 17.5: Fechamento do marco 0.7 (Editor e Importador prontos para 1.0.0)

As a autor,
I want validar ponta a ponta o Editor integrado na tela inicial, os patches de mercado/regras e a importação de base e save do Brasfoot no PC,
So that o último marco antes da 1.0.0 feche com qualidade e sem regressões (NFR-11).

**Acceptance Criteria:**

**Given** o app desktop e web com o Editor integrado na tela inicial (Stories 15.1–15.4 + 17.1–17.3)
**When** a suíte de fechamento do marco 0.7 roda
**Then** todos os critérios dos marcos 0.1 a 0.6 seguem verdes
**And** testes automatizados validam: (1) editar clube/escudo/camisa/regra no editor e simular 1 temporada; (2) aplicar patch de transferências sobre pack base e verificar elencos; (3) importar pasta Brasfoot (base de fixture) no PC e abrir o jogo resultante sem erros
**And** o projeto fica pronto para o congelamento de formato e migrações do marco 1.0.0 (Stories 15.5–15.6)

## Epic 18: Ligas estrangeiras jogáveis e carreira internacional (1.1.0)

Aproveitando os packs multi-país (incluindo os 224 países importáveis do Brasfoot), o usuário seleciona quais países ativar no Novo Jogo, simula calendários sul-americanos e europeus juntos e pode conduzir carreira e transferências entre países ativos.

### Story 18.1: Seleção de países ativos no Novo Jogo e `active_nations` no `World`

As a usuário,
I want escolher quais países terão ligas simuladas ao criar um novo jogo com um pack multi-país,
So that eu jogue no exterior mantendo desempenho rápido (FR-37, AD-19).

**Acceptance Criteria:**

**Given** um `.uaipack` com múltiplos países
**When** o usuário escolhe quais países ativar no Novo Jogo
**Then** apenas as ligas desses países são simuladas no `World` (`active_nations`), com alerta de desempenho acima de 8 países no PC ou 4 na web

### Story 18.2: Virada de temporada por competição (calendário sul-americano e europeu)

As a usuário,
I want que ligas sul-americanas (jan–dez) e europeias (ago–mai) convivam no mesmo save,
So that cada país faça sua virada de temporada na data certa (FR-37, AD-19).

**Acceptance Criteria:**

**Given** `CompetitionDef.virada: Option<DiaDoAno>`
**When** Brasil (virada dez) e uma liga europeia (virada jun) rodam juntos por 5 temporadas
**Then** cada liga aplica acessos, rebaixamentos e nova temporada na própria data sem conflito de agenda nem quebra de packs `1.0.0`

### Story 18.3: Carreira internacional de técnico e mercado entre países ativos

As a usuário,
I want receber propostas de clubes de outros países ativos e negociar jogadores entre fronteiras,
So that eu viva uma carreira internacional completa (FR-38, AD-20).

**Acceptance Criteria:**

**Given** múltiplos países ativos no `World`
**When** clubes demitem técnicos ou vão ao mercado
**Then** propostas e transferências internacionais ocorrem respeitando reputação, janela do comprador e limites de estrangeiros, com filtro por país nas telas

### Story 18.4: Desempenho multi-país e migração automática `1.0.0 → 1.1.0`

As a autor,
I want migrar saves `1.0.0` automaticamente e validar o desempenho multi-país,
So that ninguém perca carreiras ao atualizar para `1.1.0` (AD-9, AD-19).

**Acceptance Criteria:**

**Given** o save dourado `1.0.0`
**When** aberto na `1.1.0`
**Then** faz backup, migra preenchendo `active_nations` com o país principal e segue determinístico; benchmark de 8 países (PC) ≤ 150 ms/dia e save 30 temporadas (4 países) ≤ 65 MB

## Epic 19: Mercado estendido — Leilão de jogadores e Peneiras internacionais (1.1.0)

Adiciona leilão opcional de jogadores na janela de mercado e peneiras anuais na base com captação de jovens locais e estrangeiros, fechando a `v1.1.0`.

### Story 19.1: Leilão de jogadores (core + IA + aba em Contratações)

As a usuário,
I want disputar reforços em leilões abertos com clubes da IA quando habilitado nas regras,
So that o mercado tenha uma opção dinâmica clássica do gênero (FR-39, AD-21).

**Acceptance Criteria:**

**Given** leilões habilitados no `RuleSet`/save (referência `Docs/prototipo-final-uaifoot.html`)
**When** um leilão abre na janela
**Then** usuário e IA enviam lances determinísticos dentro do orçamento com botões de incremento rápido, exibição do líder atual e contagem regressiva em dias; o maior lance no prazo vence a contratação e gera notificação na Caixa de Entrada

### Story 19.2: Peneiras anuais da base com jovens estrangeiros

As a usuário,
I want avaliar jovens numa peneira anual (incluindo estrangeiros conforme minha estrutura de base) e decidir quem entra nos juniores,
So that a academia tenha renovação estratégica com CPE (FR-40, AD-22).

**Acceptance Criteria:**

**Given** a data anual da peneira
**When** o evento roda
**Then** gera 3–5 candidatos (16–20 anos, com chance de estrangeiros) exibindo apenas a faixa qualitativa de potencial (CPE), respeitando o teto da academia e política padrão no vencimento

### Story 19.3: Fechamento da v1.1.0

As a autor,
I want validar todos os portões `0.1` a `1.1.0` juntos,
So that a `v1.1.0` saia estável e retrocompatível.

**Acceptance Criteria:**

**Given** o candidato `v1.1.0`
**When** os portões rodam em Linux, Windows e WebAssembly
**Then** todos os critérios da `1.0.0` + multi-país + leilões + peneiras + continentais globais + Live Table + Modo Overhaul + rivalidades + comparador + recordes + táticas portáveis + multi-idioma + migração `1.0.0 → 1.1.0` passam 100%

## Epic 20: Continentais globais, Live Table, Modo Overhaul e Rivalidades (1.1.0)

Expande o ecossistema multi-país da `v1.1.0` com Champions/Europa League declarativas, classificação ao vivo durante a rodada simultânea, presets de dificuldade (Modo Overhaul) e rivalidades/clássicos.

### Story 20.1: Competições continentais da Europa e demais confederações

As a usuário,
I want disputar Champions League, Europa League e torneios de outras confederações ao treinar ligas estrangeiras ativas,
So that a temporada fora do Brasil tenha o mesmo peso continental (FR-41).

**Acceptance Criteria:**

**Given** países europeus ou de outras confederações ativos no `World`
**When** a temporada roda
**Then** as `CompetitionDef` continentais consomem os classificados reais das ligas ativas e rodam sem conflito de datas

### Story 20.2: Classificação ao vivo (Live Table) na rodada simultânea

As a usuário,
I want ver a tabela de classificação se atualizando a cada gol durante a rodada ao vivo,
So that eu sinta a emoção de quem entra no G4 ou cai pro Z4 em tempo real (FR-42, AD-23).

**Acceptance Criteria:**

**Given** uma rodada de liga em andamento na tela ao vivo (referência `Docs/prototipo-final-uaifoot.html`)
**When** sai um gol em qualquer jogo da rodada
**Then** a Classificação ao vivo projeta pontos, saldo, posições e deltas (`▲`/`▼`) sem mutar o `World` antes de `PostMatch`, e a tabela de **jogos em paralelo** destaca instantaneamente (`flash-goal`) a linha do jogo em que acabou de sair gol

### Story 20.3: Presets de dificuldade / Modo Overhaul no Novo Jogo

As a usuário,
I want escolher entre Clássico, Desafiador (Overhaul) e Personalizado ao criar um save,
So that eu ajuste fadiga, lesões, agressividade da IA e rigor da diretoria sem editar `.ron` na mão (FR-43, AD-24).

**Acceptance Criteria:**

**Given** o assistente de Novo Jogo
**When** o usuário escolhe **Desafiador (Overhaul)** ou **Personalizado**
**Then** multiplicadores inteiros em pontos-base são aplicados de forma determinística no save, mantendo o preset **Clássico** idêntico à `1.0.0`

### Story 20.4: Rivalidades e clássicos no pack e nas partidas

As a usuário,
I want que jogos contra rivais históricos tenham peso extra de público, moral, confiança e destaque visual,
So that clássicos sejam especiais no calendário (FR-44, AD-24).

**Acceptance Criteria:**

**Given** `rivais` opcionais declarados em `Clube` no pack
**When** dois rivais se enfrentam
**Then** a partida recebe selo **Clássico** na UI/feed e aplica os modificadores de público, moral e confiança do `RuleSet`

### Story 20.5: Campo 2D leve na tela ao vivo (guiado por `GameEvent`)

As a usuário,
I want assistir à minha partida num Campo 2D leve (bolinhas numeradas) com comemoração de gol (3s + confetes), avisos claros de cada lance, expulsão removendo o jogador do campo, confirmação no intervalo e jogos paralelos ao lado,
So that a rodada ao vivo seja visualmente empolgante sem perder leveza nem determinismo (FR-49, AD-27).

**Acceptance Criteria:**

**Given** o modo **Campo 2D** na tela ao vivo (protótipos aprovados em `Docs/prototipo-final-uaifoot.html` e `Docs/prototipo-campo-2d.html`)
**When** a partida roda
**Then** desenha os 22 jogadores numerados nas cores dos uniformes movendo-se em blocos compactos pela formação/postura (com física anti-sobreposição), telemetria de passe (linha tracejada azul + ponta de seta) e rastro da bola, ícone de cartão amarelo no disco, pausa de 3s no gol com card (jogador + clube) e confetes, banners claros para escanteio/falta/defesa/VAR/cartões/substituição, remoção imediata do disco do jogador expulso (com `🟥` no placar), abertura do Vestiário de intervalo aos 45' exigindo confirmação explícita para o 2º tempo, e jogos paralelos + Live Table sempre visíveis
**And** o resultado e o hash do save são 100% idênticos ao modo texto e ao "Pular para o resultado"

## Epic 21: Comparador, Recordes históricos, Táticas portáveis e Multi-idioma (1.1.0)

Entrega ferramentas leves de análise, longevidade e alcance global para a `v1.1.0`: comparador lado a lado, recordes históricos, exportação/importação de táticas e suporte a `pt-BR`, `en` e `es`.

### Story 21.1: Comparador de jogadores lado a lado

As a usuário,
I want comparar dois jogadores lado a lado em 1 clique,
So that eu avalie rapidamente os 16 atributos no elenco, busca ou leilão (FR-45).

**Acceptance Criteria:**

**Given** dois ou três jogadores do `World` (selecionáveis por checkbox no Elenco, Busca ou Leilão — referência `Docs/prototipo-final-uaifoot.html`)
**When** o usuário abre o Comparador
**Then** vê os 16 atributos lado a lado com destaque do melhor valor e deltas numéricos, posições, características e força efetiva na posição escolhida, com acessibilidade AA

### Story 21.2: Recordes históricos do clube e da liga

As a usuário,
I want consultar recordes históricos do meu clube e das ligas ao longo de décadas,
So that grandes marcas fiquem registradas sem inflar o save (FR-46, AD-25).

**Acceptance Criteria:**

**Given** `World.recordes` (`RecordsBook`)
**When** maior goleada, artilheiro histórico, sequência invicta ou maior transferência são superados
**Then** o recorde é atualizado, gera evento no feed e sobrevive sem poda à compactação anual

### Story 21.3: Exportar e importar táticas

As a usuário,
I want exportar minha tática e importá-la em outros saves ou compartilhar com amigos,
So that eu não precise recriar formações e instruções do zero (FR-47, AD-26).

**Acceptance Criteria:**

**Given** uma tática montada na tela de Tática
**When** o usuário exporta `.uaitactic.json` e importa em outro clube/save
**Then** formação, estilo, postura, marcação, foco e funções por célula são validados e aplicados via `UserCommand` registrado no replay

### Story 21.4: Suporte multi-idioma (`pt-BR`, `en`, `es`)

As a usuário,
I want alternar o idioma do UaiFoot entre Português, Inglês e Espanhol sem reiniciar o save,
So that o jogo seja acessível à comunidade internacional (FR-48, AD-26).

**Acceptance Criteria:**

**Given** catálogos `pt-BR`, `en` e `es` em `app/ui/src/i18n/`
**When** o usuário troca o idioma em Configurações
**Then** toda a UI e narração mudam imediatamente sem alterar o hash do save, com 100% de paridade de chaves validada no CI
