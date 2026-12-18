---
title: UaiFoot — PRD
status: final
created: 2026-11-29
updated: 2026-12-03
---

# PRD: UaiFoot

## 0. Propósito do documento

Este PRD define **o quê** o UaiFoot entrega no 1.0.0 e em cada marco 0.x, para orientar UX (`bmad-ux`), arquitetura (`bmad-architecture`) e épicos. É um projeto **hobby, open source e gratuito**, então o documento é enxuto: o detalhe das regras do jogo (fórmulas, tabelas de regulamento, pontos de nota) continua em `Docs/Sucessor do Brasfoot — Regras e Funcionalidades.md` (doravante **doc de regras**), a referência de regras deste PRD — aqui ficam capacidades e critérios testáveis. Decisões técnicas ficam em `addendum.md` e no doc de arquitetura em `Docs/`. O protótipo navegável (`Docs/Prancheta — Protótipo da interface…html`) é a referência visual. "Prancheta" é o codinome anterior; o nome do produto é **UaiFoot**.

**Precedência:** em conflito, este PRD prevalece sobre os docs de `Docs/`. O doc de regras vale para fórmulas e regulamentos, não para escopo, marcos ou distribuição de dados; onde ele diz "MVP", leia-se marco 0.1.

Suposições não confirmadas aparecem como `[ASSUMPTION]` e estão indexadas no §13.

## 1. Visão

UaiFoot é um **manager de futebol brasileiro leve e rápido**, no espírito dos managers clássicos do gênero, com interface moderna e um **mundo que vive sozinho**: clubes da IA jogam, contratam e demitem enquanto o tempo passa. O usuário é sempre o **técnico** — monta a ficha, recebe propostas, dirige clube e, se tiver reputação, seleção.

O jogo cobre **todo o calendário nacional do Brasil** (Séries A–D, Copa do Brasil, copas regionais, Supercopa Rei, 27 estaduais), com **dados reais** de clubes, técnicos e jogadores, e regras atualizadas (Leis da IFAB 2026/27, VAR). Tudo é sorteado a partir de uma **seed**: a força define a probabilidade, nunca o resultado — de propósito mais caótico que o futebol real.

Roda **no navegador** e **instalado no PC** (Windows e Linux), sem conta, sem servidor, sem internet durante o jogo.

**Pilares:** Rápido (temporada em minutos; ação comum a ≤2 cliques), Vivo (o mundo gera notícias e movimentos sozinho), Aleatório e justo (seed, zebras, sem roteiro), Editável (packs abertos), Infinito (aposentadorias e regens sustentam décadas).

## 2. Usuário-alvo

### 2.1 Jobs To Be Done
- Jogar uma carreira de técnico no futebol brasileiro **em sessões curtas**, avançando temporadas em minutos.
- Ver **meu clube real** (do estadual à Série A) disputando o calendário de verdade, com zebras.
- Começar de baixo (Série D/estadual) e **construir reputação** até a seleção.
- Reproduzir um mundo pela **seed** para desafiar amigos ou reportar bug.
- Para o autor: um projeto hobby em Rust, divertido de construir e de jogar.

### 2.2 Não-usuários (v1)
- Quem busca simulação realista/2D de partida, multiplayer ou app nativo de loja para celular (no celular o jogo é a versão web).
- Quem quer ligas estrangeiras simuladas (exterior entra só via seleções e jogadores gerados).

### 2.3 Jornadas-chave

- **UJ-1. Rafa começa do zero e recebe as primeiras propostas.** Rafa, fã de manager que joga no intervalo do trabalho, abre o UaiFoot no navegador do computador ou do celular. Novo jogo → escolhe o pack 2027 e a seed (ou aleatória) → cria a ficha do técnico (passado, licença, estilo, 30 pontos de atributo, seleção-alvo) → recebe 3 a 5 propostas compatíveis com a reputação (Série D e estaduais, se começou sem passado) → aceita um clube mineiro do interior. **Clímax:** cai no Início do clube com próximo jogo, meta da diretoria e elenco real. **Caso-limite:** recusa todas → o tempo passa até a próxima leva.
- **UJ-2. Rafa joga uma semana.** Do Início, resolve a Caixa de entrada (urgentes travam o Avançar) → ajusta escalação e tática → **Avançar** até o dia de jogo → rodada ao vivo: narração do seu jogo, placares da rodada ao lado, VAR destacado, para no intervalo para preleção e trocas → fim: notas em estrelas com cálculo, tabela atualizada. **Caso-limite:** lesão sem trocas disponíveis → time segue com 10.
- **UJ-3. Rafa sobrevive (ou não) à diretoria.** Sequência ruim → alerta (confiança < 50, meta curta) → ultimato (< 30) → demissão (< 15 ou ultimato não cumprido) → volta ao mercado de técnicos e recebe novas propostas.
- **UJ-4. Rafa é convidado para a seleção.** Reputação sobe → convite de uma seleção menor → dirige clube e seleção ao mesmo tempo, convoca em data FIFA, auxiliar assume o clube nos conflitos.
- **UJ-5. Rafa simula décadas** (plena a partir do 0.2; no 0.1, elencos e idades são estáticos e a jornada cobre várias temporadas). Usa "Avançar até o próximo jogo" e pular resultado para fechar temporadas rápido; salva, fecha o navegador, continua no PC importando o save.

