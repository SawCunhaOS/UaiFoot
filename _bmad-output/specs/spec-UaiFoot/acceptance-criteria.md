# Critérios de aceite por capacidade

Cláusulas que complementam intent/success de cada `CAP-N` no SPEC.md. Fórmulas, tabelas de regulamento e pontos de nota estão no doc de regras (companion adotado).

## Carreira do técnico

**CAP-1** — Opções do save no assistente: VAR por competição, nível de caos, o que interrompe o avanço e frequência de autosave (ver CAP-36).

**CAP-2** — Ficha: nome, idade, nacionalidade, estado natal, passado como atleta, licença CBF, estilo, formação preferida, pretensões. Atributos: Tática, Leitura de jogo, Motivação, Gestão de elenco, Desenvolvimento, Negociação. A seleção-alvo fica registrada como objetivo.

**CAP-3**
- Uma proposta é compatível por reputação, estilo, salário vs orçamento e região. Cada proposta traz meta, salário, duração (1–4 anos) e multa.
- O contrato tem salário, duração, multa nos dois sentidos, bônus por meta, orçamento mínimo de transferências (efetivo no 0.3), autonomia (comissão técnica e contratações) e, em alguns clubes, cláusula de exclusividade visível na proposta.
- Sair no meio do contrato exige pagar multa (negociável pelo clube atual) e reduz a reputação de fidelidade.
- O técnico pode pedir renovação ou aumento com nota da temporada boa, e pode pedir demissão pagando multa, salvo cláusula de saída.
- Técnicos da IA também são demitidos e trocados ("dança das cadeiras" no feed); jogadores aposentados podem virar técnicos da IA.

**CAP-4**
- 0.1: critério só de desempenho (resultados vs meta e vs expectativa de força, sequência, clássicos). Do 0.2 em diante as finanças também contam (CAP-26).
- Alerta traz meta curta. Demissão implica multa e volta ao mercado.
- Perfil da diretoria (paciente, exigente, política) define a velocidade da queda.
- Torcida < 30 protesta: o público cai e a diretoria perde pontos toda semana.
- Relatório de fim de temporada com nota da temporada (0–10) e meta da temporada seguinte.

**CAP-5** — Critérios do ranking: vitórias ponderadas, títulos, acessos e campanhas acima do esperado; as 2 últimas temporadas pesam mais.

## Seleções

**CAP-6**
- Um painel mostra a reputação atual vs a exigida para a seleção-alvo.
- Recusar um convite reduz por um período a chance de novo convite daquela seleção.
- Metas, avaliação e demissão são independentes entre clube e seleção; as duas afetam reputação e ranking.

## Tempo e competições

**CAP-8** — O usuário configura por save quais tipos de evento interrompem o avanço.

**CAP-9**
- Regulamentos do ano-base mais mudanças já anunciadas (ex.: Série C de 24 para 28 clubes; Copa do Brasil com 128 clubes).
- Copas regionais: Copa do Nordeste, Copa Verde e Copa Sul-Sudeste.
- Premiação e limites de inscrição e de estrangeiros (ex.: 8 por partida) vêm do pack.
- Tabelas mostram zonas (título, vagas, acesso, rebaixamento) e artilharia por competição.
- Vagas de Libertadores e Sul-Americana são calculadas; antes do 0.5, os classificados ficam com essas datas vazias.

## Partida

**CAP-11**
- 90 minutos + acréscimos sorteados; prorrogação e pênaltis em mata-mata.
- Eventos: gol, assistência, cartões, lesão, pênalti, gol contra, defesa difícil. Fatores do dia: ±10%.

**CAP-12** — Leis: 5 substituições em 3 paradas, suspensões, W.O. com menos de 7, contagens de 5 s/8 s e árbitro como entidade que pode errar. VAR ativo por padrão.

**CAP-13**
- Pré-jogo mostra a provável escalação do adversário.
- Durante o jogo: estatísticas e filtro da narração (completa ou só lances importantes).
- Jogador lesionado pode seguir "no sacrifício" se não houver troca; sem trocas disponíveis, o time segue com 10.

**CAP-14** — O craque do jogo recebe o dobro do bicho (efeito no caixa a partir do 0.2).

## Elenco e tática

