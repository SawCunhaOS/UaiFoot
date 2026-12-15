# UaiFoot — O que falta fazer

Atualizado em 15/12/2026. Este arquivo compara o estado atual com os PRDs, os SPINEs (AD-1..AD-29) e o protótipo `Docs/prototipo-final-uaifoot.html`.

> O `sprint-status.yaml` foi atualizado em 15/12/2026 (7.9, 8.4, 8.8, 10.1, 10.2, 16.1, 16.2 e 20.2 como `done`).

## Já feito nesta rodada (referência)

- **Portões e CI.** O `game/` passa limpo no clippy e tem job próprio no CI, em Linux e Windows.
- **Correções:**
  - atributos de 1 a 20;
  - aviso quando o autosave falha;
  - nomes de traços (por exemplo, "Pegador de pênalti");
  - número de camisa para todos;
  - confirmação antes de assinar com um clube;
  - acentos no pack de exemplo.
- **Responsividade.** Tudo cabe a partir de 960×600, com barra lateral compacta e escala automática da UI.
- **Partes do protótipo:**
  - Feed do mundo e rodapé de notícias;
  - "+1 dia" e o painel `?` de atalhos;
  - Calendário em grade;
  - abas em Competições, zona em texto e artilharia;
  - funções-chave na Tática;
  - abas na Caixa de entrada;
  - ficha do jogador.
- **Segunda rodada (15/12/2026):**
  - Configurações com VAR por competição (uma linha por nome), nível de caos, autosave e prioridade por tipo de evento (Interrompe, Feed, Silencioso); a view `SaveOptionsView` passou a expor `prioridades` (FR-36).
  - Pós-jogo com o extrato da nota de cada jogador (clique na nota), selos de craque do jogo e seleção da rodada, e a classificação da competição já com o resultado (FR-14, story 7-9).
  - Novo jogo em 4 etapas (mundo e seed, ficha, opções, resumo), com idade, nacionalidade (seleções do pack), estado natal, licença, estilo e reputação prevista pelo motor (`novo_jogo::pack_nations`, `novo_jogo::preview_ficha`) (FR-1, FR-2).
  - Tela **Saves** (V, e "Carregar jogo" no título): vários slots, carregar, exportar e importar pela pasta `troca/` (validação de tamanho, hash e versão antes de copiar; nome que colide é renomeado), excluir com confirmação, e cópia `.bak` do último save bom aberta sozinha se o principal estragar (FR-20, stories 16-1, 16-2).
  - Tela **Clubes** (B) por divisão e **ficha do clube** (fatos, competições, últimos jogos, elenco clicável), com `views::clubs` no motor (story 8-4).
  - Busca global **Ctrl+K** sobre qualquer tela: jogadores, clubes, técnicos e competições, sem acento nem caixa (`views::search_view`, story 8-8).
  - Importador do Brasfoot (story 17.3): I3 (`.cfg`, `.ces` e `.ban` com erro entram no relatório), I4 (aviso para `vid` diferente de 185 e elenco sem 1 goleiro e 11 de linha), I6 (`hash` 1–10 é faixa de potencial; 0 é desconhecido) e I7 (`tid` vira id estável `bf<tid>`).
  - Nomes clicáveis nas reservas da Tática, escalações do pré-jogo e clubes da tela Partidas.
- **Arquitetura.** O AD-29 registra o host Bevy, e o AD-28 e o AD-27 estão anotados como substituídos em parte.

---

## 1. UI (host Bevy em `game/`): paridade com o protótipo e o PRD

Prioridade: **P1** bloqueia uma jornada do PRD, **P2** falta em relação ao protótipo, **P3** é acabamento.

### Navegação e telas que faltam

