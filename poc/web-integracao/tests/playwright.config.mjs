// Usa o Chrome instalado (channel) para não baixar outro navegador. O servidor é o ../serve.mjs.
import { defineConfig } from '@playwright/test';

export default defineConfig({
  testDir: '.',
  testMatch: '*.spec.mjs',
  fullyParallel: true,
  reporter: [['list']],
  use: { baseURL: 'http://localhost:8300', channel: 'chrome', viewport: { width: 1024, height: 768 } },
  webServer: { command: 'node ../serve.mjs 8300', url: 'http://localhost:8300', reuseExistingServer: true },
});
