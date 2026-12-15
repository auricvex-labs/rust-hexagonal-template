import { fileURLToPath } from 'node:url';

import { svelte } from '@sveltejs/vite-plugin-svelte';
import tailwindcss from '@tailwindcss/vite';
import { defineConfig } from 'vitest/config';

// The frontend talks to the Rust server same-origin in production (Axum
// serves web/dist). In development Vite serves the UI on :5173 and
// proxies the API to the Rust binary, so the client code uses relative
// /api paths in both worlds — no CORS, no BFF, cookies just work.
// API_PROXY_TARGET overrides the target (docker compose points it at
// the app service instead of localhost).
const apiTarget = process.env.API_PROXY_TARGET ?? 'http://localhost:8080';
const proxy = {
	'/api': apiTarget,
	'/health': apiTarget
};

export default defineConfig({
	plugins: [
		tailwindcss(),
		svelte({
			compilerOptions: {
				// Runes mode everywhere; legacy reactivity is not used.
				runes: true
			}
		})
	],
	resolve: {
		alias: {
			$lib: fileURLToPath(new URL('./src/lib', import.meta.url))
		}
	},
	server: { host: true, port: 5173, proxy },
	preview: { host: true, port: 4173, proxy },
	test: {
		environment: 'node',
		include: ['src/**/*.test.ts']
	}
});
