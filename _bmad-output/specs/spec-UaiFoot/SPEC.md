---
id: SPEC-UaiFoot
companions:
  - acceptance-criteria.md
  - milestones.md
  - user-journeys.md
  - glossary.md
  - real-data.md
  - ../../planning-artifacts/architecture/architecture-UaiFoot-2026-11-29/ARCHITECTURE-SPINE.md
  - "../../../Docs/Sucessor do Brasfoot — Regras e Funcionalidades.md"
sources:
  - ../../planning-artifacts/prds/prd-UaiFoot-2026-11-29/prd.md
  - ../../planning-artifacts/prds/prd-UaiFoot-2026-11-29/addendum.md
---

> **Contrato canônico.** Este SPEC e os arquivos em `companions:` são o contrato completo, validado quanto à preservação, do que construir, testar e validar. As fontes no frontmatter servem só para rastreabilidade.

# UaiFoot

## Why

**Visão + projeto hobby.** Um manager de futebol brasileiro leve e rápido, com mundo que vive sozinho, para quem quer jogar uma carreira de técnico em sessões curtas, com seu clube real disputando o calendário nacional de verdade e com zebras. Roda no navegador e instalado no PC, sem conta, sem servidor e sem internet. O autor também quer um projeto em Rust divertido de construir e de jogar. Pilares que decidem os trade-offs: **Rápido** (temporada em minutos, ação comum a ≤ 2 cliques), **Vivo**, **Aleatório e justo** (a seed define tudo, a força define a probabilidade e nunca o resultado, de propósito mais caótico que o futebol real), **Editável** (packs abertos) e **Infinito** (décadas sustentadas por aposentadorias e regens).

## Capabilities

`CAP-N` = `FR-N` do PRD. O marco entre colchetes indica onde a capacidade entra (ver `milestones.md`). As cláusulas completas de aceite estão em `acceptance-criteria.md`.

- **CAP-1** [0.1]
  - **intent:** O usuário cria um save escolhendo pack, seed (informada ou aleatória), modo (carreira/livre) e opções do save.
  - **success:** Mesmo pack + mesma seed + mesmos comandos ⇒ mesmo mundo; criação ≤ 3 s no desktop.
- **CAP-2** [0.1]
  - **intent:** O usuário monta a ficha do técnico (dados, passado, licença, estilo, 30 pontos em 6 atributos, seleção-alvo opcional).
  - **success:** Reputação inicial = f(passado, licença, atributos); sem passado ⇒ propostas só de Série D e estaduais.
- **CAP-3** [0.1]
  - **intent:** No modo carreira, o técnico recebe de 3 a 5 propostas compatíveis e pode aceitar, negociar ou recusar; contratos, multas e a dança das cadeiras da IA valem para todos os técnicos.
  - **success:** Recusar todas avança o tempo até a próxima leva; clube que demite gera novas propostas, inclusive ao técnico empregado.
- **CAP-4** [0.1; finanças no 0.2]
  - **intent:** Diretoria e torcida mantêm confiança 0–100 que leva a alerta, ultimato e demissão.
  - **success:** < 50 ⇒ alerta, < 30 ⇒ ultimato, ultimato não cumprido (ou < 15 já avisado e sem jogo marcado) ⇒ demissão (< 15 sem ultimato: o usuário recebe o ultimato antes, o técnico da IA cai na hora); as 6 primeiras rodadas são protegidas, salvo goleadas em sequência.
- **CAP-5** [0.1]
  - **intent:** Todos os técnicos entram num ranking nacional mensal que alimenta reputação e propostas.
  - **success:** O ranking é recalculado no 1º dia do mês; com os demais fatores iguais, fica à frente quem tem mais títulos e vitórias ponderadas nas 2 últimas temporadas.
- **CAP-6** [0.1]
  - **intent:** O técnico com reputação suficiente é convidado para uma seleção e dirige clube e seleção ao mesmo tempo.
  - **success:** O convite só sai com cargo vago e reputação ≥ a exigida; em conflito de agenda, o auxiliar comanda o clube.
- **CAP-7** [0.1]
  - **intent:** O técnico convoca em cada data FIFA; seleções disputam amistosos, eliminatórias, torneio continental e Copa do Mundo com o mesmo motor.
  - **success:** Convocados desfalcam os clubes; jogadores do exterior são gerados com nomes fictícios por nacionalidade, com nível proporcional à seleção.
