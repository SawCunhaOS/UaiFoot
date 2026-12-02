---
title: "Story 6.4: Componentes de identidade visual"
type: 'feature'
created: '2026-11-29'
status: 'done'
baseline_commit: 'a7981bafc484531ab79207f464caf19f3f462442'
route: 'dispatch'
review_loop_iteration: 0
context:
  - '{project-root}/_bmad-output/implementation-artifacts/epic-6-context.md'
---

<frozen-after-approval reason="human-owned intent — do not modify unless human renegotiates">

## Intent

**Problem:** Sem componentes padronizados para uniformes, escudos e bandeiras, listas de clubes, táticas e seleções exibem placeholders genéricos ou quebram quando o pack de escudos não está instalado.

**Approach:** Criar `KitSvg.tsx`, `ClubCrest.tsx` (suportando `Escudo::Pack` e `Escudo::Gerado`) e `CountryFlag.tsx` usando exclusivamente assets locais/SVG inline, tipografia `Space Grotesk` e atributos acessíveis.

## Boundaries & Constraints

**Always:**
- `KitSvg.tsx` desenha os padrões `lisa`, `listras`, `faixa`, `diagonal` e `meio` com as cores vindas da View e número opcional em `Space Grotesk`.
- `ClubCrest.tsx` aceita `Escudo::Pack { packId, slug } | Gerado { cores, padrao }` (via `bindings.ts`): exibe imagem local do pack apenas se o host possui aquele `packId`; caso contrário renderiza SVG gerado com cores, padrão e iniciais.
- `CountryFlag.tsx` renderiza bandeiras localmente (SVG inline/sprite local) sem CDN ou requisições remotas.
- Todos os componentes possuem nome acessível (`aria-label` ou `alt` via i18next, ou `aria-hidden` apenas quando acompanhados de rótulo redundante explícito).

**Never:**
- Buscar imagens, SVGs ou bandeiras por URL externa (`http://` ou `https://`).
- Hardcodar cores fixas de clube ou quebrar a renderização quando `pack_id` não estiver disponível no host.

## I/O & Edge-Case Matrix

| Scenario | Input / State | Expected Output / Behavior | Error Handling |
|----------|--------------|---------------------------|----------------|
| Camisa com padrão e número | `{ pattern: 'listras', primary, secondary, number: 10 }` | SVG com listras nas cores informadas e `10` em `Space Grotesk` | Sem número omite o texto mantendo o SVG |
| Escudo Pack presente | `Escudo::Pack { packId, slug }` e `hostPackId === packId` | Renderiza imagem local do pack com `alt` do clube | Se imagem falhar ao carregar, cai para `Gerado` |
| Escudo Pack ausente | `Escudo::Pack` com `packId` diferente do host ou `Gerado` | Renderiza escudo SVG gerado com cores e iniciais | Iniciais truncadas em até 3 caracteres |
| Bandeira desconhecida | Código de país não mapeado no sprite local | Renderiza bandeira neutra local com `aria-label` do país | Sem erro em runtime |

</frozen-after-approval>

## Code Map

- `app/ui/src/components/KitSvg.tsx` -- renderizador SVG de uniforme (`lisa`, `listras`, `faixa`, `diagonal`, `meio`) com número em `Space Grotesk`
- `app/ui/src/components/ClubCrest.tsx` -- escudo de clube resolvendo `Escudo::Pack` vs `Escudo::Gerado` com fallback seguro
- `app/ui/src/components/CountryFlag.tsx` -- bandeira local por código de nação com texto alternativo acessível
- `app/ui/src/i18n/pt-BR/common.json` -- templates acessíveis (`Alt` de camisa, escudo e bandeira)
- `app/ui/src/__tests__/identity-components.test.tsx` -- testes de renderização, padrões, fallback de `pack_id` e atributos `aria`/`alt`

## Tasks & Acceptance

**Execution:**
- [x] `app/ui/src/components/KitSvg.tsx` -- implementar SVG responsivo com `<defs>` únicos por instância para os 5 padrões e número em `Space Grotesk` -- evitar colisão de IDs em listas
- [x] `app/ui/src/components/ClubCrest.tsx` -- implementar resolução `Pack` vs `Gerado` com iniciais e fallback em erro de carga -- garantir exibição em qualquer host/pack
- [x] `app/ui/src/components/CountryFlag.tsx` -- mapear bandeiras locais em SVG sem chamadas externas -- preservar funcionamento 100% offline
- [x] `app/ui/src/__tests__/identity-components.test.tsx` -- testar todos os 5 padrões de camisa, fallback de `pack_id`, iniciais e nomes acessíveis -- comprovar ACs

