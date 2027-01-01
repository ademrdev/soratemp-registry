import { defineConfig, devices } from '@playwright/test';
import process from 'node:process';

// End-to-end tests run against the real website binary (embedded static
// build + API + throwaway database), not `vite preview`, so the artifact
// users actually run is what gets tested. `just e2e-serve` (root justfile)
// builds and starts it on port 4174.
export default defineConfig({
	testDir: './e2e',
	fullyParallel: false,
	forbidOnly: Boolean(process.env.CI),
	retries: process.env.CI ? 1 : 0,
	reporter: process.env.CI ? 'github' : 'list',
	use: {
		baseURL: 'http://127.0.0.1:4174',
		trace: 'retain-on-failure'
	},
	projects: [{ name: 'chromium', use: { ...devices['Desktop Chrome'] } }],
	webServer: {
		command: 'just e2e-serve',
		url: 'http://127.0.0.1:4174/health',
		reuseExistingServer: !process.env.CI,
		timeout: 180_000
	}
});
