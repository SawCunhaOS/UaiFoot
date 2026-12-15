# UaiFoot — O que falta fazer

Atualizado em 15/12/2026. Este arquivo compara o estado atual com os PRDs, os SPINEs (AD-1..AD-29) e o protótipo `Docs/prototipo-final-uaifoot.html`.

> O `_bmad-output/implementation-artifacts/sprint-status.yaml` está desatualizado: 10.1, 10.2 e 20.2 já foram feitas no motor, mas ainda aparecem como `ready-for-dev`. Ajuste-o antes de usar como fonte.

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
- **Arquitetura.** O AD-29 registra o host Bevy, e o AD-28 e o AD-27 estão anotados como substituídos em parte.

---

## 1. UI (host Bevy em `game/`): paridade com o protótipo e o PRD

Prioridade: **P1** bloqueia uma jornada do PRD, **P2** falta em relação ao protótipo, **P3** é acabamento.

### Navegação e telas que faltam

| Pri | Item | Ref. | Observação |
|---|---|---|---|
| P1 | Busca global Ctrl+K (jogadores, clubes, técnicos, competições) | FR-18, story 8-8 | A busca paginada já existe no engine (AD-5); falta a sobreposição e a navegação até o resultado. |
| P1 | Tela **Clubes** e ficha do clube | FR-18, story 8-4 | Item da barra lateral do protótipo; ainda não existe. |
| P1 | Tela **Saves**: vários slots, carregar, excluir, exportar e importar | FR-20, stories 16-1, 16-2 | Hoje há um único arquivo de save e nenhuma tela. |
| P2 | Nome clicável em todo lugar: reservas da Tática, escalações, pós-jogo, Técnicos, Seleção | FR-18 | Hoje só Elenco e Artilharia abrem a ficha. |
| P2 | Ficha de técnico e de competição a partir de qualquer menção | FR-18 | Regra dos 2 cliques (story 8-10). |
| P3 | Botão "Voltar" e histórico de navegação | protótipo | |

### Novo jogo (assistente)

| Pri | Item | Ref. |
|---|---|---|
| P1 | Assistente em etapas, como no protótipo: técnico, atributos, escolha do clube, resumo | FR-1, FR-2 |
| P1 | Idade, licença, estilo e nacionalidade escolhidos pelo jogador | FR-1 |
| P2 | Dificuldade (presets) e países ativos no assistente | AD-24, AD-19, stories 20-3, 18-1 |

Hoje idade, licença e estilo são fixos em `game/src/career.rs` (`new_with`).

### Partida ao vivo e pós-jogo

| Pri | Item | Ref. |
|---|---|---|
| P1 | Pós-jogo com **notas por jogador** e o cálculo explicado | FR-14, story 7-9 |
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
| P1 | Opções fixas do PRD: VAR por competição, nível de caos, interrupções e prioridade por tipo de evento | FR-36 (`OpcaoAjustavel` já existe no core) |
| P2 | Tema, tamanho de fonte, redução de movimento | FR-36, NFR-5 |
| P3 | Idioma (pt-BR, en, es), com o catálogo de textos portado do `app/ui/src/i18n` | AD-26, story 21-4 |

### Adaptação à janela (FR-50, NFR-6)

Já funciona: a UI muda de escala e de arranjo no momento em que a janela muda, sem reiniciar e sem pausar, inclusive na partida ao vivo. Verificado com o passo `r:LxA` do roteiro de teste (1900×1000 → 1000×620 → 1400×1000) em Calendário, Elenco, pré-jogo e ao vivo.

| Pri | Item |
|---|---|
| P1 | Rodar o teste de aceitação do FR-50 em **todas** as telas (Início, Caixa, Tática, Partidas, Competições, Técnicos, Seleção, Carreira, Configurações, propostas, pós-jogo, fim de temporada). |
| P1 | Arranjo para janelas abaixo de 960×600 e para celular (360×640): barra de navegação inferior, tabelas como cartões. Hoje a janela não encolhe abaixo de 960×600. |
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

---

## 3. Dados e release

- 9.x: levantamento dos dados reais, `data-builder fetch/build`, escudos reais com fallback, lista de exclusão, pipeline de release (AD-12, AD-18).
- Nomes de competição no pack real: confirmar acentos ("Série D" e outros). O pack de exemplo já foi corrigido.

---

## 4. Decisões em aberto

- **Alvo web e celular com Bevy** (AD-29, "Aberto"): wasm do Bevy ou manter o `uaifoot-web` só para o motor? O PRD (FR-17) pede web e celular.
- **Protocolo `GameClient` (AD-5):** com o fim do `app/`, decidir se ele continua como contrato (para web) ou é aposentado.

## 5. Limpeza final

- Remover `app/` (React/Tauri) inteiro **depois** que a paridade acima estiver concluída e o usuário confirmar.
- Retirar do AD-28 e do AD-27 as regras suspensas e atualizar a tabela "Capability → Architecture Map" do SPINE.
- Atualizar o `sprint-status.yaml` com o que já foi entregue.
