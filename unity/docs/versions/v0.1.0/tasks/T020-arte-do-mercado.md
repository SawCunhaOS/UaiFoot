---
id: T020
status: doing
milestone: E04
skills: art-pixel, art-ui-2d
depends: T004
created: 2027-01-01
---
# T020 Arte do mercado

## Resultado
Quem joga passa a poder: sentir a negociação e a despedida pelo desenho.

## Pronto quando
- [ ] Dadas as peças de "Arte pedida" em `market.md`, quando `python3 art/ui/check.py` roda, então todas existem no tamanho pedido e só usam a paleta
- [ ] Dado o representante em 3 expressões, quando aparece na mesa, então o humor se lê sem texto, em cinza também
- [ ] Dada a pasta atravessando a mesa, quando toca a 12 quadros por segundo, então dura 0,5 s e para no lugar
- [ ] Dada a chegada do reforço, quando recebe as cores de qualquer clube, então a camisa muda e o resto não

## Contexto
Documentos e decisões que valem aqui: `docs/design/market.md` (Arte pedida, Telas), `docs/design/art.md`. Saída em `Resources/UI16/extra/market/`, mesma lista `extra16.json`.

## Passos
1. Pode começar já: não depende de código.
2. Revisão por `game-art-reviewer`.

## Fora desta tarefa
Retrato único para cada jogador.

## Evidência
