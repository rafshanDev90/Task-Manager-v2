<script lang="ts">
	import { tasksStore, type StatusFilter } from '#lib/stores/tasks.svelte.ts';

	const filters: { value: StatusFilter; label: string }[] = [
		{ value: 'all', label: 'All' },
		{ value: 'open', label: 'Open' },
		{ value: 'done', label: 'Done' },
		{ value: 'archived', label: 'Archived' }
	];
</script>

<div class="filters" role="group" aria-label="Filter tasks by status">
	{#each filters as filter (filter.value)}
		<button
			type="button"
			class:active={tasksStore.statusFilter === filter.value}
			onclick={() => tasksStore.setFilter(filter.value)}
		>
			{filter.label}
		</button>
	{/each}
</div>

<style>
	.filters {
		display: flex;
		flex-wrap: wrap;
		gap: 0.35rem;
		padding: 0.3rem;
		border: 1px solid #e4e4e7;
		border-radius: 0.7rem;
		background: #fafafa;
	}

	button {
		border: 0;
		border-radius: 0.5rem;
		padding: 0.4rem 0.75rem;
		background: transparent;
		color: #52525b;
		font: inherit;
		font-size: 0.85rem;
		font-weight: 600;
		cursor: pointer;
	}

	button:hover {
		background: #f4f4f5;
	}

	button.active {
		background: #fff;
		color: #312e81;
		box-shadow: 0 1px 4px rgb(15 23 42 / 10%);
	}
</style>
