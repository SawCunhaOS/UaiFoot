---
id: T031
status: backlog
milestone: E07
skills: art-pixel, art-ui-2d
depends: T004
created: 2027-01-02
---
# T031 Arte extra da carreira longa

## Resultado
Quem joga passa a poder: reconhecer de longe uma lembrança, um recorde e a noite do título.

## Pronto quando
- [ ] Dadas as quatro peças de "Arte" em `docs/design/career.md`, quando `python3 art/ui/check.py` roda, então existem no tamanho pedido e só usam a paleta
- [ ] Dado `career/bia-notebook` em 16x16, quando aparece ao lado do texto, então se lê como caderno, em cinza também
- [ ] Dada `paper/photo-continent`, quando recebe as cores de qualquer clube, então a camisa muda e o resto não

## Contexto
Documentos e decisões que valem aqui: `docs/design/career.md` (Arte), `docs/design/art.md`. Saída em `Resources/UI16/stage2/`, e a foto do jornal em `extra/paper/`. Nenhuma trava T030: cada uma tem substituta.

## Passos
1. `career/bia-notebook` primeiro: é a que mais aparece.
2. `paper/photo-continent`, com camisa pintável.
3. `empty/records` e `empty/legends`.
4. Revisão por `game-art-reviewer`.

## Fora desta tarefa
Medalha do Condor e escudo próprio para cada clube de fora.

## Evidência
