---
reviewed: ARCHITECTURE-SPINE.md (UaiFoot, 2026-11-29, status draft)
context: prds/prd-UaiFoot-2026-11-29/prd.md
reviewer: rubric
date: 2026-11-29
---

# Revisão por rubrica — Architecture Spine UaiFoot

## Veredito

**Aprovado com ressalvas: não está pronto para quebrar em épicos.** O núcleo técnico é forte. Camadas, escrita única, determinismo, protocolo único UI↔jogo e regras como dados fecham os pontos de divergência mais caros de um manager determinístico em Rust/WASM + Tauri. Mas o **envelope operacional está incompleto**: não há política de versionamento/release, e a implantação web (offline, atualização vs. saves, limites da hospedagem) não está decidida nem adiada. Também faltam algumas regras finas de determinismo (namespace do `SeedTree`, fronteiras de etapa, rodada ao vivo vs. `advance`) que dois épicos independentes vão resolver de formas diferentes.

Contagem: **crítica 1 · alta 7 · média 8 · baixa 5**

### O que preservar

- AD-1 + AD-10: grafo fechado, core sem I/O garantido por lint e paralelismo por um helper único com fallback sequencial. É o desenho certo para compilar o mesmo core em `wasm32` e nativo.
- AD-2: `apply` como único `&mut World` e `order_key` total. Isso elimina a classe inteira de bugs "depende do escalonamento".
- AD-4/AD-5: engine síncrono com threads do host e `GameClient` com dois adaptadores e `bindings.ts` gerado e checado no CI. Isso impede que desktop e web se separem.
- AD-6: eventos estruturados com texto só na UI e RNG de narração fora do estado.
- AD-15: hash cruzado Linux 1/N, Windows e WASM no CI. É o portão certo para NFR-2/SM-2.
- Deferred bem escolhido na maior parte (multithread web, migração exata, schema de cada View).

---

## Achados

### CRÍTICA

#### C1 — Versionamento e release não decididos (envelope operacional)
- **Onde:** ausente. AD-9 cita `format_version`, AD-8 cita `schema_version` e o PRD §10 cita 0.x como pré-releases, mas nenhum AD liga essas versões.
- **Por que:** a spine não fixa como a versão do app (semver, tag Git, GitHub Release marcado como pré-release no 0.x) se relaciona com `SaveHeader.format_version`, `manifest.schema_version`, o protocolo `GameClient` e o `pack_id`. Também não diz **quem incrementa `format_version` e quando**. Com `postcard` (formato não autodescritivo), um épico que acrescenta um campo a um tipo do `World` sem incrementar a versão faz o save antigo decodificar lixo ou falhar com erro genérico, em vez de ser "recusado com mensagem clara" (FR-20). Dois épicos paralelos vão mexer em tipos do `World` (0.2–0.4) e divergir nessa decisão. Também não há regra sobre o que o pipeline de release publica (nomes de artefatos, desktop e web com a mesma versão, changelog).
- **Menor correção:** um AD-16 "Versões e release" com: (a) semver único no workspace, com tag `vX.Y.Z` como gatilho do job de release; 0.x publicado como GitHub pre-release; (b) `format_version` incrementado em **toda** mudança em tipo serializado do `World`/save, garantido por um teste de "save dourado" (fixture `data/sample` + bytes/hash commitados) que falha quando o layout muda sem incremento; (c) `schema_version` do pack segue a mesma regra para o schema do pack; (d) desktop e web de um release saem do mesmo commit e do mesmo artefato de pack (já em AD-12), e o rodapé/sobre mostra a versão + `pack_id`.

### ALTA

#### A1 — Namespace do `SeedTree` não fixado
- **Onde:** AD-3 (`for_match(id)`, `for_club(id)`, `for_competition(id)`).
- **Por que:** os caminhos citados não incluem sistema/etapa nem data. Se `MarketSystem` (0.3) e `ClubSystem` (0.4) usarem `for_club(id)` no mesmo dia, ou o mesmo sistema usar `for_club(id)` em dias diferentes sem incluir a data, eles consomem fluxos idênticos ou correlacionados. A geração de jogadores estrangeiros (FR-7) e de clubes estrangeiros (FR-33) na criação do save também não tem caminho. Cada épico vai inventar o seu e o resultado diverge (e pode até colidir em silêncio, gerando correlação).
- **Menor correção:** fixar no AD-3 que o caminho é `(DomainTag, Date|Season, EntityId, purpose)` com `DomainTag` num enum único em `core::rng` (uma variante por sistema/uso, nunca reutilizada nem renumerada) e proibir derivar RNG por outro meio.

