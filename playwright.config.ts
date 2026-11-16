import { defineConfig } from '@playwright/test';
export default defineConfig({
  testDir: './packages/ghost-ui/tests/e2e',
  workers: 1,
  retries: 0,
  timeout: 180000,
  expect: { timeout: 15000 },
  outputDir: process.env.GHOST_CONSOLE_OUTPUT ? `${process.env.GHOST_CONSOLE_OUTPUT}/playwright` : './.agent-work/console/playwright',
  use: { browserName: 'chromium', channel: process.env.GHOST_BROWSER_CHANNEL || 'chrome', headless: true },
});
