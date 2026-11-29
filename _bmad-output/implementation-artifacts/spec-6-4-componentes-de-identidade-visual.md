---
title: "Story 6.4: Componentes de identidade visual"
type: 'feature'
created: '2026-11-29'
status: 'ready-for-dev'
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
- [ ] `app/ui/src/components/KitSvg.tsx` -- implementar SVG responsivo com `<defs>` únicos por instância para os 5 padrões e número em `Space Grotesk` -- evitar colisão de IDs em listas
- [ ] `app/ui/src/components/ClubCrest.tsx` -- implementar resolução `Pack` vs `Gerado` com iniciais e fallback em erro de carga -- garantir exibição em qualquer host/pack
- [ ] `app/ui/src/components/CountryFlag.tsx` -- mapear bandeiras locais em SVG sem chamadas externas -- preservar funcionamento 100% offline
- [ ] `app/ui/src/__tests__/identity-components.test.tsx` -- testar todos os 5 padrões de camisa, fallback de `pack_id`, iniciais e nomes acessíveis -- comprovar ACs

**Acceptance Criteria:**
- Given cores, padrão (`lisa`, `listras`, `faixa`, `diagonal`, `meio`) e número vindos da View, when `KitSvg` renderiza, then exibe a camisa em SVG com o número em `Space Grotesk` e nome acessível.
- Given `Escudo::Pack { packId, slug } | Gerado { cores, padrao }`, when o host possui o `packId`, then exibe a imagem do pack; caso contrário exibe o escudo gerado com cores e iniciais.
- Given `CountryFlag`, when renderizada para qualquer país suportado, then desenha localmente sem requisições externas e expõe nome acessível.

## Implementation Notes

## Spec Change Log

## Review Triage Log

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
