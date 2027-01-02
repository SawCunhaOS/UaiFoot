---
id: T009
status: backlog
milestone: E02
skills: create-ui, game-ui-ux
depends: T005, T007, T008
created: 2027-01-01
---
# T009 Telas da carreira

## Resultado
Quem joga passa a poder: cuidar do clube durante a semana, em uma tela onde o próprio elenco conta o que precisa de atenção.

## Pronto quando
- [ ] Dado o menu inicial, quando começo uma carreira, então em até 5 toques depois do nome estou na tela inicial do clube
- [ ] Dadas 1280x720 e 1920x1080, quando o passeio fotografa as telas da carreira, então nada fica cortado e não há erro no Console
- [ ] Dada a foto da tela inicial, quando comparo com `ui16-home.png`, então estão lá próximo jogo, jogadores com balão, decisões, tabela, última rodada e confiança, nas mesmas posições
- [ ] Dado um titular suspenso, quando abro o elenco, então ele está marcado, há uma troca sugerida e um toque a aceita

## Contexto
Documentos e decisões que valem aqui: `docs/design/art.md`, `docs/design/season.md` (Começar, Escalação e tática, Fim da temporada, Tela inicial da carreira), `docs/technical/season.md` e `plans/T009.md`. Maquete: `.skills-jogo/evidence/ui16-home.png`.

## Passos
1. Esperar T005 fechar: ela mexe em `App.cs`, `HomeView.cs` e nas folhas de estilo.
2. Seguir o plano. P1 compila assim que T007-P1 existir.

## Fora desta tarefa
Partida da carreira, jogo rápido e passeio automático (T010).

## Evidência
