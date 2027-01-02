---
id: T008
status: backlog
milestone: E02
skills: save-systems, gd-balancing
depends: T007
created: 2027-01-01
---
# T008 Decisões, save e equilíbrio

## Resultado
Quem joga passa a poder: responder aos problemas da semana, fechar o jogo sem perder nada e jogar com números já medidos.

## Pronto quando
- [ ] Dada uma temporada, quando os dias passam, então chegam de 28 a 42 decisões, nunca em dia de jogo nem mais de 3 abertas
- [ ] Dado um save de qualquer dia da temporada, quando abro e continuo, então o fim da temporada tem os mesmos bytes de quem nunca fechou
- [ ] Dado um `.sav` cortado, com um byte trocado ou de formato mais novo, quando abro, então o jogo usa o `.bak` ou diz o motivo, e não apaga nada
- [ ] Dadas 200 temporadas da Série C, quando rodo a ferramenta de equilíbrio, então todas as medidas de `season.md` saem `OK`

## Contexto
Documentos e decisões que valem aqui: `docs/design/inbox-events.md`, `docs/design/season.md` (Semana, Faixas de equilíbrio), `docs/technical/season.md` (Save, Ferramenta de equilíbrio) e `plans/T008.md`. Fica em uma tarefa só porque os três pacotes são pequenos e independentes, e cada um tem o seu teste.

## Passos
1. `game-story-editor` lê `inbox-events.md` antes de P1 copiar os textos.
2. Seguir o plano.

## Fora desta tarefa
Telas da caixa de entrada e dos espaços de save (T009).

## Evidência
