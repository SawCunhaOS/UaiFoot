# Epic 12 Context: Meu clube (0.4)

<!-- Compiled from planning artifacts. Edit freely. Regenerate with compile-epic-context if planning docs change. -->

## Goal

Entregar no marco `0.4` a gestão estrutural e comercial do clube: estádio (setores, preços por competição, sócio-torcedor, obras de estádio/CT/base, gramado, manutenção, exigências mínimas e aluguel), patrocínios com fixo e metas, e a tela `Meu clube` com diretoria e troféus. Conecta infraestrutura, público, fator casa, evolução de atletas e caixa, provando em 20 temporadas efeitos visíveis, calibrados e determinísticos sem quebrar a IA.

## Stories

- Story 12.1: Setores, preços e público
- Story 12.2: Obras e estrutura
- Story 12.3: Gramado, clima, altitude, manutenção, exigências e aluguel
- Story 12.4: Patrocínio
- Story 12.5: Tela Meu clube
- Story 12.6: Fechamento do marco 0.4

## Requirements & Constraints

- **Setores, preços, sócio-torcedor e fator casa:** Setores (`arquibancada`, `cadeiras`, `camarotes`, `visitante`) têm capacidade e preço ajustável por setor e competição. Público varia com preço, fase, rival/competição, gramado, protestos (torcida < 30 reduz público) e capacidade ativa; sócio-torcedor dá desconto e público mínimo garantido. Bilheteria líquida entra no caixa, preço pesa na torcida (0–100) e fator casa cresce com público e lotação na força da partida.
- **Obras de estrutura:** Ampliação de setores, cobertura, gramado, iluminação, camarotes, CT e base exigem confirmação de custo e prazo (dias/meses), debitam o caixa no início, podem reduzir capacidade durante a obra e aplicam o ganho ao fim. CT acelera treinos; base eleva quantidade e potencial dos regens anuais.
- **Gramado, clima, altitude, manutenção, exigências e aluguel:** Jogos seguidos, chuva e falta de manutenção degradam o gramado (`0..=100`), elevando lesões, reduzindo rendimento técnico (mais zebras) e afastando público. Cada estádio possui `altitude_m` no pack e cada partida sorteia clima determinístico (`Normal`, `Chuva`, `ChuvaForte`, `CalorIntenso`) via `SeedTree` por mês/região: chuva/chuva forte degrada gramado, reduz precisão técnica e eleva faltas/escorregões; calor intenso e altitude elevada (acima do limiar em `uaifoot-rules`, com aclimatação do mandante) aumentam o desgaste físico (`queda_condicao`) e penalizam atributos físicos do visitante no motor. Manutenção mensal é proporcional ao porte. Sem capacidade mínima ou iluminação exigidas (Série A e mata-mata), o clube atua em estádio emprestado perdendo parte da renda. Em datas livres, alugar o estádio gera receita extra e desgaste compatível.
- **Patrocínio:** Quatro cotas sempre de marcas fictícias: `master` (mensal maior; bônus por título, vaga continental ou permanência), `material esportivo` (anual + % vendas; bônus por fase de copa/título), `secundárias` (manga/costas/calção; mensal e bônus por posição na tabela) e `naming rights` (anual longo; bônus por público médio acima da meta). Propostas variam por reputação, divisão e campanha, negociadas em valor e duração na Caixa (com prazo e política padrão), multa rescisória e saída automática no rebaixamento.
- **Marco `0.4`, calibragem e garantias:** Libera `Meu clube` na sidebar, destaca metas de patrocínio no `Início` e separa troféus históricos dos conquistados pelo técnico (continentais jogáveis no `0.5`; cursos/histórico de décadas no `1.0.0`). Core validado via CLI antes da UI, determinismo bit a bit em 1×N threads e Linux/Windows/WASM, zero rede, dia cheio ≤ 100 ms e temporada ≤ 30 s no desktop, e 20 temporadas com bilheteria/patrocínio calibrados por divisão mantendo verdes os critérios anteriores.

## Technical Decisions