**Acceptance Criteria:**
- Given cores, padrão (`lisa`, `listras`, `faixa`, `diagonal`, `meio`) e número vindos da View, when `KitSvg` renderiza, then exibe a camisa em SVG com o número em `Space Grotesk` e nome acessível.
- Given `Escudo::Pack { packId, slug } | Gerado { cores, padrao }`, when o host possui o `packId`, then exibe a imagem do pack; caso contrário exibe o escudo gerado com cores e iniciais.
- Given `CountryFlag`, when renderizada para qualquer país suportado, then desenha localmente sem requisições externas e expõe nome acessível.

## Implementation Notes

## Spec Change Log

## Review Triage Log

### 2026-12-02 — Review pass (retroativo, story já `done` sem review)
- verdicts: 9 achados (agrupados) — high 0, medium 6, low 2, false 1, maybe-false 0
- findings:
  - `[false]` `[reject]` Tipo `Escudo` duplicado à mão em `client/types.ts` (export duplicado) — Na árvore atual `types.ts` só reexporta `Escudo` de `@/bindings` (uma única menção, linha 17); `tsc` passa.
  - `[medium]` `[patch]` Iniciais podem passar de 3 caracteres (`ß`→`SS`) e partir pares substitutos — Fatiar antes do `toUpperCase` e por unidade UTF-16. Patch pendente: `Array.from` e upper antes do slice.
  - `[medium]` `[patch]` Render quebra se `resolvePackAssetUrl` lançar ou `escudo` vier nulo/desconhecido — Sem try/catch nem default; derruba a lista inteira. Patch pendente.
  - `[medium]` `[patch]` Contraste do número/monograma: avalia só uma cor, só hex, limiar 0,45 — Texto sobre fronteira de cores e `rgb()/var()` caem em branco; cinza médio fica ~2,6:1. Patch pendente.
  - `[medium]` `[patch]` Número da camisa sem limite (4+ dígitos estoura) — Só >=100 reduz fonte. Patch pendente: limitar a 0–999.
  - `[medium]` `[defer]` Bandeiras: ~26 países, aliases faltando (GBR, ESPAÑA etc.) — Depende de quais nações o pack emite; ampliar junto dos dados reais (Épico 9).
  - `[medium]` `[defer]` Componentes ainda não adotados nas listas (clubes/táticas/seleções) — Adoção ocorre nas telas das stories 7.x e 8.x.
  - `[low]` `[reject]` Asset do pack sem retry após `onError`, URL relativa, ids em múltiplas raízes, defs duplicadas, paridade i18n — Sem dano concreto hoje.
  - `[low]` `[reject]` Resolver customizado aceita `/\host` ou `..` — Resolver é fornecido pelo chamador confiável; fix só adicionaria ramificações.
- patches: classificados `patch` NÃO aplicados nesta passada (aguardam autorização do usuário).

