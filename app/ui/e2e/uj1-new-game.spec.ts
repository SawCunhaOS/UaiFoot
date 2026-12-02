import { expect, test } from '@playwright/test';
import {
  attachConsoleGuard,
  expectAxeClean,
  expectNoHorizontalOverflow,
  expectVisibleFocusRing,
  tabUntilFocused,
} from './helpers';

test.describe('UJ-1: Novo jogo -> ficha -> proposta escolhida -> Inicio (1366x768)', () => {
  test.use({ viewport: { width: 1366, height: 768 } });

  test('completa UJ-1 com mouse, zero violacoes axe AA e zero scroll horizontal', async ({
    page,
  }) => {
    const consoleGuard = attachConsoleGuard(page);

    await page.goto('/');
    await page.getByRole('link', { name: /Novo jogo/i }).click();
    await expect(page).toHaveURL(/\/novo-jogo$/);
    await expect(page.getByTestId('novo-jogo-screen')).toBeVisible();
    await expect(page.getByTestId('pack-step')).toBeVisible();
    await expectNoHorizontalOverflow(page);
    await expectAxeClean(page);

    // Etapa 1: Pack e seed deterministica (sample-2027)
    const packInput = page.getByLabel(/^Pack$/i);
    await expect(packInput).toHaveValue('sample-2027');
    const seedInput = page.getByLabel(/^Seed$/i);
    await seedInput.fill('202701');
    await page.getByRole('button', { name: /^Avançar$/i }).click();

    // Etapa 2: Ficha do tecnico (30 pontos + previsao de reputacao do motor)
    await expect(page.getByTestId('ficha-step')).toBeVisible();
    await expectNoHorizontalOverflow(page);
    await expectAxeClean(page);

    await page.getByLabel(/Nome do técnico/i).fill('Carlos Mineiro');
    await expect(page.getByTestId('pontos-restantes')).toContainText('0');
    await expect(page.getByTestId('previsao-reputacao')).toContainText(/\d+/);
    const nextBtn = page.getByRole('button', { name: /^Avançar$/i });
    await expect(nextBtn).toBeEnabled();
    await nextBtn.click();

    // Etapa 3: Opcoes
    await expect(page.getByTestId('opcoes-step')).toBeVisible();
    await expectNoHorizontalOverflow(page);
    await expectAxeClean(page);
    await page.getByRole('button', { name: /^Avançar$/i }).click();

    // Etapa 4: Resumo e criacao
    await expect(page.getByTestId('criar-step')).toBeVisible();
    await expectNoHorizontalOverflow(page);
    await expectAxeClean(page);
    await page.getByRole('button', { name: /Criar carreira/i }).click();

    // Propostas iniciais
    await expect(page).toHaveURL(/\/propostas$/);
    await expect(page.getByTestId('propostas-screen')).toBeVisible();

    // No dia 0 as propostas podem chegar apos avancar 1 dia
    for (let i = 0; i < 5; i += 1) {
      if (await page.getByTestId('offer-compare-grid').isVisible()) {
        break;
      }
      const waitBtn = page.getByRole('button', { name: /Avançar o tempo/i });
      if (await waitBtn.isVisible()) {
        await waitBtn.click();
        await page.waitForTimeout(200);
      } else {
        await page.waitForTimeout(200);
      }
    }

    await expect(page.getByTestId('offer-compare-grid')).toBeVisible();
    await expectNoHorizontalOverflow(page);
    await expectAxeClean(page);

    const offerCards = page.locator('article[data-testid^="offer-card-"]');
    const offerCount = await offerCards.count();
    expect(offerCount).toBeGreaterThanOrEqual(3);
    expect(offerCount).toBeLessThanOrEqual(5);

    const firstOfferCard = offerCards.first();
    const chosenClubName = (await firstOfferCard.locator('h3').innerText()).trim();
    expect(chosenClubName.length).toBeGreaterThan(0);

    await firstOfferCard.getByRole('button', { name: /Aceitar/i }).click();
    const dialog = page.getByRole('dialog');
    await expect(dialog).toBeVisible();
    await expectAxeClean(page);
    await dialog.getByRole('button', { name: /Assinar|Confirmar|Aceitar/i }).click();

    // Chega a tela Inicio com clube ativo
    await expect(page).toHaveURL(/\/inicio$/);
    await expect(page.getByTestId('inicio-screen')).toBeVisible();
    await expect(page.getByTestId('topbar-club-name')).toHaveText(chosenClubName);
    await expect(page.getByTestId('confidence-card')).toBeVisible();
    await expect(page.getByTestId('feed-card')).toBeVisible();
    await expectNoHorizontalOverflow(page);
    await expectAxeClean(page);

    consoleGuard.assertClean();
  });

  test('completa UJ-1 exclusivamente por teclado com foco visivel #4ADE80 e atalhos', async ({
    page,
  }) => {
    const consoleGuard = attachConsoleGuard(page);

    await page.goto('/novo-jogo');
    await expect(page.getByTestId('pack-step')).toBeVisible();

    // Navega apenas por Tab e verifica anel de foco #4ADE80
    await page.keyboard.press('Tab');
    await expectVisibleFocusRing(page);

    // Foca o botao Avancar (classe primaria) e confirma via Enter
    await tabUntilFocused(page, 'button.uaifoot-btn-primary');
    await expectVisibleFocusRing(page);
    await page.keyboard.press('Enter');

    // Etapa 2: Ficha do tecnico
    await expect(page.getByTestId('ficha-step')).toBeVisible();
    await tabUntilFocused(page, '[data-testid="ficha-step"] input[type="text"]');
    await expectVisibleFocusRing(page);
    await page.keyboard.type('Tecnico Teclado');

    await expect(page.getByTestId('previsao-reputacao')).toContainText(/\d+/);
    await tabUntilFocused(page, 'button.uaifoot-btn-primary:not([disabled])');
    await expectVisibleFocusRing(page);
    await page.keyboard.press('Enter');

    // Etapa 3: Opcoes
    await expect(page.getByTestId('opcoes-step')).toBeVisible();
    await tabUntilFocused(page, 'button.uaifoot-btn-primary');
    await expectVisibleFocusRing(page);
    await page.keyboard.press('Enter');

    // Etapa 4: Criar carreira
    await expect(page.getByTestId('criar-step')).toBeVisible();
    await tabUntilFocused(page, 'button.uaifoot-btn-primary');
    await expectVisibleFocusRing(page);
    await page.keyboard.press('Enter');

    // Tela de propostas
    await expect(page).toHaveURL(/\/propostas$/);
    await expect(page.getByTestId('propostas-screen')).toBeVisible();

    for (let i = 0; i < 6; i += 1) {
      const gridVisible = await page.getByTestId('offer-compare-grid').isVisible();
      if (gridVisible) {
        break;
      }
      const waitBtn = page.getByRole('button', { name: /Avançar o tempo/i });
      if (await waitBtn.isVisible()) {
        await tabUntilFocused(page, 'main button.uaifoot-btn-primary:not([disabled])');
        await expectVisibleFocusRing(page);
        await page.keyboard.press('Enter');
      }
      await page.waitForTimeout(300);
    }

    await expect(page.getByTestId('offer-compare-grid')).toBeVisible();
    const chosenClubName = (
      await page.locator('article[data-testid^="offer-card-"]').first().locator('h3').innerText()
    ).trim();

    // Foca o botao Aceitar da primeira proposta usando apenas Tab e abre dialogo com Enter
    await tabUntilFocused(
      page,
      'article[data-testid^="offer-card-"] button.uaifoot-btn-primary',
    );
    await expectVisibleFocusRing(page);
    await page.keyboard.press('Enter');

    const dialog = page.getByRole('dialog');
    await expect(dialog).toBeVisible();
    // Foca botao de confirmacao dentro do ConfirmDialog com Tab e confirma com Enter
    await tabUntilFocused(page, '[role="dialog"] button.uaifoot-btn-primary');
    await expectVisibleFocusRing(page);
    await page.keyboard.press('Enter');

    // Chega a tela Inicio com clube ativo
    await expect(page).toHaveURL(/\/inicio$/);
    await expect(page.getByTestId('inicio-screen')).toBeVisible();
    await expect(page.getByTestId('topbar-club-name')).toHaveText(chosenClubName);
    await expectNoHorizontalOverflow(page);
    await expectAxeClean(page);

    // Atalhos globais de src/shortcuts.ts: '?' abre ajuda, 'Escape' fecha, '2' vai para Inbox, '1' volta para Inicio
    await page.keyboard.press('?');
    await expect(page.getByRole('dialog')).toBeVisible();
    await page.keyboard.press('Escape');
    await expect(page.getByRole('dialog')).toBeHidden();

    await page.keyboard.press('2');
    await expect(page).toHaveURL(/\/caixa-entrada$/);
    await expect(page.getByTestId('inbox-screen')).toBeVisible();
    await expectNoHorizontalOverflow(page);
    await expectAxeClean(page);

    await page.keyboard.press('1');
    await expect(page).toHaveURL(/\/inicio$/);
    await expect(page.getByTestId('inicio-screen')).toBeVisible();

    consoleGuard.assertClean();
  });
});