## 3. Glossário

- **Pack** — fotografia inicial do mundo (países, clubes, competições, elencos, contratos, finanças) de um ano-base. Lido só na criação do save. Pack inicial: **2027**.
- **Pack real** — pack gerado pelo **data-builder** com dados reais (clubes, escudos, técnicos, jogadores) e distribuído junto com o jogo.
- **Pack fictício** — pack de exemplo com nomes inventados, usado em testes e desenvolvimento.
- **data-builder** — ferramenta offline que gera o pack real a partir de fontes públicas, executada no processo de release.
- **Save** — estado completo de uma carreira; autossuficiente (não depende do pack depois de criado).
- **Seed** — semente mestre do save; toda aleatoriedade deriva dela (por partida: seed + ID da partida).
- **Reputação** — pontuação do técnico (e de clubes) que define propostas, convites de seleção e salário de mercado; alimentada pelo ranking de técnicos.
- **Marco** — versão `0.x` com conteúdo e critério de pronto próprios; o último marco é o 1.0.0.
- **Técnico** — o personagem do jogador; tem ficha, atributos, reputação e contrato. Técnicos da IA são do mesmo tipo.
- **Dia** — unidade de avanço do tempo; em cada dia o motor simula todas as partidas e sistemas do mundo.
- **Rodada** — conjunto de partidas de uma competição que acontecem na mesma data.
- **Rodada ao vivo** — reprodução na UI dos eventos da rodada do técnico.
- **Caixa de entrada** — itens que pedem decisão, com prazo. **Feed** — notícias para ler.
- **Evento interruptor** — evento que para o avanço do tempo (ex.: proposta por titular, ultimato, convite de seleção).
- **Confiança** — barras 0–100 de diretoria e torcida que decidem alerta, ultimato e demissão.
- **Nota (estrelas)** — avaliação de 0,5 a 10 em meias estrelas por jogador e partida.
- **Nota da temporada** — avaliação 0–10 do técnico na temporada (meta, resultados vs expectativa e, a partir do 0.2, finanças); usada em renovação e confiança.
- **Usuário** — a pessoa que joga; controla sempre um técnico.
- **Jogador** — atleta de futebol do mundo do jogo.
- **Modo carreira** — começa sem clube e escolhe entre propostas. **Modo livre** — escolhe qualquer clube.

## 4. Funcionalidades

> Regras detalhadas (formatos de competição, fórmula de notas, protocolo do VAR, calendário) seguem o doc de regras. Os FRs abaixo exigem que essas regras sejam **dados de pack**, não código fixo, salvo onde dito.

### 4.1 Novo jogo e carreira do técnico
Realiza UJ-1, UJ-3.

#### FR-1: Assistente de novo jogo
O usuário cria um save escolhendo pack, seed (informada ou aleatória), modo (carreira ou livre) e opções do save (VAR por competição, nível de caos, o que interrompe o avanço, frequência de autosave; ver FR-36).
- Mesmo pack + mesma seed + mesmos comandos ⇒ mesmo mundo.
- Criar um save a partir do pack leva ≤ 3 s no desktop (ver NFR-1).

#### FR-2: Ficha do técnico
O usuário define nome, idade, nacionalidade, estado natal, passado como atleta, licença CBF, estilo, formação preferida, pretensões e distribui **30 pontos** `[ASSUMPTION: atributos do técnico em escala 1–20, como no protótipo]` em 6 atributos (Tática, Leitura de jogo, Motivação, Gestão de elenco, Desenvolvimento, Negociação).
- Reputação inicial = f(passado, licença, atributos); sem passado ⇒ propostas apenas de Série D e estaduais.
- Seleção-alvo opcional fica registrada como objetivo.