- **Módulos canônicos:** Parâmetros serde puros em `crates/rules/src/club_rules.rs` (`uaifoot-rules`). Entidades e sistemas em `crates/core/src/entities/{club.rs, stadium.rs, sponsor.rs}` e `crates/core/src/club_mgmt/{mod.rs, stadium.rs, sponsorship.rs}` (`uaifoot-core`), ligados a `crates/core/src/match_sim/{state.rs, minute.rs, laws.rs}` (`MatchInput` com fator casa, gramado, clima determinístico e altitude), `crates/core/src/living_world/{finance.rs, training.rs, retirement.rs, injuries.rs}`, `crates/core/src/career/confidence.rs` e `crates/core/src/inbox.rs`. Dados (`estadios.json`, `patrocinadores.json`, campeões históricos) lidos em `new_game` por `crates/pack/src/{schema.rs, validate.rs, loader.rs}`. Views puras em `crates/engine/src/views/{my_club.rs, home.rs, inbox.rs}` e DTOs em `crates/engine/src/dto.rs` → `app/ui/src/bindings.ts` (`specta`); calibragem em `crates/cli/src/{cmd_sim.rs, cmd_calibrate.rs}` e `tests/{twenty_seasons.rs, determinism.rs, golden_save.rs}` sobre `data/sample/`.
- **Escrita única, ciclo e invariantes:** Ações do usuário são `UserCommand` (`crates/core/src/command.rs`) em `ComandosDoUsuario` (IA pula `Coach.controle == Usuario`). Em `crates/core/src/cycle.rs`: público/renda e desgaste rodam em `MatchDay`/`PostMatch`, obras/aluguel/propostas/metas diárias em `Club`, fixos/manutenção em `MonthStart` e metas finais/saída por queda na `Virada`. Mutações emitem `Command` ordenado por `order_key = (etapa, tipo, id_entidade, SystemTag, idx_emissao_local)` aplicado só em `crates/core/src/apply.rs`. Caixa (`Money(i64)` em centavos) e confiança mudam por delta `checked_*`; IDs em `Arena<Id, T>` (`TmpRef`); zero float e zero `HashMap` (pontos-base inteiros e `BTreeMap`/`IndexMap`/`Vec`); RNG via `SeedTree::stream` (`ChaCha8`/`SplitMix64`, `SystemTag` própria); eventos em `crates/core/src/events.rs` no passado só com IDs/números; e mudanças no `SimState` (`postcard` sem `tag`/`untagged`/`flatten`/`skip_serializing_if`) sobem `format_version` em `crates/save/src/format.rs`.

## UX & Interaction Patterns

- **Navegação e tela `Meu clube`:** Liberar `Meu clube` em **Gestão** (`app/ui/src/layouts/AppShell.tsx`, `app/ui/src/router.tsx`), isolado em `app/ui/src/screens/meu-clube/` via `GameClient`, hooks em `app/ui/src/api/` e `uiStore.ts` a ≤ 2 cliques. Exibir: setores com preço `−/+` por competição, ocupação, público projetado, renda/jogo, gramado, exigências/estádio emprestado e aluguel; obras disponíveis e em andamento; patrocínios (fixo, bônus por meta, pago, a conquistar e progresso); diretoria (perfil, confiança, metas); e galeria de troféus (históricos × técnico, com vazio explicativo). Mostrar metas de patrocínio em `app/ui/src/screens/inicio/` e propostas em `InboxCard.tsx`.
- **Componentes e acessibilidade:** Reusar `PillTabs.tsx`, `MeterBar.tsx` (número + rótulo textual além da cor), `ConfirmDialog.tsx` (custo, prazo, queda temporária de capacidade ou multa), `ClubCrest.tsx` e deep links. Seguir `app/ui/src/theme/tokens.ts` (`#0F1512`/`#17201B`, acento `#4ADE80`, claro AA), fontes locais `Inter`/`Space Grotesk`, 1366×768 HiDPI sem scroll horizontal, alvos ≥ 36 px (44 px primários), teclado completo (`shortcuts.ts`, `Esc` com retorno de foco) e textos em `app/ui/src/i18n/pt-BR/` sem regra na UI.

## Cross-Story Dependencies

- **Ordem interna (`12.1..12.6`):** `12.1` cria a base de setores, preços, público e fator casa usada por `12.2` (obras/CT/base) e `12.3` (gramado, manutenção, exigências e aluguel), paralelizáveis após `12.1`. `12.4` independe de `12.2`/`12.3`, lendo público médio de `12.1` em `naming rights`. `12.5` depende de `12.1`–`12.4` no core/engine; `12.6` valida `12.1`–`12.5` em 20 temporadas.
- **Entre épicos e marcos:** Requer partidas, competições/`Virada`, Caixa/confiança e shell/UI dos Épicos 1–4, 6 e 8 (`0.1`), finanças/treinos/lesões/regens do Épico 10 (`0.2`) e orçamento/contratos do Épico 11 (`0.3`); alimenta exigências e metas continentais no Épico 13 (`0.5`), histórico/prêmios no Épico 14 (`1.0.0`) e editor/`SimState` congelado no Épico 15 (`1.0.0`).
