<script lang="ts">
	import { tasksStore } from '#lib/stores/tasks.svelte.ts';
	import TaskItem from './TaskItem.svelte';

	const emptyMessage = $derived(
		tasksStore.statusFilter === 'all'
			? 'No tasks yet. Add your first one above.'
			: `No ${tasksStore.statusFilter} tasks.`
	);
</script>

{#if tasksStore.loading && tasksStore.tasks.length === 0}
	<div class="state" role="status">Loading tasks…</div>
{:else if tasksStore.visibleTasks.length === 0}
	<div class="state">{emptyMessage}</div>
{:else}
	<ul class="task-list">
		{#each tasksStore.visibleTasks as task (task.id)}
			<li>
				<TaskItem {task} />
			</li>
		{/each}
	</ul>
{/if}

<style>
	.task-list {
		display: flex;
		flex-direction: column;
		gap: 0.5rem;
		margin: 0;
		padding: 0;
		list-style: none;
	}

	.state {
		padding: 2.5rem 1rem;
		border: 1px dashed #d4d4d8;
		border-radius: 0.9rem;
		color: #71717a;
		text-align: center;
		font-size: 0.9rem;
	}
</style>