#### FR-3: Propostas de clubes
No modo carreira, o técnico recebe **3 a 5 propostas** de clubes compatíveis (reputação, estilo, salário vs orçamento, região) com meta, salário, duração (1–4 anos) e multa; pode aceitar, negociar ou recusar.
- Recusar todas avança o tempo até a próxima leva.
- Clubes que demitem durante a temporada geram novas propostas, inclusive ao técnico empregado; sair no meio exige multa (negociável pelo clube atual) e reduz a reputação de fidelidade.
- O contrato tem salário, duração, multa nos dois sentidos, bônus por meta, orçamento mínimo de transferências (efetivo a partir do 0.3), autonomia (comissão técnica, contratações) e, em alguns clubes, cláusula de exclusividade (visível na proposta).
- O técnico pode pedir renovação/aumento com nota da temporada boa e pedir demissão pagando multa, salvo cláusula de saída.
- Técnicos da IA também são demitidos e trocados ("dança das cadeiras" no feed); aposentados podem virar técnicos da IA.

#### FR-4: Avaliação, confiança e demissão
Diretoria e torcida mantêm confiança 0–100. Abaixo de 50: alerta com meta curta; abaixo de 30: ultimato; abaixo de 15 ou ultimato não cumprido: demissão com multa e retorno ao mercado.
- **No marco 0.1, o critério usa só desempenho** (resultados vs meta e vs expectativa de força, sequência, clássicos); finanças entram no 0.2 (FR-26).
- Primeiras 6 rodadas do contrato são protegidas, salvo goleadas em sequência.
- Diretoria tem perfil (paciente, exigente, política) que define a velocidade da queda; torcida abaixo de 30 protesta, o público cai e a diretoria perde pontos toda semana.
- Relatório de fim de temporada com nota da temporada e meta seguinte.

#### FR-5: Ranking de técnicos
Todos os técnicos (inclusive IA) entram num ranking nacional mensal por vitórias ponderadas, títulos, acessos e campanhas acima do esperado; últimas 2 temporadas pesam mais. O ranking alimenta reputação e propostas.
- Ranking recalculado no primeiro dia de cada mês; técnico com mais títulos e vitórias ponderadas nas 2 últimas temporadas fica à frente, mantidos os demais fatores.

### 4.2 Seleções nacionais (marco 0.1)
Realiza UJ-4.

#### FR-6: Convite e dupla função
O técnico recebe convite de seleção quando o cargo vaga e sua reputação atinge a exigida por aquela seleção; pode dirigir clube e seleção simultaneamente.
- Painel mostra reputação atual vs exigida para a seleção-alvo.
- Em conflito de agenda, o auxiliar comanda o clube.
- Recusar reduz a chance de novo convite daquela seleção por um período.
- Metas, avaliação e demissão são independentes entre clube e seleção; ambas afetam reputação e ranking.

#### FR-7: Convocação e competições de seleções
Em cada data FIFA o técnico convoca; convocados desfalcam os clubes. Seleções jogam amistosos, eliminatórias, torneio continental e Copa do Mundo com o mesmo motor.
- Jogadores que atuam fora do Brasil são **gerados com nomes fictícios por nacionalidade**, nível proporcional à força da seleção; ligas estrangeiras não são simuladas.

### 4.3 Mundo, tempo e calendário
Realiza UJ-2, UJ-5.

#### FR-8: Avanço do tempo
O usuário avança dia a dia ou "até o próximo jogo". O motor simula todas as partidas e sistemas de todas as competições de cada dia.
- O avanço para em evento interruptor e leva à Caixa de entrada.
- Itens urgentes não resolvidos impedem o avanço; itens vencidos são respondidos pela regra padrão.
- O usuário configura por save quais tipos de evento interrompem.

#### FR-9: Competições nacionais completas
O mundo roda Séries A–D (acesso/rebaixamento, playoffs), Copa do Brasil, Copa do Nordeste, Copa Verde, Copa Sul-Sudeste, Supercopa Rei e 27 estaduais, com regulamentos do ano-base e mudanças já anunciadas (ex.: Série C 24→28 clubes; Copa do Brasil 128 clubes).
- Após o último formato conhecido, cada competição repete o formato.
- Formatos, desempates, vagas, premiação e limites de inscrição/estrangeiros (ex.: 8 por partida) vêm do pack.
- Tabelas mostram zonas (título, vagas, acesso, rebaixamento) também em texto, e artilharia por competição.
- Vagas de Libertadores/Sul-Americana são calculadas; enquanto as continentais não existem, clubes classificados ficam com essas datas vazias. `[ASSUMPTION: até o marco 0.5 (competições internacionais), vagas continentais só afetam calendário e reputação]`

#### FR-10: Ranking CBF
O pack traz a pontuação do Ranking CBF do ano-base; o jogo recalcula ao fim de cada temporada e usa o ranking para entradas na Copa do Brasil e na Série D.

### 4.4 Partida
Realiza UJ-2.

