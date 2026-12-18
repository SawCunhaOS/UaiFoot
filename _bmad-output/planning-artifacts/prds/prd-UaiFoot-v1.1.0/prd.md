---
title: "PRD — UaiFoot v1.1.0 (Expansão Internacional, Leilão e Peneiras)"
version: "1.1.0"
created: "2026-12-01"
status: "draft"
base_spec: "../../../specs/spec-UaiFoot/SPEC.md"
---

# PRD — UaiFoot v1.1.0

## 1. Visão e Motivação

A versão **1.0.0** entrega a experiência brasileira completa, estável e congelada, incluindo o **Editor integrado** e o **Importador Brasfoot** (marco `0.7`), que traz para dentro de `.uaipack` a base que o usuário tiver instalada. A instalação original do Brasfoot 22-23 tem 703 clubes, 224 países como seleções e configuração de liga só para Brasil e Espanha; bases maiores dependem de arquivos da comunidade (ver `Docs/comparacao-referencias.md`, I9).

A **v1.1.0** desbloqueia o potencial completo dessas bases multi-país e incorpora os recursos clássicos do gênero que ficaram propositalmente fora da `1.0.0` para proteger o escopo inicial:

1. **Ligas estrangeiras jogáveis**: escolher quais países ativar no Novo Jogo (ex.: Brasil + Argentina + Inglaterra + Espanha + Portugal), jogar e trocar de clube entre países com calendários reais (ano-calendário na América do Sul e temporada europeia ago–mai), além de transferências internacionais reais entre clubes das ligas ativas.
2. **Leilão de jogadores**: evento de mercado opcional (configurável em `RuleSet`) onde clubes disputam jogadores listados em leilão aberto por rodadas determinísticas.
3. **Peneiras internacionais da base**: evento anual que traz jovens talentos (16–20 anos), incluindo promessas estrangeiras (priorizando países vizinhos/sul-americanos conforme reputação do clube), com CPE (faixa de potencial estimada) e integração imediata à base sub-21.
4. **Migração transparente `1.0.0 → 1.1.0`**: saves da `1.0.0` continuam abrindo sem perda via cadeia de migração automática (`crates/save/src/migration.rs`).

## 2. Objetivos e Métricas de Sucesso

| Métrica | Meta v1.1.0 |
|---|---|
| Ligas ativas simultâneas (desktop 8 threads) | Até 8 países ativos com dia cheio ≤ 150 ms e temporada ≤ 45 s |
| Ligas ativas simultâneas (web single-thread) | Até 4 países ativos com dia cheio ≤ 600 ms e Worker ≤ 2 GB (era 512 MB; decisão de 17/12/2026) |
| Tamanho do save (30 temporadas, 4 países) | ≤ 65 MB após compactação anual |
| Determinismo | Hash bit a bit idêntico em 1×N threads, Linux, Windows e WebAssembly |
| Retrocompatibilidade de save | 100% dos saves dourados `1.0.0` migram sem erro com backup automático |

## 3. Requisitos Funcionais (FR-37 a FR-49 e FR-51 a FR-64)

### FR-37 — Seleção de ligas/países ativos e calendários multi-país
- No assistente de **Novo jogo** (após escolher um `.uaipack` com múltiplos países), o usuário seleciona quais países terão ligas simuladas (padrão: Brasil; aviso de desempenho acima de 8 países no PC ou 4 na web).
- Países não selecionados continuam existindo como seleções e adversários continentais/mundiais sem simular ligas completas.
- Cada país respeita sua própria janela de virada de temporada (ex.: dezembro na América do Sul, junho na Europa) via `CompetitionDef` declarativa.

### FR-38 — Carreira internacional de técnico e mercado entre países ativos
- O técnico pode receber propostas de clubes de qualquer país ativo compatível com sua reputação, licença e histórico.
- A IA de mercado negocia transferências entre clubes de todos os países ativos, respeitando janelas de inscrição e limites de estrangeiros de cada liga.
- Competições continentais (Libertadores, Champions, etc., quando declaradas no pack) consomem os classificados reais das ligas ativas daquele continente.

### FR-39 — Leilão de jogadores (opcional por `RuleSet`)
- Em janelas configuradas pelo `RuleSet`, jogadores livres de destaque ou colocados em leilão por clubes entram numa sala de leilão com lance mínimo, incremento fixo e prazo em dias.
- Usuário e clubes da IA enviam lances pela Caixa de entrada / tela de Contratações; empates seguem ordem determinística de chegada/seed.
- Pode ser ligado/desligado nas opções do pack e do save.

### FR-40 — Peneiras anuais da base (incluindo jovens estrangeiros)
- Uma vez por temporada (início ou virada), o clube realiza peneira trazendo de 3 a 5 jovens (16–20 anos) para avaliação, incluindo percentual configurável de estrangeiros (ex.: sul-americanos) proporcional à estrutura da base/CT e reputação.
- O usuário escolhe quais integrar à base sub-21 (respeitando teto da academia) com faixa qualitativa de potencial (CPE) visível.

