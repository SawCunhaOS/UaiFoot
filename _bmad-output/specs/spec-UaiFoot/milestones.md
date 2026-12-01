# Marcos

O 1.0.0 é o jogo completo (CAP-1 a CAP-36), construído em marcos `0.x`, cada um com critério de pronto próprio, para calibrar um sistema de cada vez. Só o 1.0.0 é anunciado como lançamento. Dentro de cada marco, o core funciona e é testado pela CLI antes da UI.

| Marco | Capacidades | Pronto quando |
| --- | --- | --- |
| **0.1** | CAP-1 a CAP-23, CAP-36 | 10 temporadas sem erro; 2,8–3,3 gols por jogo; save idêntico em 1×N threads e entre plataformas; UJ-1 a UJ-5 jogáveis no navegador e no desktop |
| **0.2** | CAP-24 a CAP-26 (mundo vivo) | 20 temporadas com nível médio das ligas estável; finanças sem quebradeira generalizada da IA |
| **0.3** | CAP-27 a CAP-30 (mercado) | IA mantém elencos completos e plausíveis por 20 temporadas; negociação completa jogável |
| **0.4** | CAP-31, CAP-32 (clube) | Estádio e patrocínio afetam caixa e público de forma visível e calibrada |
| **0.5** | CAP-33 (internacionais) | Libertadores, Sul-Americana, Recopa e Mundial de Clubes rodam no calendário sem conflito de datas |
| **0.6** | CAP-18, CAP-20 (tela inicial e saves) | Tela inicial dedicada com Continuar (1 clique), Carregar save (lista/importar/exportar) e Novo jogo com seleção de pack funcionando no desktop e na web |
| **0.7** | CAP-35 (editor, patches e importador Brasfoot PC) | Editor de packs integrado à tela inicial (criar/editar times, jogadores, escudos/camisas, competições); patches/CSV; versão PC lê pasta do Brasfoot para importar base e saves (`sav/`) |
| **1.0.0** | CAP-34, CAP-20 (carreira avançada e formato estável) | Todos os critérios anteriores seguem verdes; migração automática de saves ativa; formato de save e pack congelados |
| **1.1.0** | FR-37 a FR-49 (expansão internacional, campo 2D leve e recursos avançados) | Ligas estrangeiras jogáveis + continentais globais, Campo 2D leve ao vivo, Live Table, Modo Overhaul, rivalidades, leilão opcional, peneiras anuais, comparador, recordes históricos, táticas portáveis, multi-idioma (`pt-BR`/`en`/`es`) e migração `1.0.0 → 1.1.0` verdes |

## Limites do 0.1

- Elencos, idades e contratos de jogadores são estáticos: sem evolução, aposentadoria nem transferências. A IA só passa a "contratar" no 0.3.
- O orçamento do clube é valor estático do pack, e multas não afetam o caixa.
- A confiança da diretoria usa só desempenho (as finanças entram no 0.2).
- A UI não mostra caixa do clube, folha, salário, satisfação nem propostas de mercado até o 0.2/0.3. A Caixa de entrada traz propostas de clubes ao técnico, convites, alertas e ultimatos.
- UJ-5 (décadas) só é plena a partir do 0.2; no 0.1, cobre várias temporadas.

## Telas por marco

- **0.1:** ver CAP-18 em `acceptance-criteria.md`.
- **0.2:** Treinos e Base.
- **0.3:** Contratações (mercado) e Central de contratos.
- **0.4:** Meu clube (finanças, estádio, patrocínio, diretoria).
- **0.6:** Tela inicial (Continuar, Carregar jogo, Novo jogo) e Gerenciador de saves dedicado.
- **0.7:** Editor de packs integrado (clubes, jogadores, escudos/camisas, competições, regras, patches) e assistente de Importação do Brasfoot (PC).

## Efeitos adiados dentro de capacidades do 0.1

| Efeito | Entra no |
| --- | --- |
| Finanças na confiança da diretoria (CAP-4) | 0.2 |
| Bicho dobrado do craque no caixa (CAP-14) | 0.2 |
| Orçamento mínimo de transferências do contrato (CAP-3) | 0.3 |
| Insatisfação por número de camisa (CAP-16) | 0.3 |
| Datas continentais preenchidas (CAP-9) | 0.5 |
| Migração automática de saves (CAP-20) | 1.0.0 |

## Riscos

- **Escopo do 1.0.0 grande para um hobby** (~2,5–3× o 0.1). Mitigação: os marcos acima, jogáveis pelo autor desde o 0.1.
- **Multithread no navegador:** risco de desempenho e de divergência de determinismo. Mitigação: o teste de determinismo (NFR-2) roda também no build web.