#### FR-11: Motor de partida minuto a minuto
Cada partida é simulada minuto a minuto (90 + acréscimos sorteados, prorrogação e pênaltis em mata-mata), com eventos (gol, assistência, cartões, lesão, pênalti, gol contra, defesa difícil) ponderados por atributos, tática, moral, condição, mando e fatores do dia (±10%).
- 10 mil partidas favorito × azarão `[ASSUMPTION: favorito = força média do XI titular ≥ 10 pontos acima, em campo neutro]` caem em: favorito vence 55–60%, empata ~20%, perde 20–25%.
- Média de 2,8–3,3 gols por jogo; mandante vence ~45%.
- Sem roteiro, limitador ou equilíbrio artificial de campeonatos.

#### FR-12: Leis do Jogo e VAR
A partida aplica as Leis da IFAB 2026/27 (5 substituições em 3 paradas, suspensões, W.O. com menos de 7, contagens de 5 s/8 s, árbitro como entidade que pode errar) e o protocolo do VAR, ativo por padrão; o pack e as opções do save podem desligá-lo por competição.
- Regras das Leis ficam em dados, atualizáveis por pack.

#### FR-13: Rodada ao vivo
O usuário assiste à sua partida em narração de texto, com velocidade 1×/2×/4×, pausa e "pular para o resultado", vendo os placares dos outros jogos da rodada.
- Pausa automática no intervalo e em lesão que exige troca.
- No intervalo e nas pausas: substituições, tática, postura e preleção.
- VAR aparece como lance destacado com tempo e decisão.
- Pré-jogo mostra provável escalação do adversário; durante o jogo há estatísticas e filtro da narração (completa ou só lances importantes); jogador lesionado pode seguir "no sacrifício" se não houver troca.

#### FR-14: Notas em estrelas
Cada jogador recebe nota de 0,5 a 10 em meias estrelas pela tabela de pontos do doc de regras; a tela pós-jogo mostra o cálculo por jogador. Nota ≥ 8 sobe moral e entra na seleção da rodada; craque do jogo recebe o dobro do bicho (efeito no caixa a partir do 0.2); ≤ 4 baixa moral. A média da temporada (mín. 10 jogos) define a seleção do campeonato e o craque.

### 4.5 Elenco e tática
Realiza UJ-2.

#### FR-15: Jogadores
Jogadores têm atributos 1–99 (técnicos, físicos, mentais, goleiro), potencial oculto (juniores exibem só uma faixa qualitativa), até 2 características, posições com familiaridade (natural/adaptado/improvisado: 0/~10/~25% de perda) e estado (moral, condição, forma, lesão, suspensão).

#### FR-16: Escalação e tática
O usuário escolhe formação, postura, estilo, funções-chave (capitão, cobradores) e posiciona titulares num campo em grade (a célula define a posição real), com **arrastar e soltar e alternativa por clique/teclado**. Escalação automática e sugestão de rodízio (< 70% de condição) estão disponíveis.
- Cada jogador pode ter função (ex.: zagueiro construtor, volante marcador, centroavante pivô) e instruções individuais (subir ao ataque, ficar na defesa, marcar adversário).
- O técnico define a numeração; jogador pode pedir número e ficar insatisfeito se não ganhar (efeito na satisfação a partir do 0.3).
- Posicionamento com/sem bola: depois do 1.0.0.

### 4.6 Interface (navegador, celular e desktop)
Realiza UJ-1 a UJ-5.

#### FR-17: Mesma UI em duas plataformas
A mesma interface roda no navegador (computador e celular) e no app desktop instalável (Windows e Linux), com as mesmas funcionalidades.
- O app desktop recém-instalado começa um novo jogo sem configurar variável de ambiente nem copiar arquivos.
- O core de simulação é o mesmo nas duas; um save gerado em uma plataforma abre na outra (exportar/importar arquivo).

#### FR-18: Navegação e telas
Layout de gestão (menu lateral no desktop, barra inferior no celular; sempre com o botão Avançar e o próximo compromisso) e layout de partida. Telas do marco 0.1: Início, Caixa de entrada, Calendário, Elenco, Tática, Partidas, Competições, Clubes, Técnicos, Seleção, Carreira, ficha de jogador em gaveta, busca global (Ctrl+K), atalhos (Espaço, Esc, números, `?`).
- Toda ação comum a ≤ 2 cliques do Início.
- Ações irreversíveis pedem confirmação com resumo do efeito.
- Todo nome (jogador, clube, técnico, competição) é clicável e abre a ficha; voltar e histórico de navegação.
- Tabelas com colunas escolhíveis, ordenação, filtros salvos, lista de observados e comparação de 2–3 jogadores.
- Carregamentos longos mostram progresso; listas vazias explicam o porquê; tutorial opcional e dicas de atributos.
- Telas por marco: 0.2 Treinos e Base; 0.3 Contratações (mercado) e Central de contratos; 0.4 Meu clube (finanças, estádio, patrocínio, diretoria).
- No 0.1, cada tela mostra só dados de sistemas já existentes (sem caixa do clube, folha, salário, satisfação ou propostas de mercado até 0.2/0.3); a Caixa de entrada do 0.1 traz propostas de clubes ao técnico, convites, alertas e ultimatos.
- Telas ausentes no protótipo que o 0.1 precisa: novo jogo, ficha do técnico, propostas, salvar/carregar, configurações, fim de temporada, demissão.