- **CAP-8** [0.1]
  - **intent:** O usuário avança o tempo dia a dia ou até o próximo jogo, e o motor simula todas as partidas e sistemas do dia.
  - **success:** O avanço para em evento interruptor; urgentes pendentes bloqueiam o avanço; itens vencidos recebem a resposta padrão.
- **CAP-9** [0.1]
  - **intent:** O mundo roda o calendário nacional completo (Séries A–D, Copa do Brasil, copas regionais, Supercopa Rei, 27 estaduais), com regulamentos vindos de dados.
  - **success:** Formatos, desempates, vagas e limites vêm do pack; depois do último formato conhecido, o formato se repete; as zonas também aparecem em texto.
- **CAP-10** [0.1]
  - **intent:** O jogo recalcula o Ranking CBF ao fim de cada temporada e usa o resultado para entradas na Copa do Brasil e na Série D.
  - **success:** O ranking parte da pontuação do ano-base no pack e muda as entradas da temporada seguinte.
- **CAP-11** [0.1]
  - **intent:** Cada partida é simulada minuto a minuto, com eventos ponderados por atributos, tática, moral, condição, mando e fator do dia.
  - **success:** Em 10 mil partidas favorito × azarão: 55–60% vitória / ~20% empate / 20–25% derrota; 2,8–3,3 gols por jogo; mandante vence ~45%; nenhum roteiro ou equilíbrio artificial.
- **CAP-12** [0.1]
  - **intent:** A partida aplica as Leis da IFAB 2026/27 e o protocolo do VAR, ambos configuráveis por dados.
  - **success:** O VAR pode ser desligado por competição (pack e opções do save); as regras das Leis podem ser atualizadas por pack.
- **CAP-13** [0.1]
  - **intent:** O usuário assiste à própria partida em narração de texto e intervém (trocas, tática, postura, preleção) vendo os placares da rodada.
  - **success:** Velocidades 1×/2×/4×, pausa e pular; pausa automática no intervalo e em lesão que exige troca; VAR mostrado como lance destacado.
- **CAP-14** [0.1]
  - **intent:** Cada jogador recebe uma nota de 0,5 a 10, em meias estrelas, pela tabela do doc de regras, com o cálculo visível.
  - **success:** Nota ≥ 8 sobe a moral e põe o jogador na seleção da rodada; ≤ 4 baixa a moral; média com mínimo de 10 jogos define a seleção e o craque do campeonato.
- **CAP-15** [0.1]
  - **intent:** Jogadores têm atributos 1–99, potencial oculto, características, posições com familiaridade e estado.
  - **success:** Perda por posição: natural 0%, adaptado ~10%, improvisado ~25%; juniores exibem só uma faixa qualitativa de potencial.
- **CAP-16** [0.1]
  - **intent:** O usuário define formação, postura, estilo, funções, instruções e numeração, e posiciona titulares numa grade.
  - **success:** Posicionar funciona por arrastar e soltar e também por clique/teclado; há escalação automática e sugestão de rodízio (< 70% de condição).
- **CAP-17** [0.1]
  - **intent:** A mesma UI e o mesmo core rodam no navegador e no desktop (Windows/Linux).
  - **success:** Um save exportado numa plataforma abre na outra, com as mesmas funcionalidades.
- **CAP-18** [0.1; telas extras por marco]
  - **intent:** O usuário navega por layout de gestão e layout de partida, com as telas do marco, busca global e atalhos.
  - **success:** Toda ação comum fica a ≤ 2 cliques do Início; ação irreversível pede confirmação com o efeito; todo nome é clicável e abre a ficha.
- **CAP-19** [0.1]
  - **intent:** O mundo publica um feed filtrável, com ticker e prioridade Interrompe/Feed/Silencioso por tipo.
  - **success:** Interrompe sempre para o avanço; Silencioso nunca aparece no ticker.
- **CAP-20** [0.1]
  - **intent:** O usuário salva em slots, o jogo faz autosave sem pausar, e carregar continua do mesmo dia com o mesmo RNG.
  - **success:** O save não corrompe se o jogo fechar no meio; salvar → carregar → continuar dá o mesmo hash que simular direto.
- **CAP-21** [0.1]
  - **intent:** Cada release distribui o pack real 2027 (clubes, escudos, técnicos e jogadores reais).
  - **success:** Todo release, 0.x inclusive, leva um pack validado; o pack real nunca entra no Git; um pack novo só vale para saves novos.
- **CAP-22** [0.1]
  - **intent:** O mantenedor gera o pack real a partir de fontes públicas com um comando e o valida.
  - **success:** `pack validate` falha se algum clube tiver menos de 23 profissionais (3 GOL, 8 DEF, 7 MEI, 5 ATA) + 7 juniores; todo dado registra a fonte; o build sai com relatório de cobertura e de conflitos.
