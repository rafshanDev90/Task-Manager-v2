import { defineEnvVars } from '@sveltejs/kit/env';

/**
 * Explicit environment configuration. SvelteKit 3 exposes public variables via
 * `$app/env/public`; the default keeps local development working without a .env
 * file.
 */
export const variables = defineEnvVars({
	PUBLIC_API_BASE_URL: {
		public: true,
		static: true,
		description: 'Base URL of the Rust API server.',
		schema: (value) => value ?? 'http://localhost:3000'
	}
});
