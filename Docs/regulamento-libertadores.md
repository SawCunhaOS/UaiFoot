# Regulamento da Libertadores e da Sul-Americana (2026)

Levantamento da frente LB (17/12/2026) para as continentais da Conmebol do UaiFoot. Edição de referência: 2026, a mais recente com regulamento publicado e jogada.

## Copa Libertadores 2026

- **47 clubes** de 10 associações. Brasil: 7 vagas mais 1 (a do campeão da edição anterior). Argentina: 6 mais 1 (a do campeão da Sul-Americana). Bolívia, Chile, Colômbia, Equador, Paraguai, Peru, Uruguai e Venezuela: 4 cada.
- **1ª fase:** 6 clubes (a 4ª vaga de Bolívia, Equador, Paraguai, Peru, Uruguai e Venezuela), 3 confrontos em ida e volta. O pote 1 manda a volta.
- **2ª fase:** 16 clubes, 8 confrontos em ida e volta. Os 13 que entram aqui são as vagas 6 e 7 do Brasil, a 6 da Argentina, as vagas 3 e 4 do Chile e da Colômbia e a vaga 3 das outras 6 associações, além dos 3 vencedores da 1ª fase.
- **3ª fase:** os 8 vencedores, 4 confrontos em ida e volta. O de melhor ranking manda a volta. Os 4 vencedores vão aos grupos e os 4 perdedores à **fase de grupos da Sul-Americana**.
- **Preliminares:** empate no agregado vai direto aos pênaltis, sem prorrogação.
- **Fase de grupos:** 32 clubes em **8 grupos de 4**, turno e returno (6 rodadas). Entram 28 direto: o campeão da Libertadores, o da Sul-Americana, as vagas 1 a 5 do Brasil e da Argentina (o campeão da Copa do Brasil é o Brasil 1) e as vagas 1 e 2 das outras 8. Os outros 4 vêm da 3ª fase.
- **Sorteio dos grupos:** 4 potes de 8 pelo ranking de clubes da Conmebol, um clube de cada pote por grupo. O campeão da edição anterior fica no A1 e os 4 da 3ª fase vão ao pote 4. Dois clubes da mesma associação não caem no mesmo grupo, exceto os 4 vindos da 3ª fase.
- **Desempate nos grupos (art. 2.4.2):** pontos; pontos, saldo e gols no confronto direto; saldo geral; gols marcados; menos cartões vermelhos; menos amarelos; sorteio. O gol fora e a posição no ranking da Conmebol deixaram de ser critério.
- **Classificação:** o 1º e o 2º de cada grupo vão às oitavas. O **3º vai aos playoffs da Sul-Americana**. O 4º está eliminado.
- **Oitavas:** 8 confrontos em ida e volta, o 1º de grupo (pote 1) contra um 2º (pote 2), por sorteio. O 1º manda a volta. Podem se cruzar clubes do mesmo país ou do mesmo grupo.
- **Quartas e semifinal:** ida e volta, com a volta na casa do de melhor campanha.
- **Mata-mata:** sem gol fora de casa (abolido pela Conmebol em 2022). Empate no agregado vai direto aos pênaltis.
- **Final:** **jogo único em sede definida antes**: Estádio Centenário, Montevidéu, 28/11/2026. Empate tem prorrogação e depois pênaltis.

## Copa Sul-Americana 2026 (o que se liga à Libertadores)

