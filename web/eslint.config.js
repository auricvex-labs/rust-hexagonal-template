import prettier from 'eslint-config-prettier';
import path from 'node:path';
import js from '@eslint/js';
import svelte from 'eslint-plugin-svelte';
import { defineConfig, includeIgnoreFile } from 'eslint/config';
import globals from 'globals';
import ts from 'typescript-eslint';

const gitignorePath = path.resolve(import.meta.dirname, '.gitignore');

export default defineConfig(
	includeIgnoreFile(gitignorePath),
	js.configs.recommended,
	ts.configs.recommended,
	svelte.configs.recommended,
	prettier,
	svelte.configs.prettier,
	{
		languageOptions: { globals: { ...globals.browser, ...globals.node } },
		rules: {
			// typescript-eslint strongly recommend that you do not use the no-undef lint rule on TypeScript projects.
			// see: https://typescript-eslint.io/troubleshooting/faqs/eslint/#i-get-errors-from-the-no-undef-rule-about-global-variables-not-being-defined-even-though-there-are-no-typescript-errors
			'no-undef': 'off',

			// ── Project policy. The gate runs --max-warnings=0, so
			// warnings here are fatal — each rule is enforced, not advisory.

			// No silent failures: an empty catch swallows an error nobody handles.
			'no-empty': ['error', { allowEmptyCatch: false }],

			// A non-null assertion is a runtime crash waiting for data you did
			// not author. Check explicitly instead.
			'@typescript-eslint/no-non-null-assertion': 'error',

			// `any` defeats the type system at the exact place types matter:
			// boundaries. Use a real type, or `unknown` plus narrowing.
			'@typescript-eslint/no-explicit-any': 'error',

			// Unstructured debug prints are noise; genuine conditions use
			// console.warn/error.
			'no-console': ['warn', { allow: ['warn', 'error'] }],

			// A `_`-prefixed name marks an intentionally-unused binding; any other
			// unused binding (including caught errors) is dead code.
			'@typescript-eslint/no-unused-vars': [
				'error',
				{
					argsIgnorePattern: '^_',
					varsIgnorePattern: '^_',
					caughtErrors: 'all',
					caughtErrorsIgnorePattern: '^_'
				}
			],

			// Small, cheap correctness wins.
			eqeqeq: 'error',
			'prefer-const': 'error',
			'no-var': 'error'
		}
	},
	{
		files: ['**/*.svelte', '**/*.svelte.ts', '**/*.svelte.js'],
		languageOptions: {
			parserOptions: {
				projectService: true,
				extraFileExtensions: ['.svelte'],
				parser: ts.parser
			}
		},
		rules: {
			// A props destructure (`let { x } = $props()`) is a reactive binding,
			// not a reassignment candidate — Svelte's compiler owns it, so
			// prefer-const does not apply inside Svelte files.
			'prefer-const': 'off'
		}
	}
);