#### FR-50: Interface adaptável, moderna e usável (marco 0.1)
A interface se adapta de 360 px de largura até HiDPI e segue o protótipo `Docs/prototipo-final-uaifoot.html` em hierarquia, fluxo e retorno visual. O contrato detalhado é `DESIGN.md` + `EXPERIENCE.md` em `ux-designs/ux-UaiFoot-2026-12-03/`.
- Em 360×800, 390×844, 844×390 e 768×1024, nenhum conteúdo ou controle fica cortado ou fora de alcance.
- Toda ação é possível só por toque; nada depende de teclado, hover ou arrastar.
- No celular: barra inferior de navegação, Avançar fixo, tabelas como lista de cartões e comparação de propostas empilhada.
- O menu só mostra telas prontas; nenhuma tela mostra texto interno de desenvolvimento.
- Valores monetários não quebram linha; mensagens dizem o que de fato aconteceu.
- Nenhum texto fica abaixo de 11 px, cortado ou com palavra partida; nenhum rótulo interno de desenvolvimento aparece.
- O visual é minimalista, com foco no conteúdo e no uso rápido, em tons suaves derivados das cores do clube dirigido, mantendo o contraste de NFR-5.
- **Adaptação em tempo real:** a interface se reorganiza no momento em que a janela muda de tamanho, de proporção ou de monitor, sem recarregar, sem perder o estado e sem pausar o que está acontecendo. Isso vale em toda tela, inclusive na partida ao vivo, no intervalo e com gaveta ou diálogo aberto.
  - Ao mudar de monitor com outra densidade (HiDPI, fator de escala do sistema), tamanho de texto e de controles se mantém legível, e nenhum elemento fica borrado ou fora da tela.
  - A escala da interface acompanha a janela: cresce em monitores grandes e encolhe em janelas pequenas, sem passar do texto mínimo de 11 px.
  - Cada tela troca de arranjo por faixa de largura, e não só de escala. Exemplos: barra lateral completa ou só com ícones, colunas lado a lado ou empilhadas, e informação secundária movida, nunca removida.
  - Teste de aceitação: com o jogo em andamento, redimensionar a janela entre 960×600, 1366×768, 1920×1080 e uma proporção alta (ex.: 1400×1000). Em cada passo, toda tela mostra todo o conteúdo e todos os controles, sem corte e sem reiniciar.

#### FR-19: Feed e notificações
O mundo publica um feed (resultados, demissões, recordes, convites) filtrável por clube, competição e tipo, com ticker no rodapé; prioridade Interrompe / Feed / Silencioso por tipo.
- Evento do tipo Interrompe sempre para o avanço; Silencioso nunca aparece no ticker.

#### FR-20: Salvar e carregar
O usuário salva manualmente em slots e o jogo faz autosave sem pausar; carregar continua do mesmo dia com o mesmo RNG.
- No navegador, saves ficam no armazenamento local do navegador e podem ser exportados/importados como arquivo.
- Save nunca fica corrompido se o jogo fechar no meio.
- No navegador, o jogo pede armazenamento persistente e avisa quando o navegador pode apagar dados, sugerindo exportar.
- A partir do 1.0.0, saves de versões antigas são migrados automaticamente com backup do original; nos 0.x, save de versão anterior é recusado com mensagem clara.

#### FR-36: Configurações
Três níveis de configuração: fixas do save (pack, seed, modo, seleção-alvo), ajustáveis do save (VAR, nível de caos, o que interrompe o avanço, autosave) e globais (idioma, tema, velocidade da rodada ao vivo, nº de threads, pasta de saves no desktop).
- No navegador, configurações globais ficam no armazenamento local; nº de threads e pasta de saves não se aplicam.

### 4.7 Dados e pack real