### FR-41 — Continentais de outros continentes (Champions, Europa League, etc.)
- Competições continentais europeias e de outras confederações são declaradas como `CompetitionDef` (`.ron`), consumindo os classificados reais das ligas ativas daquele continente e completando vagas restantes com clubes gerados/importados do pack.

### FR-42 — Classificação ao vivo (Live Table) na rodada simultânea
- Durante a tela ao vivo (tanto em "Minha partida" quanto em "Todas as partidas simultâneas"), um painel/gaveta exibe a tabela da competição recalculada em tempo real a cada gol da rodada, destacando mudanças de posição, G4/acesso e Z4/rebaixamento.

### FR-43 — Presets de dificuldade / "Modo Overhaul"
- No assistente de **Novo jogo**, o usuário escolhe entre presets de dificuldade (**Clássico**, **Desafiador / Overhaul**, **Personalizado**) que ajustam multiplicadores do `RuleSet` (fadiga, duração de lesões, agressividade da IA no mercado e exigência de reputação/diretoria).

### FR-44 — Rivalidades e clássicos no pack
- Clubes podem declarar lista opcional de `rivais: Vec<ClubId>` no pack. Jogos contra rivais ganham peso extra de público, moral, impacto na confiança de diretoria/torcida e destaque visual na narração e no feed.

### FR-45 — Comparador de jogadores lado a lado
- Em qualquer lista de elenco, busca global ou leilão, o usuário pode selecionar 2 jogadores e abrir a visualização lado a lado comparando os 16 atributos, posições, características, forma, idade e valor/salário em 1 clique.

### FR-46 — Recordes históricos do clube e da liga
- O `World` mantém resumos leves de recordes históricos (maior artilheiro do clube, maior goleada, maior sequência invicta, maior compra/venda e mais títulos) preservados sem poda na compactação anual e exibidos nas fichas de clube e competição.

### FR-47 — Exportar e importar táticas
- Na tela de Tática, o usuário pode exportar sua formação + funções + instruções individuais + postura em um arquivo JSON curto e importá-lo em outro save ou compartilhá-lo com outros jogadores.

### FR-48 — Suporte multi-idioma (`pt-BR`, `en`, `es`)
- O catálogo `app/ui/src/i18n/` passa a incluir traduções completas em **Inglês (`en`)** e **Espanhol (`es`)** além de **Português (`pt-BR`)**, alternáveis em Configurações globais sem reiniciar o save.

