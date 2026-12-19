import { defineConfig } from '@playwright/test';
import path from 'node:path';

const rootDir = path.resolve(__dirname, '../..');
const backendExe = path.join(rootDir, 'target', 'debug', 'backend.exe');
const distDir = path.join(rootDir, 'crates', 'frontend', 'dist');

export default defineConfig({
  testDir: '.',
  timeout: 60_000,
  expect: {
    timeout: 10_000,
  },
  workers: 1,
  fullyParallel: false,
  reporter: [['list']],
  use: {
    baseURL: 'http://127.0.0.1:28080',
    trace: 'on-first-retry',
  },
  webServer: {
    command: `"${backendExe}" --migrate --seed-contoh --serve`,
    cwd: rootDir,
    url: 'http://127.0.0.1:28080/api/health',
    reuseExistingServer: false,
    timeout: 60_000,
    env: {
      ...process.env,
      PORT: '28080',
      APP_BASE_URL: 'http://127.0.0.1:28080',
      ALLOW_MOCK_OAUTH: 'true',
      AUTH_RATE_LIMIT_MAX: '200',
      SUPABASE_DB_SCHEMA: 'e2e_snbp_test',
      FRONTEND_DIST_DIR: distDir,
    },
  },
});