#### A2 — Fronteiras de etapa, mês e virada de temporada não fixadas
- **Onde:** AD-2.
- **Por que:** (a) o AD não diz se os comandos de uma etapa são aplicados **antes** de a etapa seguinte ler `&World`. Quem implementa `PostMatch` pode assumir que vê o resultado do `MatchDay`, e quem implementa o engine pode aplicar tudo no fim do dia. (b) Os eventos de calendário que mais quebram consistência não têm etapa: virada de temporada (acesso/rebaixamento, novo `CompetitionDef` instanciado, recálculo do Ranking CBF FR-10, compactação de histórico NFR-4/AD-9, aposentadoria e regens 0.2) e o recálculo mensal (ranking de técnicos FR-5, relatório financeiro FR-26). Dois épicos vão colocá-los em lugares diferentes.
- **Menor correção:** no AD-2, adicionar "o engine aplica todos os comandos de uma etapa ao fim dela; a etapa seguinte lê o `World` já aplicado" e incluir na lista as etapas `MonthStart` e `SeasonRollover` (com data vinda do calendário do pack), com a regra "processamento periódico só nessas etapas".

#### A3 — Rodada ao vivo e `advance` sem regra de equivalência; comandos em partida fora do log
- **Onde:** AD-4 (`match_step`), AD-9/AD-14 (log de `UserCommand`, `replay`).
- **Por que:** FR-13 permite substituições, tática e preleção no intervalo. Se `match_step` e o caminho "pular para o resultado"/`advance` simulam a partida por rotinas ou consumos de RNG diferentes, o mesmo save dá resultados diferentes conforme o usuário assiste ou pula. Isso quebra NFR-2 e torna o `replay` (NFR-8) irreproduzível se os comandos em partida não forem registrados com o minuto.
- **Menor correção:** no AD-4: "`match_step` e `advance` usam a mesma máquina de estados de partida; sem comandos, o resultado é idêntico; todo comando em partida entra no log como `UserCommand` com `(MatchId, minuto)` e é aplicado no mesmo ponto no replay". Adicionar o caso ao teste de determinismo do AD-15.

#### A4 — IDs textuais do data-builder sem regra de estabilidade; exclusões chaveadas num id instável
- **Onde:** AD-8 (`jog-cruzeiro-0007`), AD-12 (`exclusoes.ron`).
- **Por que:** o AD declara prevenir "IDs que mudam entre releases (o que quebra a lista de exclusão)" mas não diz **como** o id é gerado. Um id sequencial por clube (`-0007`) muda quando o elenco muda entre releases, e a exclusão de uma pessoa passa a atingir outra, ou deixa de atingir quem pediu (FR-23, risco jurídico aceito no PRD §8).
- **Menor correção:** no AD-8/AD-12: o id textual de registro real deriva do identificador da fonte (ex.: QID do Wikidata, id do transfermarkt-datasets) e `exclusoes.ron` é chaveado pelo identificador da fonte, nunca pelo id gerado. Para registros gerados, usar um id derivado de seed+caminho, nunca da posição numa lista.

#### A5 — Web offline não decidido (NFR-3)
- **Onde:** AD-13 diz que os assets são locais, mas nada garante que o site funcione **sem internet depois de carregado**.
- **Por que:** um site estático só abre offline com Service Worker/cache. Sem decisão, um épico de UI pode ignorar o tema e o NFR-3 falha na web. Ou dois épicos adotam estratégias de cache conflitantes (ex.: cache do `.wasm` e do pack com versões diferentes).
- **Menor correção:** um bullet no AD-13: "a build web registra um Service Worker que faz precache, por versão de release, de HTML/JS/WASM/pack/fontes. Um release novo só ativa depois de reload explícito do usuário". Se for para depois, mover para Deferred, explicitando que NFR-3 web fica parcial até lá.