| Pri | Item | Ref. | Observação |
|---|---|---|---|
| P2 | Nome clicável em todo lugar: faltam Técnicos e Seleção (sem ficha de técnico), gols do pós-jogo e tabelas de classificação (clube). Já abrem ficha: Elenco, Artilharia, reservas da Tática, escalações do pré-jogo, notas do pós-jogo, ficha do clube, busca; clubes em Partidas e na ficha do clube abrem a ficha do clube. | FR-18 | |
| P2 | Ficha de técnico e de competição a partir de qualquer menção | FR-18 | Regra dos 2 cliques (story 8-10). Na busca, técnico abre o ranking e competição abre a aba dela em Competições (só as do seu clube). |
| P2 | "Observar" jogador na ficha do clube | story 8-4 | Falta o comando no core (`AlternarObservado` não existe). |
| P3 | Botão "Voltar" e histórico de navegação | protótipo | |

### Novo jogo (assistente)

| Pri | Item | Ref. |
|---|---|---|
| P2 | Dificuldade (presets) e países ativos no assistente | AD-24, AD-19, stories 20-3, 18-1 |

O modo livre (escolher qualquer clube, sem propostas) ainda não está no assistente; o motor já aceita `ModoJogo::Livre`.

### Avançar no tempo

| Pri | Item | Ref. |
|---|---|---|
| P2 | Ao avançar ("+1 dia" ou o avanço contínuo), abrir um modal "Avançando…" que mostra, dia a dia, o resumo do que está acontecendo: resultados, notícias do feed, lesões, propostas, itens novos na Caixa. O modal fecha sozinho quando o avanço para (partida do usuário, item que interrompe, fim de temporada) e leva à tela **Início**. Deve respeitar a prioridade por tipo de evento (Interrompe, Feed, Silencioso) das Configurações e ter botão para parar. | FR-19, FR-36 |

### Partida ao vivo e pós-jogo

| Pri | Item | Ref. |
|---|---|---|
| P2 | Discos posicionados pela **formação e postura escolhidas**, não por um molde genérico de setor | FR-49, AD-27 |
| P2 | Gol: pausa de 3 s com confete (pulável em "Pular") | FR-49, AD-27 |
| P2 | Amarelo indicado no disco; banners para os eventos relevantes | FR-49, AD-27 |
| P3 | Escudos com iniciais repetidas (dois clubes "GL"): diferenciar por cor ou por terceira letra | protótipo |

### Tática

| Pri | Item | Ref. |
|---|---|---|
| P2 | Função por jogador (`TacticChangeDto::Funcao`) e instruções individuais: postura e marcação de um adversário (`Instrucoes`) | FR-16 |
| P2 | Ordem completa dos pênaltis (hoje só o 1º batedor é escolhido) | FR-16 |
| P2 | Trocar titular e reserva pela UI (clicar num e depois no outro) | FR-16 |
| P3 | Exportar e importar táticas | AD-26, story 21-3 |

### Tabelas e listas

| Pri | Item | Ref. |
|---|---|---|
| P2 | Ordenar e filtrar colunas (Elenco, Competições, listas longas) | FR-18, story 8-1 |
| P2 | Comparar jogadores | story 21-1 |
| P2 | Competições: grupos, chaves de mata-mata e seleção da rodada | story 8-3 |
| P3 | Competições de que o clube não participa, a partir do seletor | protótipo |

### Configurações

| Pri | Item | Ref. |
|---|---|---|
| P2 | Tema, tamanho de fonte, redução de movimento | FR-36, NFR-5 |
| P3 | Idioma (pt-BR, en, es), com o catálogo de textos portado do `app/ui/src/i18n` | AD-26, story 21-4 |

### Adaptação à janela (FR-50, NFR-6)

Já funciona: a UI muda de escala e de arranjo no momento em que a janela muda, sem reiniciar e sem pausar, inclusive na partida ao vivo. Verificado com o passo `r:LxA` do roteiro de teste (1900×1000 → 1000×620 → 1400×1000) em Calendário, Elenco, pré-jogo e ao vivo.

| Pri | Item |
|---|---|
| P1 | Teste do FR-50 nas telas que faltam: propostas, pós-jogo e fim de temporada. As 13 telas da barra lateral (Início, Caixa, Calendário, Elenco, Tática, Partidas, Clubes, Competições, Técnicos, Seleção, Carreira, Configurações, Saves) foram conferidas em 1000×620 e 1900×1000 com `r:LxA` em 15/12/2026; o espaçamento da barra lateral foi reduzido para "Salvar e sair" caber. |
| P1 | Arranjo para janelas abaixo de 960×600 e para celular (360×640): barra de navegação inferior, tabelas como cartões. Hoje a janela não encolhe abaixo de 960×600. Desbloqueado: roda no build web (seção 4.0). |
| P2 | Troca de monitor com escala diferente: o código usa largura lógica e deve se adaptar, mas não foi testado com dois monitores reais. |
| P2 | Ao vivo compacto: acesso à classificação ao vivo, e narração sem a última linha cortada pela borda do cartão. |

