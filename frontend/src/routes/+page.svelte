<script lang="ts">
	import { onMount } from 'svelte';
	import CreateTaskForm from '#lib/components/CreateTaskForm.svelte';
	import StatusFilter from '#lib/components/StatusFilter.svelte';
	import TaskList from '#lib/components/TaskList.svelte';
	import Toast from '#lib/components/Toast.svelte';
	import { tasksStore } from '#lib/stores/tasks.svelte.ts';

	const openCount = $derived(
		tasksStore.tasks.filter((task) => task.status === 'open').length
	);

	onMount(() => {
		void tasksStore.load();

		const refreshWhenVisible = () => {
			if (document.visibilityState === 'visible') {
				void tasksStore.load();
			}
		};

		document.addEventListener('visibilitychange', refreshWhenVisible);

		return () => document.removeEventListener('visibilitychange', refreshWhenVisible);
	});
</script>

<svelte:head>
	<title>Task Manager v2</title>
	<meta name="description" content="A small self-hosted task manager." />
</svelte:head>

<main>
	<header class="page-header">
		<div>
			<p class="eyebrow">Task Manager v2</p>
			<h1>Today</h1>
			<p class="subtitle">
				{openCount}
				{openCount === 1 ? 'open task' : 'open tasks'}
			</p>
		</div>
		<button
			class="refresh"
			type="button"
			disabled={tasksStore.loading}
			onclick={() => void tasksStore.load()}
		>
			{tasksStore.loading ? 'Refreshing…' : 'Refresh'}
		</button>
	</header>

	<section class="composer">
		<CreateTaskForm />
	</section>

	<section class="board">
		<StatusFilter />
		<TaskList />
	</section>
</main>

<Toast />

<style>
	main {
		width: min(52rem, 100%);
		margin: 0 auto;
		padding: clamp(1.25rem, 4vw, 3rem) 1rem 4rem;
	}

	.page-header {
		display: flex;
		align-items: flex-start;
		justify-content: space-between;
		gap: 1rem;
		margin-bottom: 1.5rem;
	}

	.eyebrow {
		margin: 0 0 0.2rem;
		font-size: 0.75rem;
		font-weight: 700;
		letter-spacing: 0.12em;
		text-transform: uppercase;
		color: #6366f1;
	}

	h1 {
		margin: 0;
		font-size: clamp(1.8rem, 5vw, 2.6rem);
		letter-spacing: -0.03em;
		color: #18181b;
	}

	.subtitle {
		margin: 0.25rem 0 0;
		color: #71717a;
		font-size: 0.9rem;
	}

	.refresh {
		padding: 0.5rem 0.8rem;
		border: 1px solid #d4d4d8;
		border-radius: 0.55rem;
		background: #fff;
		color: #3f3f46;
		font: inherit;
		font-size: 0.82rem;
		font-weight: 600;
		cursor: pointer;
	}

	.refresh:hover:not(:disabled) {
		border-color: #a1a1aa;
	}

	.refresh:disabled {
		opacity: 0.6;
		cursor: wait;
	}

	.composer {
		margin-bottom: 1rem;
	}

	.board {
		display: flex;
		flex-direction: column;
		gap: 0.75rem;
	}
</style>