#### A6 — Atualização da web inutiliza os saves 0.x do usuário
- **Onde:** AD-9 (recusa de `format_version` diferente nos 0.x) combinado com hospedagem estática única.
- **Por que:** no desktop o usuário pode ficar na versão antiga. Na web, todo deploy troca a versão para todo mundo, e as carreiras guardadas no IndexedDB passam a ser recusadas, inclusive quando exportadas. O PRD aceita incompatibilidade entre 0.x, mas a jornada UJ-5 (salvar e continuar) quebra na plataforma principal do Rafa. É divergência de comportamento entre plataformas (FR-17).
- **Menor correção:** decidir uma das opções. (a) Cada release 0.x é publicado num caminho versionado (`/v0.2/`) e o antigo continua acessível, com o mesmo origin, de modo que o IndexedDB é compartilhado e cada versão filtra os saves que consegue abrir. (b) Antes de ativar a nova versão, a UI avisa e oferece exportar os saves.

#### A7 — `GameClient` sem operações de armazenamento e configurações
- **Onde:** AD-4/AD-5 listam só chamadas do engine. AD-9 diz que "quem grava é o host".
- **Por que:** listar slots, salvar em slot, apagar, importar/exportar `.uaifoot`, decidir quando sai um autosave (FR-20 "sem pausar", frequência em FR-36) e ler/gravar configurações globais (FR-36: localStorage na web, arquivo no desktop) ficam implícitos. `TauriClient` e `WorkerClient` vão expor semânticas diferentes (ex.: autosave disparado pelo host num adaptador e pela UI no outro; nome/ID de slot diferente), e as telas de salvar/carregar/configurações (FR-18) divergem entre plataformas.
- **Menor correção:** no AD-5, declarar que `GameClient` também expõe `SaveStore` (`list/save/load/delete/import/export`) e `Settings` (`get/set`) com contratos idênticos nos dois adaptadores. O autosave é disparado **pelo host** a cada N dias de jogo (opção do save), logo depois de um `advance`.

### MÉDIA

#### M1 — Regra de float ambígua e contraditória
- **Onde:** AD-3 ("sem `f32`/`f64` no estado e sem exp/ln/pow… em cálculo que vira estado") vs. Convenções ("float só em variável temporária que não vira estado").
- **Por que:** uma temporária float que decide um ramo (probabilidade comparada com o RNG) **vira estado**. Uma leitura permite `+ - * /` em float no cálculo de probabilidade e a outra proíbe. Além disso, `exp`/`powf` vêm de libm e não têm garantia de bit a bit entre plataformas. Dois implementadores do motor de partida vão escolher regras diferentes.
- **Menor correção:** uma única regra: "nenhum float em código do core que influencia o estado; probabilidades em ponto fixo inteiro (ex.: base 1e6) e tabelas". Banir `f32`/`f64` no core por lint (verificar se o `disallowed_types` do clippy aceita primitivos; senão, usar um teste de grep no CI). Float fica só em `View`/hosts.

#### M2 — "Proibido iterar `HashMap`" não é verificável
- **Onde:** AD-3.
- **Por que:** iteração não é lintável. Um `HashMap` "só para lookup" acaba iterado mais tarde. A regra depende de revisão humana.
- **Menor correção:** banir `std::collections::{HashMap, HashSet}` (e `ahash`/`hashbrown`) em core/pack/save/engine via `disallowed_types` no `clippy.toml`.

#### M3 — Versões que afetam o determinismo não fixadas exatamente
- **Onde:** Stack (`rand / rand_chacha 0.10`, `ron 0.x atual`, `rayon 1.x`).
- **Por que:** o ChaCha8 é estável, mas os algoritmos de amostragem (`gen_range`, distribuições) mudam entre versões do `rand`. Um `cargo update` muda o resultado de toda seed, e o hash dourado de C1 quebra sem mudança de código. `ron` muda a sintaxe aceita entre minors do 0.x.
- **Menor correção:** fixar `=` nas versões de `rand`, `rand_chacha`, `postcard`, `lz4_flex` e `ron`, ou implementar a amostragem de intervalo no próprio core sobre `next_u32/u64`, e declarar no AD-3 que upgrade desses crates é mudança de formato (incrementa `format_version`).

