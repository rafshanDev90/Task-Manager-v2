<script lang="ts">
	import { tasksStore } from '#lib/stores/tasks.svelte.ts';
</script>

{#if tasksStore.error}
	<div class="toast" role="alert">
		<span>{tasksStore.error.message}</span>
		<button type="button" aria-label="Dismiss error" onclick={() => tasksStore.clearError()}>
			&times;
		</button>
	</div>
{/if}

<style>
	.toast {
		position: fixed;
		right: 1rem;
		bottom: 1rem;
		z-index: 50;
		display: flex;
		align-items: center;
		gap: 0.75rem;
		max-width: min(28rem, calc(100vw - 2rem));
		padding: 0.75rem 0.9rem;
		border: 1px solid #fecaca;
		border-radius: 0.7rem;
		background: #fef2f2;
		color: #991b1b;
		font-size: 0.88rem;
		box-shadow: 0 12px 32px rgb(15 23 42 / 16%);
	}

	button {
		border: 0;
		background: transparent;
		color: inherit;
		font-size: 1.2rem;
		line-height: 1;
		cursor: pointer;
	}
</style>
