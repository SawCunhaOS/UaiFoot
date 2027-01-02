---
id: T016
status: doing
milestone: E03
skills: art-pixel, art-ui-2d
depends: T004
created: 2027-01-01
---
# T016 Arte do vestiário e da tática

## Resultado
Quem joga passa a poder: reconhecer os jeitos, as personalidades e o foco pelo desenho, sem ler.

## Pronto quando
- [ ] Dadas as peças de "Arte pedida" em `tactics.md`, quando `python3 art/ui/check.py` roda, então todas existem no tamanho pedido e só usam a paleta
- [ ] Dados os 5 ícones de jeito em 16x16 e em cinza, quando uma pessoa os vê sem nome, então separa os cinco
- [ ] Dados os 7 ícones de personalidade em 12x12, quando aparecem em 1280x720, então se distinguem entre si
- [ ] Dada a cena do vestiário, quando o foco muda, então os objetos certos aparecem sem cobrir jogador

## Contexto
Documentos e decisões que valem aqui: `docs/design/tactics.md` (Arte pedida, Telas), `docs/design/art.md`. Saída em `Resources/UI16/extra/locker/`, mesma lista `extra16.json`.

## Passos
1. Pode começar já: não depende de código.
2. Entregar primeiro os ícones dos jeitos: T015 depende deles para o teste com gente.
3. Revisão por `game-art-reviewer`.

## Fora desta tarefa
Animação nova de jogador.

## Evidência
