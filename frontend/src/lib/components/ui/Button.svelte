<script lang="ts">
	import type { Snippet } from 'svelte';
	import type { HTMLButtonAttributes } from 'svelte/elements';

	interface Props extends HTMLButtonAttributes {
		variant?: 'primary' | 'secondary' | 'danger' | 'ghost';
		size?: 'sm' | 'md';
		children: Snippet;
	}

	let {
		variant = 'primary',
		size = 'md',
		type = 'button',
		children,
		class: className = '',
		...rest
	}: Props = $props();
</script>

<button class="btn {variant} {size} {className}" {type} {...rest}>
	{@render children()}
</button>

<style>
	.btn {
		display: inline-flex;
		align-items: center;
		justify-content: center;
		gap: 0.35rem;
		border: 1px solid transparent;
		border-radius: 0.55rem;
		font: inherit;
		font-weight: 600;
		cursor: pointer;
		transition:
			background 120ms ease,
			border-color 120ms ease,
			transform 120ms ease;
		white-space: nowrap;
	}

	.btn:active:not(:disabled) {
		transform: translateY(1px);
	}

	.btn:disabled {
		opacity: 0.55;
		cursor: not-allowed;
	}

	.sm {
		padding: 0.35rem 0.65rem;
		font-size: 0.82rem;
	}

	.md {
		padding: 0.55rem 0.95rem;
		font-size: 0.92rem;
	}

	.primary {
		background: #4f46e5;
		color: #fff;
	}

	.primary:hover:not(:disabled) {
		background: #4338ca;
	}

	.secondary {
		background: #fff;
		border-color: #d4d4d8;
		color: #27272a;
	}

	.secondary:hover:not(:disabled) {
		border-color: #a1a1aa;
	}

	.danger {
		background: #fee2e2;
		border-color: #fecaca;
		color: #b91c1c;
	}

	.danger:hover:not(:disabled) {
		background: #fecaca;
	}

	.ghost {
		background: transparent;
		color: #52525b;
	}

	.ghost:hover:not(:disabled) {
		background: #f4f4f5;
	}
</style>