#### FR-21: Pack real distribuído
Cada versão do jogo é distribuída com um **pack real 2027** gerado pelo data-builder antes do release, incluindo nomes, escudos, técnicos e jogadores reais dos clubes nacionais.
- Todo release, inclusive os pré-releases 0.x a partir do 0.1, leva o pack real.
- O processo de release roda o data-builder, aplica a lista de exclusão (FR-23), valida e empacota o pack no instalador desktop e no site web.
- Cada clube tem escudo real quando disponível, com fallback para escudo gerado a partir das cores; cores e padrão de uniforme vêm do pack.
- Pack novo vale só para novos saves; saves antigos seguem no mundo deles.
- O pack real fica só nos artefatos de release (instaladores e site), nunca no histórico do Git; o pack fictício continua no repositório para testes.
- Wikipédia e BID da CBF não são usados como fonte.

#### FR-22: data-builder
O mantenedor gera o pack real a partir de fontes públicas (Wikidata, openfootball, transfermarkt-datasets, escudos) com um comando, completando lacunas por geração determinística (seed fixa), e valida o pack (`pack validate`) antes do release.
- Cada dado do pack registra sua fonte.
- Todo clube tem ≥ 23 profissionais (3 GOL, 8 DEF, 7 MEI, 5 ATA) + 7 juniores; `pack validate` falha se não cumprir.
- O build gera relatório de cobertura (% de jogadores reais por clube) e de conflitos; casos ambíguos ficam fora do pack e são completados por geração.
- Patrocinadores e árbitros são sempre fictícios.
- Cobertura: ~160 clubes nacionais + demais clubes dos estaduais.

#### FR-23: Remoção a pedido
Se um clube, atleta ou técnico pedir remoção, o mantenedor o adiciona a uma **lista de exclusão**; o data-builder substitui esse dado (nome, escudo, imagem) por um fictício no próximo release.
- O processo de pedido está documentado no repositório (README/issue template).

### 4.8 Mundo vivo (marco 0.2)

#### FR-24: Evolução e ciclo de vida
Jogadores evoluem por curva de idade (sobe até ~27, estável até ~30, cai depois) rumo ao potencial, acelerada por minutos, nível da liga e estrutura; aposentam a partir de ~33; cada clube gera regens anuais proporcionais à base.
- Em 20 temporadas simuladas, o nível médio de cada liga se mantém estável.

#### FR-25: Treino, lesões e base
O usuário define foco de treino do elenco e individual; lesões dependem de condição e sequência de jogos; a base sub-21 permite promover juniores a qualquer momento e marcar amistosos; torneios amistosos de pré-temporada e de verão rendem receita e ritmo.

#### FR-26: Finanças básicas
Clubes têm caixa, receitas (bilheteria, TV, premiação, vendas) e despesas (folha, manutenção, juros), com relatório mensal. A diretoria define orçamento de transferências e teto salarial a cada temporada. Saldo negativo prolongado leva a salários atrasados, venda forçada e, no limite, transfer ban. Finanças passam a pesar na confiança da diretoria (FR-4).

### 4.9 Mercado (marco 0.3)

#### FR-27: Transferências e contratos
Duas janelas por ano; compra, empréstimo (com/sem opção), troca, jogador livre, pré-contrato nos últimos 6 meses; contratação de juniores de outros clubes com compensação de formação. Contratos com salário, duração, multa, bônus e alertas aos 12 e 6 meses.

#### FR-28: Negociação interativa
O usuário propõe ao clube (valor, parcelas, bônus), recebe aceite, recusa ou contraproposta com prazo, e depois negocia com jogador e empresário (com personalidade). Respostas chegam na Caixa de entrada.

#### FR-29: IA dos clubes e rumores
Clubes da IA avaliam carências, idade e orçamento e negociam entre si; rumores antecedem parte das negociações e podem não se confirmar; tudo aparece no feed.

#### FR-30: Satisfação e promessas
Jogadores têm satisfação 0–100 e fazem pedidos (aumento, renovação, saída); o técnico pode prometer (ex.: titular em 5 jogos); promessa descumprida derruba a satisfação dele e dos amigos.

### 4.10 Clube (marco 0.4)

#### FR-31: Estádio
Capacidade e preço por setor e por competição, sócio-torcedor, obras com custo e prazo, gramado que se desgasta, manutenção, exigências mínimas por competição, fator casa ligado ao público e aluguel do estádio fora das datas de jogo. Obras de CT e base melhoram treino e regens.

#### FR-32: Patrocínio
Cotas (master, material esportivo, secundárias, naming rights) com fixo e bônus por meta; propostas por reputação; tela mostra pago e a conquistar.

### 4.11 Competições internacionais (marco 0.5)

#### FR-33: Libertadores, Sul-Americana e Recopa
Clubes classificados disputam as competições continentais com o mesmo motor. `[ASSUMPTION: clubes estrangeiros são gerados como os jogadores do exterior, sem simular suas ligas]`

### 4.12 Carreira avançada e editor (marco 1.0.0)