#### M4 — Formato do artefato de pack e identidade do build não definidos
- **Onde:** AD-8 ("bytes/árvore de arquivos"), AD-12 ("**um** artefato de pack").
- **Por que:** o desktop pode embutir uma pasta e a web pode baixar um arquivo único. Se o formato não é fixado, os dois hosts implementam carregadores diferentes. Além disso, o `pack_id` não diz se identifica o build (hash do conteúdo), e dois builds diferentes com o mesmo `pack_id` tornam o `SaveHeader.pack_id` inútil para diagnóstico.
- **Menor correção:** artefato = um único arquivo (ex.: `brasil-2027.uaipack`, tar ou zip sem compressão), lido como bytes pelos dois hosts; `pack_id = <nome>@<data>+<hash do conteúdo>`.

#### M5 — Concorrência na casca: comandos durante `advance`, cancelamento, progresso, múltiplas abas
- **Onde:** AD-4, AD-9.
- **Por que:** "Avançar até o próximo jogo" pode levar segundos (web ≤ 500 ms/dia). Não está fixado se o host chama `advance` dia a dia (permitindo progresso FR-18 e cancelamento) ou de uma vez, nem o que acontece com um `UserCommand` enviado no meio. Na web, duas abas do mesmo origin podem gravar o mesmo save no IndexedDB e uma sobrescreve a outra.
- **Menor correção:** no AD-4: "o host avança um dia por chamada, emite progresso entre dias, aceita cancelamento entre dias e enfileira comandos para depois do dia corrente". No AD-9: "web usa Web Locks API para um único dono por save".

#### M6 — Hospedagem web assumida sem consequências decididas
- **Onde:** Stack (`GitHub Pages [ASSUMPTION]`), AD-13 (CSP), Deferred (COOP/COEP).
- **Por que:** o GitHub Pages não permite cabeçalhos HTTP próprios. A CSP só pode ir por `<meta>`, onde `frame-ancestors` não funciona, e COOP/COEP são impossíveis sem o workaround de Service Worker, o que bloqueia a saída prevista no Deferred "multithread no navegador". O site em subcaminho (`/<repo>/`) muda o `base` do Vite e as URLs do Worker e do `.wasm`. São decisões que o épico de deploy e o de UI precisam compartilhar.
- **Menor correção:** decidir o host (ou manter a suposição e registrar as consequências): CSP via `<meta>`, `base` fixo do Vite, MIME do `.wasm` e a nota no Deferred de que multithread web exige outro host ou `coi-serviceworker`.

#### M7 — Matriz de navegadores e WebViews não definida
- **Onde:** ausente (o Stack cita Playwright e tauri-driver).
- **Por que:** a UI roda em Chromium, Firefox, Safari (o macOS usa a web, PRD §6), WebView2 (Windows) e WebKitGTK (Linux). Sem matriz, cada épico de UI testa num alvo diferente, e Playwright/tauri-driver não têm alvo definido. `navigator.storage.persist()` e module workers se comportam de forma diferente no Safari.
- **Menor correção:** uma linha nas Convenções ou no AD-15: navegadores suportados (ex.: as 2 últimas versões de Chrome, Firefox e Safari) + WebView2/WebKitGTK mínimos; Playwright roda nos três motores.

#### M8 — Gravação atômica no desktop incompleta
- **Onde:** AD-9 ("arquivo temporário + `rename`").
- **Por que:** sem `fsync` do arquivo (e do diretório, no Linux) antes do `rename`, uma queda de energia pode deixar o arquivo renomeado e vazio, o que viola FR-20 ("nunca fica corrompido"). Também não há rotação de autosave: um autosave ruim sobrescreve o único bom.
- **Menor correção:** "`sync_all` no temporário antes do `rename`; o autosave mantém os 2 últimos".

### BAIXA

#### B1 — Excesso: conteúdo que não é invariante
- O diagrama ER do Structural Seed (relações `NATION`/`CLUB`/`CONTRACT`…) é modelo de domínio que pertence ao código e aos épicos. Não fixa nenhuma divergência que o AD-8 e a convenção de IDs já não fixem. Removível.
- Justificativas dentro de Rules: AD-4 "Como a UI nunca chama o engine na thread de renderização, a regra … vale nas duas plataformas" e AD-10 "AD-3 garante resultado idêntico…" são justificativa, não regra. Podem ir para o campo **Prevents** ou sair.
- A lista detalhada de pastas de `app/ui/src/{…}` duplica a convenção de UI. Basta uma das duas.
- No geral o documento é enxuto, e o excesso é pequeno.

