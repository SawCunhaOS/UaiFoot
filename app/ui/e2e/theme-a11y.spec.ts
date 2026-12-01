import { expect, test } from '@playwright/test';
import AxeBuilder from '@axe-core/playwright';

test.describe('Tema, tipografia e acessibilidade (1366x768)', () => {
  test.use({ viewport: { width: 1366, height: 768 } });

  test('carrega fontes locais sem rede externa e passa axe AA nos temas dark e light', async ({
    page,
  }) => {
    const externalRequests: string[] = [];
    const localFontResponses: string[] = [];

    page.on('request', (req) => {
      const url = new URL(req.url());
      if (
        (url.protocol === 'http:' || url.protocol === 'https:') &&
        url.hostname !== '127.0.0.1' &&
        url.hostname !== 'localhost'
      ) {
        externalRequests.push(req.url());
      }
    });

    page.on('response', (res) => {
      if (res.url().includes('/fonts/') && res.url().endsWith('.woff2') && res.status() === 200) {
        localFontResponses.push(res.url());
      }
    });

    await page.goto('/sobre');
    await expect(page.getByRole('heading', { level: 1 })).toBeVisible();

    await page.evaluate(async () => {
      await document.fonts.ready;
    });

    const loadedFamilies = await page.evaluate(() => {
      const families = new Set<string>();
      for (const face of document.fonts) {
        if (face.status === 'loaded') {
          families.add(face.family.replace(/^['"]|['"]$/g, ''));
        }
      }
      return Array.from(families);
    });

    expect(externalRequests).toEqual([]);
    expect(localFontResponses.length).toBeGreaterThanOrEqual(2);
    expect(loadedFamilies).toContain('Inter');
    expect(loadedFamilies).toContain('Space Grotesk');

    // Tema escuro padrao
    await expect(page.locator('html')).toHaveAttribute('data-theme', 'dark');
    const darkTokens = await page.evaluate(() => {
      const style = getComputedStyle(document.documentElement);
      return {
        bgBase: style.getPropertyValue('--bg-base').trim().toUpperCase(),
        accent: style.getPropertyValue('--accent').trim().toUpperCase(),
        focusRing: style.getPropertyValue('--focus-ring').trim().toUpperCase(),
      };
    });
    expect(darkTokens).toEqual({
      bgBase: '#0F1512',
      accent: '#4ADE80',
      focusRing: '#4ADE80',
    });

    const darkAxe = await new AxeBuilder({ page }).withTags(['wcag2a', 'wcag2aa']).analyze();
    expect(darkAxe.violations).toEqual([]);

    // Alterna para tema claro sem reload
    await page.getByTestId('theme-light-btn').click();
    await expect(page.locator('html')).toHaveAttribute('data-theme', 'light');

    const lightAxe = await new AxeBuilder({ page }).withTags(['wcag2a', 'wcag2aa']).analyze();
    expect(lightAxe.violations).toEqual([]);
  });

  test('mantem zero scroll horizontal em escalas 1.15 e 1.25 nos dois temas', async ({ page }) => {
    await page.goto('/sobre');
    await expect(page.getByRole('heading', { level: 1 })).toBeVisible();

    for (const theme of ['dark', 'light'] as const) {
      await page.getByTestId(`theme-${theme}-btn`).click();
      await expect(page.locator('html')).toHaveAttribute('data-theme', theme);

      for (const scaleTestId of ['font-scale-115', 'font-scale-125'] as const) {
        await page.getByTestId(scaleTestId).click();
        const metrics = await page.evaluate(() => {
          const root = document.getElementById('root');
          return {
            scrollWidth: document.documentElement.scrollWidth,
            clientWidth: document.documentElement.clientWidth,
            rootScrollWidth: root ? root.scrollWidth : 0,
            rootClientWidth: root ? root.clientWidth : 0,
            rootFontPx: parseFloat(getComputedStyle(document.documentElement).fontSize),
          };
        });
        expect(metrics.scrollWidth).toBeLessThanOrEqual(metrics.clientWidth);
        expect(metrics.rootScrollWidth).toBeLessThanOrEqual(metrics.rootClientWidth);
        if (scaleTestId === 'font-scale-115') {
          expect(metrics.rootFontPx).toBeGreaterThanOrEqual(16);
        } else {
          expect(metrics.rootFontPx).toBeGreaterThanOrEqual(17);
        }
      }
    }
  });

  test('garante alvos >= 36px (>= 44px principais), foco #4ADE80 via Tab e reduced-motion', async ({
    page,
  }) => {
    await page.goto('/sobre');
    await expect(page.getByRole('heading', { level: 1 })).toBeVisible();

    const targetSizes = await page.evaluate(() => {
      const elements = Array.from(document.querySelectorAll<HTMLElement>('button, input'));
      return elements.map((el) => ({
        tag: el.tagName.toLowerCase(),
        testId: el.dataset.testid ?? null,
        height: el.getBoundingClientRect().height,
        isPrimary: el.classList.contains('uaifoot-btn-primary'),
      }));
    });

    expect(targetSizes.length).toBeGreaterThan(0);
    for (const item of targetSizes) {
      expect(item.height).toBeGreaterThanOrEqual(36);
      if (item.isPrimary) {
        expect(item.height).toBeGreaterThanOrEqual(44);
      }
    }

    // Navegacao por teclado (Tab) exibindo anel de foco #4ADE80 (rgb(74, 222, 128))
    await page.keyboard.press('Tab');
    const focusedStyle = await page.evaluate(() => {
      const active = document.activeElement as HTMLElement | null;
      if (!active) return null;
      const cs = getComputedStyle(active);
      return {
        tag: active.tagName.toLowerCase(),
        outlineStyle: cs.outlineStyle,
        outlineColor: cs.outlineColor,
        outlineWidth: cs.outlineWidth,
      };
    });

    expect(focusedStyle).not.toBeNull();
    expect(focusedStyle?.outlineStyle).not.toBe('none');
    expect(focusedStyle?.outlineColor).toBe('rgb(74, 222, 128)');

    // Suporte obrigatorio a prefers-reduced-motion: reduce
    await page.emulateMedia({ reducedMotion: 'reduce' });
    const liveDotAnimation = await page.evaluate(() => {
      const dot = document.querySelector<HTMLElement>('.uaifoot-live-dot');
      return dot ? getComputedStyle(dot).animationName : null;
    });
    expect(liveDotAnimation).toBe('none');
  });
});
