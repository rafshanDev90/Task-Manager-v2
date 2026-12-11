<script lang="ts">
	import { tasksStore } from '#lib/stores/tasks.svelte.ts';
	import Button from './ui/Button.svelte';
	import Input from './ui/Input.svelte';
	import Textarea from './ui/Textarea.svelte';

	let title = $state('');
	let notes = $state('');
	let dueAt = $state('');
	let submitting = $state(false);

	async function submit(event: SubmitEvent) {
		event.preventDefault();

		const trimmed = title.trim();
		if (!trimmed || submitting) return;

		submitting = true;
		await tasksStore.create({
			title: trimmed,
			notes: notes.trim() ? notes.trim() : null,
			due_at: dueAt ? new Date(dueAt).toISOString() : null
		});
		submitting = false;

		if (!tasksStore.error) {
			title = '';
			notes = '';
			dueAt = '';
		}
	}
</script>

<form class="create-form" onsubmit={submit}>
	<div class="row">
		<Input
			label="New task"
			placeholder="What needs to get done?"
			bind:value={title}
			required
			maxlength={200}
			disabled={submitting}
		/>
		<Button type="submit" disabled={submitting || !title.trim()}>
			{submitting ? 'Adding…' : 'Add task'}
		</Button>
	</div>
	<div class="row secondary">
		<Textarea
			label="Notes (optional)"
			placeholder="Any details worth remembering"
			rows={2}
			bind:value={notes}
			disabled={submitting}
		/>
		<Input label="Due date (optional)" type="datetime-local" bind:value={dueAt} disabled={submitting} />
	</div>
</form>

<style>
	.create-form {
		display: flex;
		flex-direction: column;
		gap: 0.75rem;
		padding: 1rem;
		border: 1px solid #e4e4e7;
		border-radius: 0.9rem;
		background: #fff;
		box-shadow: 0 8px 24px rgb(15 23 42 / 4%);
	}

	.row {
		display: grid;
		grid-template-columns: 1fr auto;
		gap: 0.75rem;
		align-items: end;
	}

	.secondary {
		grid-template-columns: 1fr minmax(12rem, 0.45fr);
	}

	@media (max-width: 640px) {
		.row,
		.secondary {
			grid-template-columns: 1fr;
		}
	}
</style>