#### FR-34: Cursos, prêmios e histórico
Cursos de licença (meses, com custo) elevam licença e atributos; prêmios mensais (técnico do mês) e anuais na virada de temporada (Melhor Técnico / técnico do ano, técnico revelação, Melhor Clube, Melhor País, Melhor Jogador de cada uma das 12 posições, Bola de Ouro, seleção/craque do campeonato e prêmio ao clube pelo artilheiro de cada competição), todos salvos permanentemente com o ano da conquista em um histórico de premiações e galeria de troféus; histórico de carreira ao longo das décadas.

#### FR-35: Editor de packs
O usuário edita times, jogadores e competições dentro do app e salva no formato de pack aberto, gerando novos saves a partir dele.

## 5. Requisitos não funcionais transversais

- **NFR-1 Desempenho (desktop, 8 threads):** dia cheio (~200 partidas) ≤ 100 ms; temporada sem UI ≤ 30 s; novo jogo ≤ 3 s; carregar save ≤ 2 s; memória ≤ 8 GB (era 1 GB; decisão de 17/12/2026: o jogo roda com 2 GB e pode chegar a 8 GB). No navegador `[ASSUMPTION: metas relaxadas — temporada ≤ 2 min, dia cheio ≤ 500 ms]`. A UI nunca espera a simulação.
- **NFR-2 Determinismo:** mesma seed + mesmos comandos ⇒ mesmo save (mesmo hash) com 1 ou N threads, entre Windows, Linux **e navegador**; salvar-carregar-continuar dá o mesmo hash que simular direto.
- **NFR-3 Offline:** nenhum conteúdo remoto em tempo de jogo; o jogo funciona sem internet após carregado/instalado.
- **NFR-4 Tamanho do save:** histórico completo só das 2 últimas temporadas; o resto vira resumo. Save de 30 temporadas ≤ 50 MB `[ASSUMPTION]`.
- **NFR-5 Acessibilidade:** tema claro/escuro, nada depende só de cor, contraste AA, escala de fonte, navegação completa por teclado, alvos ≥ 36 px (44 px nos principais e em todos os alvos no celular); contraste mínimo 4,5:1 em texto e 3:1 em bordas de campo e foco.
- **NFR-6 Tela:** web responsiva a partir de **360×640**; app desktop com janela mínima **960×600** (era 1366×768; reduzida com o host Bevy, AD-29); HiDPI e troca de monitor com escala diferente. A interface se adapta em tempo real ao redimensionar (FR-50). Nenhum conteúdo cortado em qualquer tamanho suportado.
- **NFR-7 Idioma:** pt-BR no lançamento, textos externalizados para tradução futura.
- **NFR-8 Reproduzir bugs:** relatório de erro com último autosave, log de comandos e log técnico reproduz o problema.

## 6. Plataformas, distribuição e licença

- **Plataformas:** navegador (computador e celular), Windows (`.msi`), Linux (`.AppImage`/`.deb`), e CLI como ferramenta (simulação em massa, calibragem, `pack validate`) — não é uma interface de jogo. macOS fora de escopo (usa a versão do navegador). App nativo para celular (lojas) fora de escopo.
- **Distribuição:** gratuita; app desktop sem assinatura de código (aviso do SmartScreen aceito). Versão web hospedada como site estático `[ASSUMPTION]`.
- **Licença:** código open source (licença específica a definir); sem monetização.

## 7. Estética e tom

- Segue o protótipo: tema padrão escuro esverdeado; com clube assumido, tons suaves das cores dele (FR-50). Minimalista, Inter + Space Grotesk, camisas e bandeiras desenhadas; escudo real quando houver, gerado quando não (FR-21).
- Linguagem pt-BR coloquial de boleiro ("bicho", "pendurado", "preleção", "retranca"). "Uai" é só a marca: mineiridade leve, sem regionalizar textos.
- Relação com o Brasfoot: **apenas inspiração de gênero** — nenhum nome, arte, dado ou código dele; "sucessor" não é usado na comunicação.

## 8. Riscos

- **Dados reais (aceito conscientemente):** distribuir nomes e escudos de clubes (marcas), nomes de atletas (direito de imagem) e dados do Transfermarkt (termos de uso) pode gerar pedidos de remoção. Mitigação: FR-23 (lista de exclusão), sem fotos de jogadores, registro de fonte por dado, projeto sem fins lucrativos.
- **Celular:** memória e CPU menores podem estourar o orçamento do Worker em aparelhos fracos. Mitigação: medir em aparelho real antes de fechar o 0.1.
- **Navegador + multithread:** paralelismo no navegador tem restrições; risco de desempenho e de divergência de determinismo. Mitigação: NFR-2 testado também no build web.
- **Escopo do 1.0.0 grande para hobby:** jogo completo em duas plataformas, ~2,5–3× o marco 0.1. Mitigação: marcos 0.x com critério de pronto, jogáveis pelo autor desde o 0.1.

