# Reconciliação de entrada — "Prancheta — Como extrair os dados abertos"

Fonte: `Docs/Prancheta — Como extrair os dados abertos.md`
Comparado com: `prd.md`, `addendum.md` (e decisões em `.memlog.md`)
Data: 2026-11-29

## 1. Lacunas (o PRD/addendum descarta sem dizer)

Ordenadas por impacto.

| # | O que a fonte diz | Situação no PRD/addendum | Correção sugerida |
|---|---|---|---|
| G1 | **Erro no addendum:** a fonte *recomenda* ler os CSV `.csv.gz` do transfermarkt-datasets em vez do DuckDB (o crate `duckdb` compila C++ e deixa o build lento). | O addendum diz "Alternativa rejeitada nos docs: trocar DuckDB por CSV", o contrário do que a fonte decide. | Corrigir para "Decisão: ler CSV compactados (`csv` + `flate2`); DuckDB rejeitado por custo de build". |
| G2 | **Elenco mínimo garantido:** todo clube sai com ≥ 23 profissionais (3 GOL, 8 DEF, 7 MEI, 5 ATA) + 7 juniores (16–19 anos, força 44–60); vagas sem jogador real recebem jogadores gerados. | FR-22 diz só "completando lacunas por geração determinística". Sem critério testável. | Acrescentar critério ao FR-22: "todo clube do pack tem ≥ 23 profissionais na distribuição mínima por posição e 7 juniores; `pack validate` falha caso contrário". |
| G3 | **Relatório de cobertura e conflitos:** `relatorio` mostra a % de jogadores reais por clube; casamentos ambíguos vão para `conflitos.csv` e **não entram no pack**; filtro de dado velho do Wikidata (sem P582, nascidos antes de 1986 sem jogo recente, jogador em dois clubes). | Ausente. FR-22 tem só "registra sua fonte". | Critério no FR-22: "o data-builder gera relatório de cobertura por clube e lista de conflitos; casos ambíguos ficam fora do pack". Filtros e ordem de casamento (ID TM → nome+nascimento → nome+clube) no addendum. |
| G4 | **Entidades sempre fictícias:** patrocinadores são "marcas fictícias, nunca reais"; árbitros são gerados (~60 nomes fictícios; Wikidata só como inspiração). | PRD não diz nada. Com a decisão de "pack real completo", isso pode virar marcas/árbitros reais por engano. | Uma linha no FR-21/FR-22: "patrocinadores e árbitros são sempre fictícios, mesmo no pack real". |
| G5 | **Build reproduzível e offline sobre cache:** cada fonte é baixada uma vez para `.cache/`; o `build` roda sem rede e sempre gera o mesmo pack (semente fixa `2027`); Wikidata com User-Agent próprio, lotes de 30, 1 s entre lotes e respeito ao `Retry-After`. | "Seed fixa" aparece no FR-22. Cache, offline e as regras do endpoint ficaram de fora. | Addendum: "data-builder: `fetch` (rede, cacheado) separado de `build` (offline, determinístico); regras de etiqueta do Wikidata". |

## 2. Lacunas menores

- **Fonte da verdade das divisões:** quem joga cada série vem da tabela 2027 do documento de dados e nunca do Wikidata. Isso não está registrado. Uma linha no addendum resolve.
- **Conteúdo do pack não citado no PRD:** histórico de campeões e galeria de troféus (openfootball desde 2018 + pesquisa), cerca de 300 jogadores livres, cerca de 40 técnicos livres, 211 seleções com código FIFA, `nomes/<pais>.txt` com peso. Sugestão: listar no FR-22, em "Cobertura", ou no addendum. O histórico de campeões tem efeito na UI (Competições e Clubes).
- **Regras de geração:** força pelo valor de mercado em escala logarítmica, faixas por divisão (B 60–72, C 55–66, D 50–61), ajustes por idade e pela seleção, siglas por posição, contrato e salário, numeração padrão e capitão substituto. Isso é técnico, mas pode se perder. Basta uma referência no addendum à seção "O que gerar" da fonte, marcada como ponto de partida a calibrar.
- **Campo `fonte` visível no editor:** a fonte pede que a origem do dado apareça no editor do jogo. O FR-35 poderia citar isso.
- **openfootball para calibrar o motor** com médias reais. Isso tensiona o SM-C1 ("não aproximar do real"). Vale deixar explícito que só serve de referência e não é meta.

## 3. Conflitos intencionais (decisões do `.memlog.md`): confirmar a atualização do doc-fonte

Estes conflitos não são lacunas do PRD. O doc-fonte é que está desatualizado.

- **Distribuição do pack:** a fonte diz que o repositório publica só código e regras e que cada pessoa gera o pack na própria máquina. O memlog decidiu que o pack real vai em todo release desde o 0.1. Falta decidir **onde o pack fica**: commitado no git, só nos artefatos de release ou servido no site web. A fonte proibia Transfermarkt e Wikipédia (CC BY-SA) no repositório.
- **Escudos:** a fonte diz "nunca baixar; escudo gerado a partir das cores". O memlog inclui escudos reais. A fonte dos escudos continua em aberto no §12, item 2. Fotos de jogadores seguem fora, o que concorda com o §8.
- **Transfermarkt:** a fonte trata como opcional ("o jogo funciona sem ele", `fetch transfermarkt` por escolha). O memlog o distribui. O fallback sem TM continua útil para a lista de exclusão e para falhas de download. Vale manter no addendum.
- **Wikipédia (CC BY-SA) e BID da CBF:** a fonte veta os dois no pack. O PRD não diz nada. Confirmar se o veto continua.
- **Remoção:** a fonte não tem mecanismo de remoção. O memlog adicionou a lista de exclusão (FR-23). Atualizar a fonte.

## 4. Já coberto (sem ação)

Fontes e licenças (addendum), validação por JSON Schema (`pack validate`), registro de fonte por dado, pendências de dados (rebaixados, Copa do Brasil, Sul-Sudeste, estaduais AP/MT/MS/RN, ranking CBF com 235 clubes), consultas SPARQL não executadas, jogadores do exterior gerados com nomes fictícios (FR-7), sem fotos (§8).
