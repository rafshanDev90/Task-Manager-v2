<script lang="ts">
	import type { Snippet } from 'svelte';

	interface Props {
		open: boolean;
		title: string;
		onclose: () => void;
		children: Snippet;
		footer?: Snippet;
	}

	let { open, title, onclose, children, footer }: Props = $props();
</script>

{#if open}
	<div class="overlay">
		<button class="scrim" type="button" aria-label="Close dialog" onclick={onclose}></button>
		<div class="modal" role="dialog" aria-modal="true" aria-label={title}>
			<header class="modal-header">
				<h2>{title}</h2>
				<button class="close" type="button" aria-label="Close dialog" onclick={onclose}>
					&times;
				</button>
			</header>
			<div class="modal-body">
				{@render children()}
			</div>
			{#if footer}
				<footer class="modal-footer">
					{@render footer()}
				</footer>
			{/if}
		</div>
	</div>
{/if}

<style>
	.overlay {
		position: fixed;
		inset: 0;
		z-index: 40;
		display: grid;
		place-items: center;
		padding: 1rem;
	}

	.scrim {
		position: absolute;
		inset: 0;
		border: 0;
		background: rgb(15 23 42 / 45%);
		cursor: default;
	}

	.modal {
		position: relative;
		z-index: 1;
		width: min(32rem, 100%);
		max-height: calc(100vh - 2rem);
		overflow: auto;
		border-radius: 0.9rem;
		background: #fff;
		box-shadow: 0 24px 60px rgb(15 23 42 / 25%);
	}

	.modal-header {
		display: flex;
		align-items: center;
		justify-content: space-between;
		gap: 1rem;
		padding: 1rem 1.25rem;
		border-bottom: 1px solid #e4e4e7;
	}

	.modal-header h2 {
		margin: 0;
		font-size: 1.05rem;
	}

	.close {
		border: 0;
		background: transparent;
		color: #71717a;
		font-size: 1.4rem;
		line-height: 1;
		cursor: pointer;
	}

	.modal-body {
		display: flex;
		flex-direction: column;
		gap: 0.85rem;
		padding: 1.25rem;
	}

	.modal-footer {
		display: flex;
		justify-content: flex-end;
		gap: 0.5rem;
		padding: 0.9rem 1.25rem;
		border-top: 1px solid #e4e4e7;
	}
</style>
