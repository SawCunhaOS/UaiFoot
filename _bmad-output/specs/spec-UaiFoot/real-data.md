# Dados reais do pack

Procedimento detalhado de extração: `Docs/Prancheta — Como extrair os dados abertos.md`. Pipeline técnico (fases, `exclusoes.ron`, `.uaipack`): AD-8 e AD-12 do spine.

## Decisão e risco

- Decisão do usuário (2026-11-29): distribuir o pack real completo (nomes, escudos, técnicos e jogadores), aceitando o risco.
- Risco: marcas (escudos e nomes de clubes), direito de imagem (nomes de atletas) e termos de uso do Transfermarkt podem gerar pedidos de remoção.
- Mitigação: lista de exclusão (CAP-23), nenhuma foto de jogador, fonte registrada em cada dado, projeto sem fins lucrativos.

## Fontes

| Fonte | Licença / observação |
| --- | --- |
| Wikidata | CC0. Endpoint com `User-Agent` identificado, lotes de 30, respeitar `Retry-After`. Filtrar vínculos antigos (sem data de saída). |
| openfootball/south-america | CC0 |
| transfermarkt-datasets | Arquivo CC0, mas com dados raspados sujeitos aos termos do Transfermarkt |
| Escudos | Fonte a definir (questão em aberto) |
| Wikipédia, BID da CBF | **Proibidos** como fonte |

## Regras do build

- Build reproduzível: `fetch` (rede, com cache) separado de `build` (offline; mesmo cache ⇒ mesmo pack).
- Formato intermediário: CSV (`.csv.gz`). DuckDB foi rejeitado pelo custo de build.
- O casamento de jogadores entre fontes segue a ordem definida no doc de extração.

## Pendências de levantamento

- 8 consultas SPARQL não executadas.
- Rebaixados da Série A, campeão da Copa do Brasil e 12º clube da Copa Sul-Sudeste.
- Estaduais de AP, MT, MS e RN.
- Pontuação dos 235 clubes do Ranking CBF.
