<script lang="ts">
	import favicon from '#lib/assets/favicon.svg';
	import type { LayoutProps } from './$types';

	let { children }: LayoutProps = $props();
</script>

<svelte:head>
	<link rel="icon" href={favicon} />
</svelte:head>

{@render children()}

<style>
	:global(*) {
		box-sizing: border-box;
	}

	:global(html) {
		min-height: 100%;
	}

	:global(body) {
		margin: 0;
		min-height: 100vh;
		background:
			radial-gradient(circle at 15% -10%, #e0e7ff 0, transparent 38rem),
			radial-gradient(circle at 100% 0%, #fae8ff 0, transparent 30rem), #f8fafc;
		color: #18181b;
		font-family:
			'Inter',
			ui-sans-serif,
			system-ui,
			-apple-system,
			'Segoe UI',
			Roboto,
			Helvetica,
			Arial,
			sans-serif;
		-webkit-font-smoothing: antialiased;
	}

	:global(button),
	:global(input),
	:global(textarea),
	:global(select) {
		font-family: inherit;
	}

	:global(:focus-visible) {
		outline: 2px solid #6366f1;
		outline-offset: 2px;
	}
</style>