### Acessibilidade (NFR-5)

- Conferir se nenhuma informação depende só da cor. Competições já foram corrigidas; ainda faltam o calendário, o estado do jogador e a confiança.
- Navegação completa só pelo teclado (foco visível em botões e listas).

---

## 2. Motor (`crates/`): épicos ainda não implementados

Esses épicos precisam do core antes da UI. Enquanto isso, as telas correspondentes (Contratações, Meu Clube, Treinos & Base) estão **escondidas** da barra lateral.

| Épico | Conteúdo | Telas que libera |
|---|---|---|
| 10.3–10.9 | lesões por condição, treinos, base sub-21, amistosos, finanças do clube, orçamento da diretoria | Treinos & Base, Finanças |
| 11.x | contratos de jogador, janelas, propostas, negociação, IA de mercado, rumores, satisfação | **Contratações** |
| 12.x | setores do estádio, ingressos, obras, gramado, patrocínio | **Meu Clube** |
| 13.x | Libertadores, Sul-Americana, Recopa, Mundial, calendário sem conflito | Competições continentais |
| 14.x | evolução do técnico, cursos de licença, prêmios, histórico por décadas | Carreira |
| 15.x | editor de pack, migração de saves | Editor |
| 17.x | assets PNG no pack, patches, importadores do Brasfoot | — |
| 18.x / 19.x | países ativos, mercado internacional, leilão, peneiras | — |
| 20.1, 20.3, 20.4 | continentais de outras confederações, presets de dificuldade, rivalidades | — |
| 21.2 | recordes históricos | — |

### Campeonatos: 1.0 e PRD v1.1.0

Hoje só são disputados os campeonatos estaduais, as Séries A a D, a Copa do Brasil, as copas regionais (Nordeste, Verde, Sul-Sudeste), a Supercopa Rei e os torneios de seleções (Copa do Mundo, Eliminatórias e torneios continentais).

| Item | PRD | Estado |
|---|---|---|
| Libertadores, Sul-Americana, Recopa, Mundial de Clubes | 1.0, épico 13 | **Falta.** A Libertadores existe só como rótulo de zona e regra de vaga (`rules/competition.rs`); nenhuma partida é jogada. |
| Países ativos no Novo jogo, virada de temporada por país | FR-37, stories 18-1, 18-2 | **Falta.** O mundo não guarda quais países estão ativos. |
| Carreira e mercado entre países | FR-38, story 18-3 | **Falta.** Depende do épico 11. |
| Champions, Europa League e outras continentais | FR-41, story 20-1 | **Falta.** |
| Tabela ao vivo | FR-42, story 20-2 | **Feita**: aparece na tela ao vivo em janela larga. Na janela compacta dá lugar às estatísticas; falta um acesso a ela nesse arranjo. |
| Leilão, peneiras | stories 19-1, 19-2 | **Falta.** |
| Dificuldade, rivalidades, recordes | stories 20-3, 20-4, 21-2 | **Falta.** |
| Pack com ligas estrangeiras | 17-3, 18-x | **Falta.** O pack de exemplo só gera clubes brasileiros; o importador do Brasfoot está em andamento. |

Ordem que o PRD implica: épico 13 → épico 11 → épico 18 → épicos 19 e 20.

Caminho levantado para o épico 13 (não iniciado): gerar os clubes sul-americanos no core, no mesmo ponto e com o mesmo padrão de `generate_foreign_based_players` (chamado em `uaifoot_pack::instantiate_sim_state`, stream `SystemTag::GeracaoInicial`); criar em `uaifoot_rules::EntrySource` uma fonte para `world.vagas_continentais` (grupos, prévia, Sul-Americana) e outra para os estrangeiros sorteados na virada; declarar Libertadores, Sul-Americana e Recopa no pack com as fases `Groups` e mata-mata já existentes. Exige subir o `FORMAT_VERSION` do save e regenerar o dourado.

