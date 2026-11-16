import { test, expect } from '@playwright/test';
import AxeBuilder from '@axe-core/playwright';
import { writeFile } from 'node:fs/promises';

const baseURL = process.env.GHOST_CONSOLE_URL;
const token = process.env.GHOST_CONSOLE_TEST_TOKEN;
const output = process.env.GHOST_CONSOLE_OUTPUT;
if (!baseURL || !token || !output) throw new Error('Run via scripts/verify_console.py with an isolated real server');

test.use({ baseURL, trace: 'off', screenshot: 'only-on-failure' }); // Never trace the credential-entry form.

test('real persisted jobs, deep links, auth, keyboard, responsive and accessibility', async ({ page }) => {
  test.setTimeout(180000);
  const errors: string[] = [];
  const requests: { path: string; ms: number }[] = [];
  const starts = new Map<string, number>();
  page.on('pageerror', error => errors.push(error.message));
  page.on('request', request => {
    const url = new URL(request.url());
    expect(url.search).not.toContain(token);
    if (url.pathname.startsWith('/api/')) starts.set(request.url(), performance.now());
  });
  page.on('requestfinished', request => {
    const start = starts.get(request.url());
    if (start !== undefined) requests.push({ path: new URL(request.url()).pathname, ms: performance.now() - start });
  });
  await page.goto('/jobs');
  await page.getByLabel('Access token').fill('wrong-fixture-token');
  await page.getByRole('button', { name: 'Connect', exact: true }).click();
  await expect(page.getByRole('alert')).toContainText(/token|authorization/i);
  await page.getByLabel('Access token').fill(token);
  await page.getByRole('button', { name: 'Connect', exact: true }).click();
  await expect(page.getByRole('table')).toBeVisible();
  await expect(page.getByText(/Scheduler disabled/)).toBeVisible();
  await expect(page.getByRole('row')).toHaveCount(51);
  await page.getByRole('button', { name: 'Next page' }).click();
  await expect(page).toHaveURL(/cursor=/);
  await expect(page.getByRole('row')).toHaveCount(5);
  await page.getByLabel('Job status').selectOption('failed');
  await expect(page).toHaveURL(/status=failed/);
  const id = '00000000-0000-4000-8000-000000000054';
  await page.getByRole('link', { name: id, exact: true }).click();
  await expect(page).toHaveURL(new RegExp('/jobs/' + id));
  await expect(page.getByText('Fixture verification failed: deliberately rejected candidate.', { exact: true })).toBeVisible();
  await expect(page.getByRole('button', { name: /retry|cancel|submit/i })).toHaveCount(0);
  await page.reload();
  await expect(page.getByLabel('Access token')).toBeVisible();
  await page.getByLabel('Access token').fill(token);
  await page.getByRole('button', { name: 'Connect', exact: true }).click();
  await expect(page.getByText('Fixture verification failed: deliberately rejected candidate.', { exact: true })).toBeVisible();
  await page.getByRole('link', { name: 'System', exact: true }).click();
  await expect(page.getByRole('heading', { level: 1, name: 'System' })).toBeVisible();
  await page.getByRole('link', { name: 'Jobs', exact: true }).click();
  for (const width of [320, 768, 1024, 1440]) {
    await page.setViewportSize({ width, height: 900 });
    await page.emulateMedia({ reducedMotion: 'reduce' });
    await expect(page.getByRole('table')).toBeVisible();
    expect(await page.evaluate(() => document.documentElement.scrollWidth <= window.innerWidth)).toBe(true);
    await page.screenshot({ path: `${output}/jobs-${width}.png`, fullPage: true });
    const result = await new AxeBuilder({ page }).withTags(['wcag2a', 'wcag2aa', 'wcag21aa', 'wcag22aa']).analyze();
    expect(result.violations.map(v => ({ id: v.id, impact: v.impact }))).toEqual([]);
  }
  await page.keyboard.press('Control+Home');
  await page.keyboard.press('Tab');
  expect(await page.evaluate(() => document.activeElement?.tagName)).not.toBe('BODY');
  expect(await page.evaluate(() => ({ local: localStorage.length, session: sessionStorage.length, cookies: document.cookie }))).toEqual({ local: 0, session: 0, cookies: '' });
  const interactions: number[] = [];
  await page.setViewportSize({ width: 1440, height: 900 });
  for (let n = 0; n < 10; n++) {
    const started = performance.now();
    await page.getByRole('link', { name: id, exact: true }).click();
    await expect(page.getByRole('heading', { name: 'Job detail', exact: true })).toBeVisible();
    await expect(page.getByText('Fixture verification failed: deliberately rejected candidate.', { exact: true })).toBeVisible();
    interactions.push(performance.now() - started);
    await page.getByRole('link', { name: 'Jobs', exact: true }).click();
    await expect(page.getByRole('table')).toBeVisible();
  }
  await page.getByRole('button', { name: 'Disconnect' }).click();
  await expect(page.getByLabel('Access token')).toBeVisible();
  await expect(page.getByRole('table')).toHaveCount(0);
  expect(errors).toEqual([]);
  await writeFile(`${output}/browser-metrics.json`, JSON.stringify({ errors, requests, interactions_ms: interactions, scope: 'Real Rust HTTP and authored persisted fixture jobs; no workers/models. Automated axe/keyboard only, not manual screen-reader certification.' }, null, 2));
});