### FR-49 — Campo 2D leve na tela ao vivo (guiado por `GameEvent`)
- Alternador na tela ao vivo permitindo acompanhar a partida em **Campo 2D leve** (HTML5 `<canvas>` a 60 fps, 22 discos numerados nas cores dos uniformes movendo-se pela formação e postura, rastro da bola, zero impacto no determinismo do `core`), além de **Narração** e **Todas as partidas simultâneas**.
- Comemoração de gol com pausa de 3 segundos, card destacando nome/número do jogador e clube, e animação de confetes nas cores do time; avisos visuais para escanteio, falta, defesa, VAR, substituição, cartão amarelo (mini-cartão no disco) e expulsão (remove o disco do campo e exibe 🟥 no placar); pausa obrigatória no intervalo (45') exigindo confirmação para iniciar o 2º tempo; tabela de jogos em paralelo e Classificação ao vivo visíveis simultaneamente.

### FR-51 — Competições opcionais por save
- No assistente de **Novo jogo**, junto da escolha de países (FR-37), o usuário liga ou desliga grupos de competições: estaduais, copas regionais, continentais e torneios de seleções.
- A escolha fica gravada no save e vale a carreira inteira; competições desligadas não geram jogos nem vagas, e as vagas que dariam passam pela regra de redistribuição da `CompetitionDef`.

### FR-52 — Empréstimo bancário
- O usuário pode pedir e quitar empréstimos para o clube, com juros, prazo e teto calculado pela receita (estende a FR-26, story 10.8).
- A IA de clubes usa a mesma regra; a parcela entra no livro-caixa e pesa no orçamento da diretoria.

### FR-53 — Candidatar-se a vagas abertas
- Uma lista mostra os cargos abertos de clubes e seleções; o técnico pode se candidatar, e a resposta depende de reputação, licença e histórico (estende a FR-3).

### FR-54 — Histórico de confrontos e líderes de assistências
- O pré-jogo mostra o histórico de confrontos com o adversário (jogos, vitórias, empates, derrotas e últimos resultados) (estende a FR-13).
- As competições mostram o ranking de assistências ao lado da artilharia (story 8.3).

### FR-55 — Áudio mínimo
- Sons de gol, apito inicial, intervalo, apito final e cartão, com controle de volume e opção de desligar em Configurações (FR-36).
- Os sons são próprios do projeto ou de licença livre; nenhum arquivo de outro jogo é usado nem importado.

### FR-56 — Menos microgestão: treino delegado e renovação automática
- O usuário pode delegar o planejamento de treino ao auxiliar (FR-25) e ativar a renovação automática de contratos dentro de um teto salarial (FR-27).

### FR-57 — Patrimônio do técnico
- O salário de cada contrato (clube e seleção) e o bônus por meta são creditados todo mês num patrimônio pessoal do técnico, em centavos e de forma determinística; a tela Carreira mostra o saldo e o extrato por temporada.
- O patrimônio paga as despesas do próprio técnico: cursos de licença (épico 14), sempre pagos pelo técnico, nunca pelo clube, e a multa rescisória quando ele pede demissão sem cláusula de saída (FR-3).
- Enquanto estiver empregado (clube ou seleção), o técnico paga uma taxa anual para manter a licença, com valor por nível (C < B < A < Pro) definido no `RuleSet`. Sem saldo para a taxa, a licença fica suspensa até o pagamento: as propostas passam a considerar o nível abaixo e a Caixa de entrada avisa com prazo.
- O patrimônio não fica negativo: sem saldo, a ação é recusada com o motivo e o valor que falta.
- O salário do técnico entra na folha do clube quando a FR-26 existir; o patrimônio não se mistura ao caixa do clube.

### FR-64 — Campo 2D fiel à escalação e às regras
- Os discos ficam na posição da grade da formação e da postura escolhidas na Tática (FR-16), não num molde por setor; substituições e mudanças de tática ao vivo reposicionam os discos.
- Cada lance acontece num lugar coerente com a função do jogador: lateral e ala pelo próprio lado, zagueiro na área só em bola parada, atacante pelo centro; o goleiro nunca sai da área em jogada.
- Antes de cada chute ou gol narrado, a bola chega ao autor por uma sequência curta de passes entre setores vizinhos (defesa → meio → ataque), com o último passe do autor da assistência quando o motor o informar.
- Os passes entre lances respeitam proximidade e setor; sem lançamentos do goleiro direto ao atacante fora de reposição.
- Regras informadas pelo motor ficam visíveis: impedimento na linha do penúltimo defensor, escanteio e lateral do lado certo, expulso fora do campo, e reinício no meio após gol.
- Tudo segue só de apresentação: nada no campo 2D afeta o resultado (determinismo do `core`).

### FR-58 — Pênalti interativo
- Na disputa de pênaltis ao vivo, o usuário pode escolher o batedor de cada cobrança entre os jogadores em campo que ainda não bateram; sem escolha no prazo, vale a ordem definida na Tática (FR-16).

### FR-59 — Ranking de seleções
- Ranking mundial de seleções recalculado após cada data FIFA e torneio, por resultados ponderados (força do adversário e peso da partida).
- Aparece na tela Seleção e define os potes dos sorteios dos torneios de seleções.

### FR-60 — Torneio amistoso criado pelo usuário
- Na pré-temporada, o usuário cria um torneio com nome, sede, participantes convidados e fórmula (pontos corridos ou mata-mata); clubes da IA aceitam conforme calendário e reputação.
- O torneio gera receita e moral, sem efeito em ranking (estende a FR-25).

### FR-61 — Multar jogador
- O técnico pode multar um jogador por indisciplina (cartão vermelho, expulsão ou pedido recusado), com valor até um teto do salário mensal.
- A multa reduz a satisfação do jogador e pode afetar os amigos e os líderes do elenco (FR-30); o valor entra no caixa do clube (FR-26).

### FR-62 — Aposentar jogador com sucessor
- O usuário pode encerrar a carreira de um jogador veterano acima de uma idade mínima e indicar um jovem da base como sucessor.
- O sucessor recebe bônus de moral e de evolução por um período, e o jogador aposentado pode virar técnico da IA (FR-3).

### FR-63 — Status de estrela
- Jogadores acima de um limite de força e reputação ganham o status de estrela, revisto a cada temporada.
- O status aumenta a pretensão salarial, a exigência de minutos (FR-30) e o destaque na imprensa e no feed.

## 4. Fora de Escopo da v1.1.0
- Multiplayer online ou servidor remoto.
- Vários técnicos humanos no mesmo save (revezamento local, como no Brasfoot): não objetivo (decisão de 15/12/2026). Cada save tem um único técnico do usuário.
- Simulação física 2D/3D no motor (o Campo 2D da FR-49 é puramente visual na camada UI, guiado pelos `GameEvent` do motor minuto a minuto).
- Monetização ou telemetria.
- Mecânicas não realistas de morte de atleta com perda de pontos (mantém-se apenas aposentadoria e lesões).
