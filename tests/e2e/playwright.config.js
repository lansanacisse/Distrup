import { defineConfig, devices } from '@playwright/test';

// Le site est servi sous un préfixe, comme sur GitHub Pages.
const url = 'http://127.0.0.1:4173/Distrup/';
// En local, `PW_CHANNEL=chrome` utilise le navigateur déjà installé.
const channel = process.env.PW_CHANNEL;

export default defineConfig({
  testDir: '.',
  fullyParallel: true,
  workers: 4,
  forbidOnly: !!process.env.CI,
  retries: 0,
  timeout: 20_000,
  reporter: process.env.CI ? [['github'], ['list']] : 'list',
  use: { baseURL: url, locale: 'fr-FR', timezoneId: 'Europe/Paris', trace: 'retain-on-failure', channel },
  projects: [
    { name: 'ordinateur', use: { ...devices['Desktop Chrome'], channel } },
    { name: 'mobile', use: { ...devices['Pixel 7'], channel } },
  ],
  webServer: {
    command: 'node ../../scripts/serve-static.mjs --base=/Distrup/ --port=4173',
    url,
    reuseExistingServer: false,
  },
});