- **CAP-23** [0.1]
  - **intent:** Quem pedir remoção é substituído por dados fictícios no próximo release, via lista de exclusão.
  - **success:** O item excluído não aparece com nome, escudo ou imagem reais no pack seguinte; o processo de pedido está documentado no repositório.
- **CAP-24** [0.2]
  - **intent:** Jogadores evoluem por curva de idade rumo ao potencial, aposentam, e os clubes geram regens.
  - **success:** Em 20 temporadas simuladas, o nível médio de cada liga se mantém estável.
- **CAP-25** [0.2]
  - **intent:** O usuário define treino do elenco e individual, gere a base sub-21 e marca amistosos; lesões dependem de condição e sequência de jogos.
  - **success:** Junior pode ser promovido a qualquer momento; torneios de pré-temporada e de verão rendem receita e ritmo.
- **CAP-26** [0.2]
  - **intent:** Clubes têm caixa, receitas, despesas e orçamento definido pela diretoria, e as finanças pesam na confiança.
  - **success:** Saldo negativo prolongado leva a salário atrasado, venda forçada e transfer ban; sem quebradeira generalizada da IA em 20 temporadas.
- **CAP-27** [0.3]
  - **intent:** O mercado funciona com duas janelas: compra, empréstimo, troca, jogador livre, pré-contrato e compensação de formação.
  - **success:** Há alerta de contrato aos 12 e aos 6 meses; pré-contrato só nos últimos 6 meses.
- **CAP-28** [0.3]
  - **intent:** O usuário negocia com o clube (valor, parcelas, bônus) e depois com o jogador e o empresário.
  - **success:** O clube responde com aceite, recusa ou contraproposta com prazo, na Caixa de entrada.
- **CAP-29** [0.3]
  - **intent:** Clubes da IA avaliam carências e negociam entre si, com rumores que podem não se confirmar.
  - **success:** A IA mantém elencos completos e plausíveis por 20 temporadas; tudo aparece no feed.
- **CAP-30** [0.3]
  - **intent:** Jogadores têm satisfação 0–100, fazem pedidos, e o técnico pode fazer promessas.
  - **success:** Promessa descumprida derruba a satisfação do jogador e dos amigos dele.
- **CAP-31** [0.4]
  - **intent:** O usuário gere o estádio: setores, preços, sócio-torcedor, obras, gramado e aluguel; obras de CT e base melhoram treino e regens.
  - **success:** Estádio afeta caixa e público de forma visível e calibrada.
- **CAP-32** [0.4]
  - **intent:** O clube negocia cotas de patrocínio com valor fixo e bônus por meta.
  - **success:** As propostas variam com a reputação; a tela mostra o que já foi pago e o que falta conquistar.
- **CAP-33** [0.5]
  - **intent:** Clubes classificados disputam Libertadores, Sul-Americana e Recopa com o mesmo motor.
  - **success:** As continentais rodam no calendário sem conflito de datas.
- **CAP-34** [1.0.0]
  - **intent:** O técnico faz cursos de licença, ganha prêmios e acumula histórico de carreira por décadas.
  - **success:** Curso concluído eleva licença e atributos; os prêmios e a galeria de troféus aparecem no histórico.
- **CAP-35** [1.0.0]
  - **intent:** O usuário edita times, jogadores e competições no app e salva no formato de pack aberto.
  - **success:** Um pack editado gera um save jogável.
- **CAP-36** [0.1]
  - **intent:** O usuário configura em três níveis: fixas do save, ajustáveis do save e globais.
  - **success:** Fixas não mudam depois da criação; no navegador, nº de threads e pasta de saves não aparecem.

## Constraints

