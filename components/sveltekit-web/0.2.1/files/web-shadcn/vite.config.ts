import adapter from '@sveltejs/adapter-static';
import { sveltekit } from '@sveltejs/kit/vite';
import tailwindcss from '@tailwindcss/vite';
import { defineConfig } from 'vite';

// SvelteKit 3 takes its configuration (including the adapter) through the
// Vite plugin; there is no svelte.config.js. The static SPA build in
// `build/` is embedded into the Rust binary, which also serves `/api`, so
// the app always calls relative same-origin URLs and needs no CORS.
export default defineConfig({
	plugins: [
		tailwindcss(),
		sveltekit({
			adapter: adapter({
				pages: 'build',
				assets: 'build',
				fallback: '200.html',
				precompress: true,
				strict: true
			})
		})
	],
	server: {
		port: 5173,
		strictPort: true,
		// Dev only: forward API calls to the Axum binary so dev and
		// production use identical relative `/api` paths.
		proxy: {
			'/api': 'http://127.0.0.1:3000'
		}
	}
});