---

## 3. Dados e release

- 9.x: levantamento dos dados reais, `data-builder fetch/build`, escudos reais com fallback, lista de exclusão, pipeline de release (AD-12, AD-18).
- Nomes de competição no pack real: confirmar acentos ("Série D" e outros). O pack de exemplo já foi corrigido.

---

## 4. Decisões em aberto

- ~~Alvo web e celular~~ e ~~protocolo `GameClient`~~: **decididos em 15/12/2026** (AD-29). Web = Bevy em wasm no GitHub Pages; celular só pelo navegador (PWA); saves no IndexedDB com exportar e importar; `uaifoot-web` e `GameClient` aposentados com o `app/`. Itens em "Web e celular" abaixo.

- **Vários técnicos humanos no mesmo save** (revezamento local, como no Brasfoot): incluir como requisito futuro ou registrar como não objetivo no PRD? O PRD só exclui multiplayer online.

## 4.0 Web e celular (AD-29)

| Pri | Item |
|---|---|
| P1 | Build wasm do `game/` (`wasm32-unknown-unknown` + `wasm-bindgen`), rodando no navegador com WebGL2 |
| P1 | Interface de armazenamento por alvo: arquivos no desktop, IndexedDB na web. Hoje usam `std::fs` direto: `crates/engine/src/lib.rs`, `novo_jogo.rs`, `views/inbox.rs` e `game/src/career.rs` |
| P1 | Job de CI que gera o build web e publica no GitHub Pages, com um pack redistribuível embutido (nunca um pack vindo do Brasfoot) |
| P1 | Arranjo para 360×640 (já listado na seção 1), agora desbloqueado |
| P2 | PWA: manifest e service worker para instalar na tela inicial e abrir sem rede |
| P2 | Tamanho do download: `wasm-opt`, compressão e carregamento do pack sob demanda |
| P3 | Remover `crates/web` e o `GameClient` junto com o `app/` (seção 5) |

## 4.1 Vindo da comparação com o Brasfoot (`Docs/comparacao-referencias.md`)

Já registrado no planejamento em 15/12/2026:
- PRD v1.1.0: corrigido o número "224 países e 8.396 clubes" e criados os FR-51 a FR-56.
- `epics.md`: critérios da 17.2 (hash da base, cadeia de patches, relatório de cobertura) e da 17.3 (formatos completos de `.cfg`/`.ces`, `vid`, `tid`, `hash`, força por divisão e país, todos os erros no resumo); 17.4 reescrita.

Falta criar stories e implementar:

| Pri | Item | Ref. | Encaixe |
|---|---|---|---|
| P1 | Importador de base: falta I1/I2 (mapear os 23 campos do `.cfg` e o `.ces` para `CompetitionDef`) e I5 (força pelos insumos divisão e força do país). I3, I4, I6 e I7 feitos. | story 17.3 | épico 17 |
| P2 | Competições opcionais por save no Novo jogo | FR-51 | com a story 18.1 |
| P2 | Empréstimo bancário | FR-52 | com a story 10.8 |
| P2 | Candidatar-se a vagas abertas | FR-53 | épico 14 |
| P2 | Histórico de confrontos no pré-jogo e ranking de assistências | FR-54 | UI + story 8.3 |
| P3 | Áudio mínimo com volume e opção de desligar | FR-55 | Configurações |
| P3 | Treino delegado ao auxiliar e renovação automática de contratos | FR-56 | épicos 10 e 11 |
| P1 | Campo 2D fiel à escalação: discos pela formação e postura da Tática, lance no lugar coerente com a função (lateral não chuta do centro da área), passes por setores vizinhos até o autor, regras visíveis | FR-64, FR-49 | `game/src/pitch.rs` (+ assistência no evento de gol, opcional, no `core`) |
| P2 | Patrimônio do técnico: salário e bônus creditados por mês; pagam cursos de licença (sempre o técnico), taxa anual da licença enquanto empregado e multa rescisória | FR-57 | épico 14 |
| P2 | Ranking de seleções (potes dos sorteios) | FR-59 | épico 5 |
| P3 | Pênalti interativo na disputa ao vivo | FR-58 | UI ao vivo |
| P3 | Torneio amistoso criado pelo usuário | FR-60 | story 10.6 |
| P3 | Multar jogador | FR-61 | épicos 10 e 11 (FR-26, FR-30) |
| P3 | Aposentar jogador com sucessor | FR-62 | story 10.2 |
| P3 | Status de estrela | FR-63 | épico 11 (FR-30) |