- **Determinismo (NFR-2):** mesma seed + mesmos comandos ⇒ mesmo hash de save com 1 ou N threads e entre Windows, Linux e navegador. Vence qualquer otimização.
- **Desempenho (NFR-1, desktop com 8 threads):** dia cheio (~200 partidas) ≤ 100 ms; temporada sem UI ≤ 30 s; novo jogo ≤ 3 s; carregar ≤ 2 s; memória ≤ 8 GB (era 1 GB; decisão de 17/12/2026: o jogo roda com 2 GB e pode chegar a 8 GB). A UI nunca espera a simulação.
- **Offline (NFR-3):** nada remoto em tempo de jogo; sem conta e sem servidor.
- **Save (NFR-4):** histórico completo só das 2 últimas temporadas, o resto vira resumo; nos 0.x, save de versão anterior é recusado com mensagem clara; a partir do 1.0.0, migração automática com backup.
- **Acessibilidade (NFR-5):** tema claro/escuro, nada depende só de cor, contraste AA, escala de fonte, navegação completa por teclado, alvos ≥ 36 px (44 px nos principais).
- **Tela (NFR-6):** web responsiva a partir de 360×640; desktop com janela mínima 1366×768; HiDPI (FR-50, AD-28).
- **Idioma (NFR-7):** pt-BR no lançamento, com todos os textos externalizados.
- **Reprodução de bugs (NFR-8):** relatório de erro com último autosave, log de comandos e log técnico deve reproduzir o problema.
- **Plataformas:** navegador desktop, Windows (`.msi`) e Linux (`.AppImage`/`.deb`); a CLI é só ferramenta (simulação em massa, calibragem, `pack validate`), nunca interface de jogo.
- **Distribuição:** gratuita, open source, sem monetização; app desktop sem assinatura de código.
- **Regras como dados:** formatos de competição, Leis, VAR, notas e calendário vêm do pack, não do código.
- **Pack real** só em artefatos de release (instaladores e site), nunca no Git; o pack fictício fica no repositório para testes. Wikipédia e BID da CBF não são fonte.
- **Ordem de construção:** dentro de cada marco, o core funciona e é testado pela CLI antes da UI correspondente.
- **Estética:** segue o protótipo `Docs/Prancheta — Protótipo da interface – Prancheta — app (protótipo navegável).html`: tema escuro esverdeado com acento verde-gramado, Inter + Space Grotesk, camisas e bandeiras desenhadas. Linguagem pt-BR coloquial de boleiro; "Uai" é só marca, sem regionalizar os textos.
- **Brasfoot:** só inspiração de gênero. Nenhum nome, arte, dado ou código dele, e a palavra "sucessor" não aparece na comunicação.
- **Precedência:** este SPEC prevalece sobre os docs em `Docs/`; o doc de regras vale para fórmulas e regulamentos, não para escopo, marcos ou dados. Onde ele diz "MVP", leia-se 0.1.
- **Arquitetura:** decisões técnicas, stack e versões estão em `ARCHITECTURE-SPINE.md`, que prevalece sobre o addendum do PRD.

## Non-goals

- Multiplayer, partida em 2D, sistema de conquistas, app nativo para celular, macOS nativo (macOS usa o navegador).
- Simular ligas estrangeiras (o exterior entra só como jogadores e clubes gerados).
- Calibragem realista: o caos é proposital (SM-C1: não aproximar dos números reais).
- Edição de save.
- Monetização.
- Profundidade que quebre a regra dos 2 cliques (SM-C2).
- Posicionamento com/sem bola na tática (depois do 1.0.0).

## Success signal

- **0.1 pronto:** 10 temporadas sem erro; 10 mil partidas dentro das faixas da CAP-11; hash idêntico em 1×N threads e entre Windows, Linux e navegador; carreira UJ-1 a UJ-5 jogável no navegador e no desktop.
- **1.0.0 pronto:** os critérios de todos os marcos seguem verdes, um pack editado gera save jogável e o formato de save está congelado; o autor joga uma carreira de 5+ temporadas sem abandonar.

## Assumptions

- Atributos do técnico em escala 1–20 (CAP-2).
- Até o 0.5, as vagas continentais só afetam calendário e reputação (CAP-9).
- Favorito = força média do XI titular ≥ 10 pontos acima, em campo neutro (CAP-11).
- Clubes estrangeiros das continentais são gerados, sem simular as ligas deles (CAP-33).
- Metas no navegador: temporada ≤ 2 min, dia cheio ≤ 500 ms, single-thread; Worker ≤ 2 GB (era 512 MB; decisão de 17/12/2026).
- Save de 30 temporadas ≤ 50 MB.
- Web hospedada como site estático (GitHub Pages, cada release em `/vX.Y.Z/`).
- Versões 0.x são pré-releases públicos no GitHub; o formato de save só fica estável no 1.0.0.
- Escudos em PNG.

## Open Questions

- Qual licença do código (MIT, GPL, outra)?
- Qual a fonte dos escudos reais e o formato das imagens?
- Qual a metodologia do Ranking CBF e quais os formatos reais dos 27 estaduais 2027?
- O que exatamente o "nível de caos" ajustável por save altera?
- Quais as dimensões finais da grade tática e a lista final de características?
- Como fechar as pendências de dados do pack (ver `real-data.md`)?