| Origem | Local | Veredito | Rota | Evidência |
| :--- | :--- | :---: | :---: | :--- |
| blind-hunter / verification-gap | `app/ui/src/components/CountryFlag.tsx:188-191` (`<rect>` morto em `case 'VEN'`) | low | patch | `<rect y="0" fill="#CF142B" />` é sobrescrito imediatamente pela faixa amarela; remover elemento morto. |
| blind-hunter | `app/ui/src/components/CountryFlag.tsx` (fallbacks hex deslocados na bandeira neutra e aliases PT faltantes) | low | patch | Corrigir fallbacks para `#1E2A23` / `#25342B` e adicionar `PAISES BAIXOS`, `ESTADOS UNIDOS`, `COREIA DO SUL` / `COREIA`. |
| blind-hunter / edge-case | `app/ui/src/components/CountryFlag.tsx:363-367` (`countryName=""` gera `"Bandeira de "`) | medium | patch | Usar `countryName?.trim() || ...` para cair no nome resolvido. |
| blind-hunter / edge-case | `app/ui/src/components/KitSvg.tsx:27-31` (`hexLuminance` falha em hex 3 dígitos `#FFF` e `NEUTRAL_CORES` usa `var(...)`) | medium | patch | Suportar hex 3 e 6 dígitos em `hexLuminance` e usar `var(--text-primary)`/`var(--bg-base)` quando `ClubCrest` usar `NEUTRAL_CORES`. |
| blind-hunter / edge-case | `app/ui/src/components/ClubCrest.tsx:66-79` (`isLocalAssetUrl` só bloqueia `http`/`https`/`//`; `defaultPackAssetUrl` aceita `..`/vazio) | medium | patch | Usar allowlist estrita (`./`, `/`, `asset://`, `tauri://`, `blob:`, `data:image/`, rejeitando `//`) e rejeitar `packId`/`slug` vazios ou `.`/`..`. |
| blind-hunter / edge-case | `app/ui/src/components/ClubCrest.tsx:105-114` (`failedAssetKey` por `packId:slug` não recupera se `resolvePackAssetUrl` mudar) | medium | patch | Indexar falha por `candidateUrl` em vez de `${packId}:${slug}`. |
| blind-hunter / edge-case | `app/ui/src/components/ClubCrest.tsx:58-63` (`deriveClubInitials` mantém pontuação em nomes multi-palavra/override) | medium | patch | Remover pontuação de cada token antes de extrair iniciais (usando `[^\p{L}\p{N}]` com `/u`). |
| blind-hunter | `app/ui/src/components/KitSvg.tsx` & `ClubCrest.tsx` (`diagonal` usa cor errada no contraste; número em `faixa` desalinhado; números negativos/decimais/3+ dígitos) | medium | patch | Usar `secondary` no contraste de `faixa` e `diagonal`, centralizar número na `faixa` e restringir `KitSvg` a inteiros `>= 0` com ajuste de `fontSize` para 3+ dígitos. |
| blind-hunter | `app/ui/src/components/KitSvg.tsx` (gola dupla em `lisa`) | low | reject | Cosmético e dentro do desenho visual intencional do padrão `lisa`. |
| verification-gap | `app/ui/src/__tests__/identity-components.test.tsx` (`pickContrastText` e ramo `faixa` não testados) | medium | patch | Adicionar asserções de `fill`/`stroke` em fundos claros (`#FFFFFF`/`#FFF`), escuros e `faixa`/`diagonal`. |
| verification-gap | `app/ui/src/__tests__/identity-components.test.tsx` (camadas `faixa`, `diagonal`, `meio` não verificadas em `ClubCrest`) | medium | patch | Adicionar `it.each` cobrindo todos os 5 padrões em `ClubCrest` verificando geometria e cor secundária. |
| verification-gap | `app/ui/src/__tests__/identity-components.test.tsx` (recuperação após `onError` em `ClubCrest` ao trocar `slug`/`url`) | medium | patch | Estender teste de `onError` fazendo `rerender` com novo `slug` e verificando restauração da `<img>`. |
| verification-gap | `app/ui/src/__tests__/identity-components.test.tsx` (`ClubCrest` em modo `decorative`) | medium | patch | Testar `decorative={true}` em ambos os caminhos (`pack` `<img>` e `gerado` `<svg>`). |

## Design Notes

Gerar IDs de `<clipPath>` e `<pattern>` com `React.useId()` dentro de `KitSvg` e `ClubCrest` evita colisões de SVG quando dezenas de camisas ou escudos aparecem juntos em tabelas de elenco e classificação.

```tsx
export interface KitSvgProps {
  pattern: 'lisa' | 'listras' | 'faixa' | 'diagonal' | 'meio';
  primaryColor: string;
  secondaryColor: string;
  number?: number | null;
  clubName: string;
  size?: number;
}
```

## Verification

**Commands:**
- `pnpm --dir app/ui test src/__tests__/identity-components.test.tsx` -- expected: 5 padrões, fallback de `pack_id`, bandeira local e `alt`/`aria-label` verdes
- `pnpm --dir app/ui exec tsc --noEmit` -- expected: zero erros TypeScript em modo `strict`

## Auto Run Result

Status: done (revisão retroativa executada em 2026-12-02)
Follow-up review recommendation: true — patches `medium` pendentes (ver Review Triage Log).
Verification: leitura do diff do commit da story e checagem das alegações no código atual; nenhum comando de teste novo.