**CAP-15** — Atributos técnicos, físicos, mentais e de goleiro; até 2 características; estado = moral, condição, forma, lesão e suspensão.

**CAP-16**
- Na grade tática, a célula define a posição real.
- Funções por jogador (ex.: zagueiro construtor, volante marcador, centroavante pivô) e instruções individuais (subir ao ataque, ficar na defesa, marcar adversário).
- Também: funções-chave (capitão e cobradores).
- O jogador pode pedir um número e ficar insatisfeito se não ganhar (efeito na satisfação a partir do 0.3).

## Interface

**CAP-17** — Para levar o save entre plataformas, exportar e importar arquivo.

**CAP-18**
- Layout de gestão: menu lateral fixo e cabeçalho com botão Avançar e o próximo compromisso.
- Telas do 0.1: Início, Caixa de entrada, Calendário, Elenco, Tática, Partidas, Competições, Clubes, Técnicos, Seleção, Carreira, ficha de jogador em gaveta, busca global (Ctrl+K) e atalhos (Espaço, Esc, números, `?`).
- Telas que o protótipo não tem e o 0.1 precisa: novo jogo, ficha do técnico, propostas, salvar/carregar, configurações, fim de temporada e demissão.
- Voltar e histórico de navegação.
- Tabelas com colunas escolhíveis, ordenação, filtros salvos, lista de observados e comparação de 2 a 3 jogadores.
- Carregamentos longos mostram progresso; listas vazias explicam o porquê; tutorial opcional e dicas de atributos.
- Cada tela mostra só dados de sistemas que já existem no marco (ver `milestones.md`).

**CAP-19** — Feed filtrável por clube, competição e tipo; ticker no rodapé; a prioridade se configura por tipo.

**CAP-20**
- No navegador, os saves ficam no armazenamento local, podem ser exportados e importados, o jogo pede armazenamento persistente e avisa quando o navegador pode apagar dados, sugerindo exportar.
- Compatibilidade entre versões: ver Constraints (NFR-4) no SPEC.md.

**CAP-36**
- Fixas do save: pack, seed, modo e seleção-alvo.
- Ajustáveis do save: VAR, nível de caos, o que interrompe o avanço e autosave.
- Globais: idioma, tema, velocidade da rodada ao vivo, nº de threads e pasta de saves (desktop). No navegador, ficam no armazenamento local.

## Dados

**CAP-21**
- O release roda o data-builder, aplica a lista de exclusão, valida e empacota o mesmo pack no instalador e no site.
- Escudo real quando disponível; senão, escudo gerado a partir das cores. Cores e padrão de uniforme vêm do pack.

**CAP-22** — Fontes e regras do build: ver `real-data.md`. Lacunas são completadas por geração determinística (seed fixa); casos ambíguos ficam fora do pack e são gerados. Patrocinadores e árbitros são sempre fictícios. Cobertura: ~160 clubes nacionais + demais clubes dos estaduais.

**CAP-23** — O pedido de remoção é documentado no README e num issue template.

## Marcos 0.2–1.0.0

**CAP-24** — Curva de idade: sobe até ~27, estável até ~30, cai depois; a evolução é acelerada por minutos, nível da liga e estrutura. Aposentadoria a partir de ~33. Regens anuais proporcionais à base do clube.

**CAP-26** — Receitas: bilheteria, TV, premiação e vendas. Despesas: folha, manutenção e juros. Relatório mensal. A diretoria define o orçamento de transferências e o teto salarial a cada temporada.

**CAP-27** — Empréstimo com ou sem opção de compra; contratação de juniores de outros clubes com compensação de formação. Contratos de jogador com salário, duração, multa e bônus.

**CAP-28** — O empresário tem personalidade.

**CAP-30** — Exemplos de pedido: aumento, renovação, saída. Exemplo de promessa: titular em 5 jogos.

**CAP-31** — Capacidade e preço por setor e por competição; obras com custo e prazo; gramado que se desgasta; manutenção; exigências mínimas por competição; fator casa ligado ao público.

**CAP-32** — Cotas: master, material esportivo, secundárias e naming rights.

**CAP-34** — Cursos levam meses e têm custo. Prêmios: técnico do mês, do ano e revelação; Bola de Ouro; prêmio ao clube pelo artilheiro de cada competição; galeria de troféus.

**CAP-35** — Um pack editado gera novos saves.