Story 17.4 (save do Brasfoot) passou a experimental, depois do 1.0.0 (decisão de 15/12/2026).

## 5. Refinamento final de UI/UX (depois de tudo pronto)

Objetivo: o melhor fluxo de uso, com cada clique levando direto à ação esperada, e uma interface moderna. Feito com as skills `game-ui-ux` e `ui-ux-pro-max`, com screenshots do roteiro de teste em 1900×1000, 1000×620 e 360×640.

1. **Mapa de fluxos e cliques.** Levantar as jornadas do PRD (UJ-1 a UJ-5) e as tarefas do dia a dia (avançar, escalar, substituir, responder a Caixa, contratar, renovar, ver tabela) e contar os cliques de cada uma. Registrar o caminho atual e o ideal.
2. **Cada clique, uma ação previsível.**
   - Todo elemento clicável mostra o que faz (estado de hover, cursor, rótulo ou dica) e dá retorno visível na hora (toast, mudança de estado, animação curta).
   - Nada clicável que não faz nada; nada que parece texto e é clicável sem indicação.
   - Ações destrutivas ou caras pedem confirmação; o resto não.
   - Atalho de teclado para toda ação frequente, listado no `?`.
3. **Encurtar os caminhos.** Meta: tarefa frequente em até 2 cliques a partir do Início (regra da story 8-10). Ações em contexto (agir na própria linha da tabela, na ficha, na Caixa) em vez de navegar até outra tela; menos modais em sequência.
4. **Modernização visual.** Hierarquia clara, espaçamento e tipografia consistentes, cores e contraste (NFR-5), estados vazios e de carregamento, transições suaves com redução de movimento, componentes padronizados entre telas.
5. **Validação.** Repetir a contagem de cliques do item 1 depois das mudanças e comparar; screenshots antes e depois de cada tela.

## 6. Limpeza final

- Remover `app/` (React/Tauri) inteiro **depois** que a paridade acima estiver concluída e o usuário confirmar.
- Retirar do AD-28 e do AD-27 as regras suspensas e atualizar a tabela "Capability → Architecture Map" do SPINE.
- Atualizar o `sprint-status.yaml` com o que já foi entregue.

## 7. Importar a base do Brasfoot e montar o patch (depois de tudo pronto)

Uso pessoal e local: nada daqui entra no repositório nem no GitHub Pages.

1. **Importar a base** de `~/Downloads/Brasfoot/AP` com `data-builder brasfoot`, gerando os packs fora do repositório (por exemplo, em `~/Downloads/Brasfoot/uaipacks/`): um só com o Brasil e outro com todos os países. Conferir o resumo da importação (arquivos ignorados, avisos, competições em formato simplificado).
2. **Validar jogando:** criar um jogo novo com cada pack e simular pelo menos 2 temporadas (`uaifoot new` e `uaifoot sim`). Conferir estaduais, Séries, copas, continentais, o calendário a cada 2 dias nas ligas grandes e a força por país e divisão.
3. **Montar o patch** com `data-builder patch` sobre o pack importado (transferências e ajustes da temporada), verificando o hash da base, a aplicação em cadeia e o `report.json`.
4. **Atualizador da comunidade:** `Brasfoot-Mega-Patch-2026.6.40-linux-x64` só depois de ler o que ele faz (binário de terceiros que busca dados no 365Scores). Os dados dele são só para uso local.
5. Registrar em `Docs/importador-brasfoot-testes.md` o resultado e o que precisou ser ajustado no importador.
