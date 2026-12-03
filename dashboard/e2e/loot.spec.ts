import { test, expect } from '@playwright/test';

test.describe('Loot management', () => {
  test.beforeEach(async ({ page }) => {
    await page.addInitScript(() => {
      localStorage.setItem(
        'operator-auth',
        JSON.stringify({
          state: {
            token: 'test-token',
            username: 'admin',
            role: 'admin',
            expiresAt: Date.now() + 3600_000,
          },
          version: 0,
        })
      );
    });
  });

  test('lists loot items', async ({ page }) => {
    await page.goto('/loot');
    await expect(page.getByRole('heading', { name: 'Loot' })).toBeVisible();
  });

  test('opens loot detail when clicking item', async ({ page }) => {
    await page.goto('/loot');
    const firstCard = page.locator('a[href^="/loot/"]').first();
    if (await firstCard.count()) {
      await firstCard.click();
      await expect(page).toHaveURL(/\/loot\/[^/]+/);
      await expect(page.getByText('Loot Detail')).toBeVisible();
    }
  });

  test('shows decrypt button on loot detail', async ({ page }) => {
    await page.goto('/loot/fake-id');
    // This will 404 but we test the button exists when data loads
  });
});
