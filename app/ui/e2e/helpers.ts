import { expect, type Page } from '@playwright/test';
import AxeBuilder from '@axe-core/playwright';

/**
 * Garante ausencia de scroll horizontal em 1366x768 (documento e #root).
 */
export async function expectNoHorizontalOverflow(page: Page): Promise<void> {
  const metrics = await page.evaluate(() => {
    const root = document.getElementById('root');
    return {
      scrollWidth: document.documentElement.scrollWidth,
      clientWidth: document.documentElement.clientWidth,
      rootScrollWidth: root ? root.scrollWidth : 0,
      rootClientWidth: root ? root.clientWidth : 0,
    };
  });
  expect(metrics.scrollWidth, 'scroll horizontal no documento').toBeLessThanOrEqual(
    metrics.clientWidth,
  );
  expect(metrics.rootScrollWidth, 'scroll horizontal em #root').toBeLessThanOrEqual(
    metrics.rootClientWidth,
  );
}

/**
 * Executa auditoria WCAG 2.0 A/AA via @axe-core/playwright e falha em qualquer violacao.
 * Aguarda animacoes CSS de entrada (opacity < 1) assentarem antes da medicao de contraste.
 */
export async function expectAxeClean(page: Page): Promise<void> {
  await page.evaluate(async () => {
    const animations = document.getAnimations?.() ?? [];
    await Promise.all(
      animations
        .filter(
          (a) =>
            a.playState === 'running' &&
            a.effect?.getComputedTiming().iterations !== Infinity,
        )
        .map((a) => a.finished.catch(() => undefined)),
    );
  });
  const axeResults = await new AxeBuilder({ page }).withTags(['wcag2a', 'wcag2aa']).analyze();
  expect(axeResults.violations).toEqual([]);
}

/**
 * Verifica que o elemento focado atual possui contorno visivel #4ADE80 (rgb(74, 222, 128)).
 */
export async function expectVisibleFocusRing(page: Page): Promise<void> {
  const focus = await page.evaluate(() => {
    const el = document.activeElement as HTMLElement | null;
    if (!el || el === document.body || el === document.documentElement) {
      return null;
    }
    const cs = getComputedStyle(el);
    return {
      tag: el.tagName.toLowerCase(),
      testId: el.dataset.testid ?? null,
      outlineStyle: cs.outlineStyle,
      outlineColor: cs.outlineColor,
      outlineWidth: cs.outlineWidth,
    };
  });
  expect(focus, 'nenhum elemento interativo focado').not.toBeNull();
  expect(focus?.outlineStyle, 'outlineStyle deve ser visivel').not.toBe('none');
  expect(parseFloat(focus!.outlineWidth), 'outlineWidth deve ser > 0').toBeGreaterThan(0);
  expect(focus?.outlineColor, 'anel de foco deve ser #4ADE80').toBe('rgb(74, 222, 128)');
}

/**
 * Percorre controles usando apenas Tab ate focar o elemento que satisfaz `selector`.
 * Falha se o foco ficar preso ou nao alcancar o alvo dentro de `maxTabs`.
 */
export async function tabUntilFocused(
  page: Page,
  selector: string,
  maxTabs = 80,
): Promise<void> {
  for (let step = 0; step < maxTabs; step += 1) {
    const matched = await page.evaluate((sel) => {
      const active = document.activeElement;
      if (!active) return false;
      return active.matches(sel);
    }, selector);
    if (matched) {
      return;
    }
    await page.keyboard.press('Tab');
  }
  const activeDesc = await page.evaluate(() => {
    const el = document.activeElement as HTMLElement | null;
    return el ? `${el.tagName}#${el.id}[data-testid="${el.dataset.testid ?? ''}"]` : 'null';
  });
  throw new Error(
    `Foco nao alcancou "${selector}" apos ${maxTabs} pressionamentos de Tab (ativo: ${activeDesc})`,
  );
}

/**
 * Registra guarda contra erros de console ou excecoes nao tratadas na pagina.
 */
export function attachConsoleGuard(page: Page): { assertClean: () => void } {
  const errors: string[] = [];
  page.on('pageerror', (err) => {
    errors.push(`pageerror: ${err.message}`);
  });
  page.on('console', (msg) => {
    if (msg.type() === 'error') {
      const loc = msg.location()?.url ? ` (${msg.location().url})` : '';
      errors.push(`console.error: ${msg.text()}${loc}`);
    }
  });
  return {
    assertClean() {
      expect(errors, `erros de runtime detectados:\n${errors.join('\n')}`).toEqual([]);
    },
  };
}
