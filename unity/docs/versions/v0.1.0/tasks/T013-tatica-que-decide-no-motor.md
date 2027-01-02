---
id: T013
status: doing
milestone: E03
skills: gd-balancing, code-tests-unity
depends: T010, T011, T012
created: 2027-01-01
---
# T013 Tática que decide no motor

## Resultado
Quem joga passa a poder: ganhar ou perder pontos pela postura e pelo jeito de jogar, e não só pela força do time.

## Pronto quando
- [ ] Dados times iguais, quando um usa o jeito certo e depois o errado, então a diferença fica entre 0,20 e 0,40 ponto por jogo em 10.000 partidas
- [ ] Dadas as situações da matriz, quando a ferramenta roda, então cada postura é a melhor em pelo menos uma
- [ ] Dado o motor sem `tactics.json`, quando os gabaritos rodam, então nada muda

## Contexto
Documentos e decisões que valem aqui: `docs/design/tactics.md` (O problema, A solução, Como medir), `docs/technical/tactics.md` e `plans/T013.md`.

## Passos
1. Esperar T011 e T012 entrarem: P1 mexe em `App.cs`, `SaveCodec.cs` e `SeasonTypes.cs`.
2. P1 sozinho. Depois P2 e P3 junto com T014-P1 e T014-P2.

## Fora desta tarefa
Foco, promessas, relatório e telas.

## Evidência
