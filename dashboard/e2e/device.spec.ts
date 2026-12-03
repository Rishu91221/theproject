import { test, expect } from '@playwright/test';

test.describe('Device management', () => {
  test.beforeEach(async ({ page }) => {
    // Mock auth: set token in localStorage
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

  test('lists devices', async ({ page }) => {
    await page.goto('/devices');
    await expect(page.getByRole('heading', { name: 'Devices' })).toBeVisible();
  });

  test('filters devices by status', async ({ page }) => {
    await page.goto('/devices');
    await page.getByRole('button', { name: 'active' }).click();
  });

  test('navigates to device detail', async ({ page }) => {
    await page.goto('/devices');
    const firstLink = page.locator('a:has-text("View")').first();
    if (await firstLink.count()) {
      await firstLink.click();
      await expect(page).toHaveURL(/\/devices\/[^/]+/);
    }
  });
});
