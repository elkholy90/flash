import adapter from '@sveltejs/adapter-static';
import { vitePreprocess } from '@sveltejs/vite-plugin-svelte';

const appVersion = process.env.FLASH_DASHBOARD_VERSION ?? process.env.npm_package_version ?? 'dev';

// Base path the app is served from. Defaults to '/dashboard' for local dev and
// the embedded release binary. CI overrides it (e.g. '/flash') so assets
// resolve correctly when published to a GitHub Pages project subpath.
const basePath = process.env.FLASH_BASE_PATH ?? '/dashboard';
const isPublicSite = process.env.FLASH_PUBLIC_SITE === '1';

/** @type {import('@sveltejs/kit').Config} */
const config = {
	preprocess: vitePreprocess(),
	kit: {
		adapter: adapter({
			pages: 'build',
			assets: 'build',
			fallback: isPublicSite ? '404.html' : 'index.html',
			precompress: true,
			strict: false
		}),
		paths: {
			base: basePath
		},
		version: {
			name: appVersion
		},
		alias: {
			$lib: 'src/lib',
			$components: 'src/lib/components',
			$stores: 'src/lib/stores',
			$types: 'src/lib/types'
		}
	}
};

export default config;