#### B2 — Escopo dos lints ambíguo
- **Onde:** AD-3 (`print_stdout` deny, `unwrap_used` deny), AD-14.
- **Por que:** não diz se os lints valem para a CLI (que precisa imprimir) e o data-builder. Também não diz se o core pode usar macros `tracing` (é dependência de "observabilidade", não I/O, mas o AD-1 diz "nem crates de I/O").
- **Menor correção:** "lints deny em `[workspace.lints]`; a CLI libera `print_stdout`; o core pode depender de `tracing` (só macros, sem subscriber)" ou proibir explicitamente.

#### B3 — Plausibilidade de versões a confirmar
- Rust 1.100.0 é plausível como stable de nov/2026 (cadência de 6 semanas a partir de 1.85 em fev/2025), assim como Tauri 2.12 e React 19.3. Confirmar: **TypeScript 7.0** (port nativo; ferramentas que usam a API JS do compilador, como typescript-eslint e checkers do Vite, podem ainda não suportar), **lz4_flex 0.14** (confirmar que existe; a última que eu conheço com certeza é a 0.11) e **specta 2.0.0-rc** junto com `tauri-specta` compatível com Tauri 2.12. A spine já pede para fixar o specta exato. Aplicar o mesmo ao `tauri-specta`.

#### B4 — Precedência do VAR entre pack e opções do save
- **Onde:** AD-7 / FR-12.
- **Por que:** "o pack e as opções do save podem desligá-lo por competição". Um épico pode implementar a opção do save sobrescrevendo o pack e outro pode implementar um E lógico.
- **Menor correção:** uma frase no AD-7: "VAR ativo = `RuleSet` da competição permite E a opção do save não desliga".

#### B5 — Licença em aberto afeta `deny.toml` e os dados
- **Onde:** Deferred (licença).
- **Por que:** `cargo deny check` (AD-15) precisa de uma lista de licenças permitidas, e a escolha entre MIT e GPL muda essa lista. As fontes de dados (Wikidata CC0, openfootball, transfermarkt-datasets) podem impor atribuição no artefato de pack. O adiamento é aceitável, mas sem uma regra provisória o primeiro épico que configurar o `deny.toml` decide sozinho.
- **Menor correção:** no Deferred, fixar a regra provisória: "até decidir, `deny.toml` aceita só licenças permissivas (MIT/Apache-2.0/BSD/ISC/Zlib/Unicode); o artefato de pack inclui `ATTRIBUTION` por fonte".

---

## Cobertura PRD → spine

| Área | Situação |
| --- | --- |
| FR-1..FR-23, FR-36 (0.1) | Coberta, com lacunas em FR-13 (A3), FR-20/FR-36 (A7, M8), FR-23 (A4) |
| FR-24..FR-32 (0.2–0.4) | Coberta pelo AD-2, mas sem etapa de mês/temporada (A2) |
| FR-33 | Coberta (AD-7); geração de clubes estrangeiros sem caminho de RNG (A1) |
| FR-34, FR-35 | Coberta; editor de pack na web sem destino de gravação (cabe em A7) |
| NFR-1, NFR-2 | Bem coberta (AD-3, AD-4, AD-10, AD-15) |
| NFR-3 | Coberta no desktop; parcial na web (A5) |
| NFR-4, NFR-8 | Coberta (AD-9, AD-14), com ressalva de A3 para o replay |
| NFR-5..NFR-7 | Coberta por convenções e AD-6 |

## Envelope operacional

| Dimensão | Situação |
| --- | --- |
| Ambientes (dev / CI / release) | Implícito e suficiente para hobby (AD-12, AD-15) |
| Infra / hospedagem | Só suposição, sem consequências decididas (M6) |
| Deploy desktop | Coberto (Tauri bundler, `.msi`/`.AppImage`/`.deb`, sem assinatura adiada) |
| Deploy web | Não decidido: offline, atualização, base path (A5, A6, M6) |
| Release / versionamento | **Não decidido (C1)** |
| Operações (logs, erros, suporte) | Coberto (AD-14; sem telemetria por NFR-3) |