- **44 clubes:** 6 do Brasil, 6 da Argentina e 4 de cada uma das outras.
- **1ª fase:** 32 clubes das 8 associações sem Brasil e Argentina, em jogo único entre clubes da mesma associação. Os 16 vencedores avançam.
- **Fase de grupos:** 32 clubes em **8 grupos de 4**, turno e returno. São os 16 da 1ª fase, os 12 do Brasil e da Argentina e os **4 perdedores da 3ª fase da Libertadores** (pote 4). Não há dois da mesma associação no grupo.
- **Classificação:** o 1º vai às oitavas e o 2º aos **playoffs**.
- **Playoffs:** os 8 2ºs da Sul-Americana (seeds 9 a 16) contra os **8 3ºs dos grupos da Libertadores** (seeds 17 a 24), com cruzamento fixo (9 × 24...). Ida e volta, e o 2º da Sul-Americana manda a volta.
- **Oitavas:** o 1º de grupo contra o vencedor do playoff, com a volta na casa do 1º.
- **Quartas e semifinal:** em ida e volta. Empate no agregado vai aos pênaltis.
- **Final:** jogo único em sede definida antes (Barranquilla, 21/11/2026), com prorrogação e pênaltis.

## Como o UaiFoot aplica

- **`data/sample`** (`crates/data-builder/src/build.rs`):
  - A Libertadores tem 1ª fase (6 estrangeiros), 2ª fase (Brasil 6 e 7, 11 estrangeiros e os 3 vencedores) e 3ª fase (8), todas em ida e volta.
  - Os grupos têm Brasil 1 a 5 (o campeão da Copa do Brasil e os 4 primeiros do Brasileiro), 23 estrangeiros e os 4 da 3ª fase, em 8 grupos de 4.
  - O mata-mata tem oitavas (1º × 2º, o 1º manda a volta), quartas, semifinal e final única em sede neutra.
  - A Sul-Americana tem 6 brasileiros, 22 estrangeiros e os 4 perdedores da 3ª fase. Depois vêm os playoffs (2ºs × 3ºs da Libertadores), as oitavas, as quartas, a semifinal e a final única em sede neutra.
- **Packs do Brasfoot e dos dados reais** (`copa_conmebol`): a base só traz as posições de cada liga, não as vagas por país, então não há fases preliminares. São 32 clubes das posições 1 a 4 (Libertadores) e 5 a 8 (Sul-Americana) das ligas de elite, em 8 grupos de 4, com o mesmo mata-mata e os mesmos playoffs. A sede da final é o maior estádio da Conmebol no pack.
- **Sempre 8 grupos:** quando as ligas do pack não enchem os 32 lugares (só o Brasil ativo, ou o pack dos dados reais), os outros países da Conmebol completam a copa. Primeiro entram os clubes reais da base (`so_continental`) e depois os gerados. A copa nunca encolhe.
- **Sorteio** (`potes_continentais` e `grupos_dos_potes` em `crates/core/src/competitions/groups.rs`): 4 potes pelo ranking internacional de clubes (`coeficiente_de_clubes`; sem pontos, vale a ordem de entrada), com os da fase anterior no último. Nenhum grupo tem dois do mesmo país, exceto os vindos da fase anterior.
- **Desempate dos grupos:** `desempates_conmebol`.

**Fora do modelo:**

- As vagas dos campeões da Libertadores e da Sul-Americana do ano anterior. O motor não tem entrada por título de outra temporada; essas vagas ficam com as ligas e os gerados.
- A 1ª fase da Sul-Americana.
- A prorrogação nas finais: o empate vai direto aos pênaltis, como em todo mata-mata do motor.

## Fontes

- [2026 Copa Libertadores (Wikipedia)](https://en.wikipedia.org/wiki/2026_Copa_Libertadores): vagas, fases e sorteio.
- [2026 Copa Libertadores group stage](https://en.wikipedia.org/wiki/2026_Copa_Libertadores_group_stage): desempates (art. 2.4.2) e potes.
- [2026 Copa Libertadores final stages](https://en.wikipedia.org/wiki/2026_Copa_Libertadores_final_stages): oitavas a final.
- [2026 Copa Sudamericana (Wikipedia)](https://en.wikipedia.org/wiki/2026_Copa_Sudamericana): vagas, 1ª fase e grupos.
- [2026 Copa Sudamericana final stages](https://en.wikipedia.org/wiki/2026_Copa_Sudamericana_final_stages): playoffs com os 3ºs da Libertadores e mando.