## 9. Não-objetivos

- Multiplayer, partida em 2D, sistema de conquistas, app nativo para celular.
- Simular ligas estrangeiras.
- Calibragem realista (o caos é proposital).
- Edição de save.
- Monetização.

## 10. Escopo do 1.0.0 e marcos

**O 1.0.0 é o jogo completo: FR-1 a FR-36 e FR-50.** Ele é construído em marcos `0.x`, cada um com critério de pronto próprio, para calibrar um sistema de cada vez. Só o 1.0.0 é anunciado como lançamento. `[ASSUMPTION: versões 0.x são pré-releases públicos no GitHub; compatibilidade de save entre 0.x não é garantida — o formato só fica estável a partir do 1.0.0]`

| Marco | Conteúdo | Pronto quando |
| --- | --- | --- |
| **0.1** | FR-1 a FR-23, FR-36 e FR-50: carreira, seleções, calendário nacional + Ranking CBF, motor/VAR, rodada ao vivo, notas, tática, UI web (computador e celular) e desktop, save, pack real | 10 temporadas sem erro; gols 2,8–3,3; save idêntico 1×N threads e entre plataformas; carreira UJ-1 a UJ-5 jogável no navegador (computador e celular) e no desktop |
| **0.2** | Mundo vivo (FR-24 a FR-26) | 20 temporadas com nível médio das ligas estável; finanças sem quebradeira generalizada da IA |
| **0.3** | Mercado (FR-27 a FR-30) | IA mantém elencos completos e plausíveis por 20 temporadas; negociação completa jogável |
| **0.4** | Clube (FR-31, FR-32) | Estádio e patrocínio afetam caixa e público de forma visível e calibrada |
| **0.5** | Internacionais (FR-33) | Libertadores, Sul-Americana e Recopa rodam no calendário sem conflito de datas |
| **1.0.0** | Carreira avançada e editor (FR-34, FR-35) | Todos os critérios anteriores seguem verdes; pack editado gera save jogável; formato de save congelado |

**No 0.1** elencos, idades e contratos de jogadores são estáticos (sem evolução, aposentadoria nem transferências); orçamento do clube é valor estático do pack e multas não afetam caixa. A IA "contrata" a partir do 0.3.

Ordem interna dentro de cada marco: o core funciona e é testado pela CLI antes da UI correspondente.

## 11. Métricas de sucesso

**Primárias**
- **SM-1:** Calibragem — 10 mil partidas dentro das faixas de FR-11. Valida FR-11.
- **SM-2:** Estabilidade — 10 temporadas sem erro e hash idêntico 1×N threads e entre plataformas. Valida FR-8, FR-9, NFR-2.
- **SM-3:** Diversão do autor — o autor joga ao menos uma carreira de 5+ temporadas sem abandonar.

**Secundárias**
- **SM-4:** Velocidade — temporada completa dentro de NFR-1. Valida NFR-1.

**Contramétricas (não otimizar)**
- **SM-C1:** Realismo estatístico — não aproximar dos números do futebol real; contrabalança SM-1.
- **SM-C2:** Quantidade de telas/opções — não adicionar profundidade que quebre a regra dos 2 cliques; contrabalança o escopo dos marcos.

## 12. Questões em aberto

1. Licença do código (MIT, GPL, outra).
2. Fonte dos escudos reais no data-builder e formato das imagens.
3. Metodologia do Ranking CBF e formatos reais dos 27 estaduais 2027 (tarefas de levantamento dos docs).
4. Definição do "nível de caos" ajustável por save.
5. Dimensões finais da grade tática e lista final de características.

## 13. Índice de suposições

- §4.6 FR-50 — barra inferior com Início, Caixa, Elenco, Calendário e Mais; instalação como PWA não é requisito do 0.1.

- §4.1 FR-2 — atributos do técnico em escala 1–20.
- §4.3 FR-9 — até o marco 0.5, vagas continentais só afetam calendário e reputação.
- §4.4 FR-11 — favorito = força média do XI titular ≥ 10 pontos acima, em campo neutro.
- §4.11 FR-33 — clubes estrangeiros das continentais são gerados, sem simular suas ligas.
- §5 NFR-1 — metas de desempenho relaxadas no navegador (temporada ≤ 2 min, dia cheio ≤ 500 ms).
- §5 NFR-4 — save de 30 temporadas ≤ 50 MB.
- §6 — versão web hospedada como site estático.
- §10 — versões 0.x são pré-releases públicos; formato de save só estável a partir do 1.0.0.
