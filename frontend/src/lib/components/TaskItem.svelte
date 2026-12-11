<script lang="ts">
	import { tasksStore } from '#lib/stores/tasks.svelte.ts';
	import type { Task, TaskStatus } from '#lib/types/task.ts';
	import Button from './ui/Button.svelte';
	import Input from './ui/Input.svelte';
	import Modal from './ui/Modal.svelte';
	import Textarea from './ui/Textarea.svelte';

	let { task }: { task: Task } = $props();

	let editing = $state(false);
	let draftTitle = $state('');
	let draftNotes = $state('');
	let draftDueAt = $state('');
	let draftStatus = $state<TaskStatus>('open');

	const pending = $derived(tasksStore.isPending(task.id));
	const isDone = $derived(task.status === 'done');

	function toDateTimeLocal(value: string | null): string {
		if (!value) return '';

		const date = new Date(value);
		if (Number.isNaN(date.getTime())) return '';

		const local = new Date(date.getTime() - date.getTimezoneOffset() * 60_000);
		return local.toISOString().slice(0, 16);
	}

	function fromDateTimeLocal(value: string): string | null {
		return value ? new Date(value).toISOString() : null;
	}

	function openEdit(): void {
		draftTitle = task.title;
		draftNotes = task.notes ?? '';
		draftDueAt = toDateTimeLocal(task.due_at);
		draftStatus = task.status;
		editing = true;
	}

	async function save(event: SubmitEvent): Promise<void> {
		event.preventDefault();

		const title = draftTitle.trim();
		if (!title || pending) return;

		await tasksStore.update(task.id, {
			title,
			notes: draftNotes.trim() ? draftNotes.trim() : null,
			due_at: fromDateTimeLocal(draftDueAt),
			status: draftStatus
		});
		editing = false;
	}
</script>

<article class="task" class:done={isDone} class:pending>
	<button
		class="check"
		type="button"
		aria-label={isDone ? 'Mark task as open' : 'Mark task as done'}
		disabled={pending}
		onclick={() => void tasksStore.toggleStatus(task.id)}
	>
		{#if isDone}
			<svg viewBox="0 0 16 16" aria-hidden="true">
				<path d="M3 8.5 6.2 11.5 13 4.5" fill="none" stroke="currentColor" stroke-width="2" />
			</svg>
		{/if}
	</button>

	<div class="body">
		<h3>{task.title}</h3>
		{#if task.notes}
			<p class="notes">{task.notes}</p>
		{/if}
		<div class="meta">
			<span class="status {task.status}">{task.status}</span>
			{#if task.due_at}
				<span>Due {new Date(task.due_at).toLocaleString()}</span>
			{/if}
			{#if pending}
				<span class="saving">Saving…</span>
			{/if}
		</div>
	</div>

	<div class="actions">
		<Button variant="ghost" size="sm" disabled={pending} onclick={openEdit}>Edit</Button>
		<Button
			variant="danger"
			size="sm"
			disabled={pending}
			onclick={() => void tasksStore.remove(task.id)}
		>
			Delete
		</Button>
	</div>
</article>

<Modal open={editing} title="Edit task" onclose={() => (editing = false)}>
	<form class="edit-form" onsubmit={save}>
		<Input label="Title" bind:value={draftTitle} required maxlength={200} disabled={pending} />
		<Textarea label="Notes" bind:value={draftNotes} rows={3} disabled={pending} />
		<label class="field">
			<span class="field-label">Status</span>
			<select class="field-input" bind:value={draftStatus} disabled={pending}>
				<option value="open">Open</option>
				<option value="done">Done</option>
				<option value="archived">Archived</option>
			</select>
		</label>
		<Input label="Due date" type="datetime-local" bind:value={draftDueAt} disabled={pending} />
		<div class="form-actions">
			<Button variant="secondary" onclick={() => (editing = false)}>Cancel</Button>
			<Button type="submit" disabled={pending}>Save changes</Button>
		</div>
	</form>
</Modal>

<style>
	.task {
		display: grid;
		grid-template-columns: auto 1fr auto;
		gap: 0.85rem;
		align-items: start;
		padding: 0.9rem 1rem;
		border: 1px solid #e4e4e7;
		border-radius: 0.8rem;
		background: #fff;
		transition: border-color 120ms ease;
	}

	.task:hover {
		border-color: #c7d2fe;
	}

	.task.pending {
		opacity: 0.75;
	}

	.check {
		display: grid;
		place-items: center;
		width: 1.5rem;
		height: 1.5rem;
		margin-top: 0.1rem;
		border: 1.5px solid #a1a1aa;
		border-radius: 999px;
		background: #fff;
		color: #fff;
		cursor: pointer;
		padding: 0;
	}

	.check:hover:not(:disabled) {
		border-color: #6366f1;
	}

	.done .check {
		border-color: #4f46e5;
		background: #4f46e5;
	}

	.check svg {
		width: 0.85rem;
		height: 0.85rem;
	}

	.body h3 {
		margin: 0;
		font-size: 0.98rem;
		font-weight: 600;
		color: #18181b;
	}

	.done .body h3 {
		color: #71717a;
		text-decoration: line-through;
	}

	.notes {
		margin: 0.25rem 0 0;
		color: #52525b;
		font-size: 0.88rem;
		white-space: pre-wrap;
	}

	.meta {
		display: flex;
		flex-wrap: wrap;
		align-items: center;
		gap: 0.5rem;
		margin-top: 0.45rem;
		font-size: 0.75rem;
		color: #71717a;
	}

	.status {
		border-radius: 999px;
		padding: 0.1rem 0.5rem;
		font-weight: 600;
		text-transform: capitalize;
		background: #f4f4f5;
	}

	.status.open {
		background: #e0e7ff;
		color: #3730a3;
	}

	.status.done {
		background: #dcfce7;
		color: #166534;
	}

	.status.archived {
		background: #fef3c7;
		color: #92400e;
	}

	.saving {
		color: #6366f1;
	}

	.actions {
		display: flex;
		gap: 0.25rem;
	}

	.edit-form {
		display: flex;
		flex-direction: column;
		gap: 0.85rem;
	}

	.field {
		display: flex;
		flex-direction: column;
		gap: 0.3rem;
	}

	.field-label {
		font-size: 0.8rem;
		font-weight: 600;
		color: #52525b;
	}

	.field-input {
		width: 100%;
		padding: 0.55rem 0.7rem;
		border: 1px solid #d4d4d8;
		border-radius: 0.55rem;
		background: #fff;
		color: #18181b;
		font: inherit;
	}

	.form-actions {
		display: flex;
		justify-content: flex-end;
		gap: 0.5rem;
		margin-top: 0.25rem;
	}

	@media (max-width: 640px) {
		.task {
			grid-template-columns: auto 1fr;
		}

		.actions {
			grid-column: 2;
			justify-content: flex-end;
		}
	}
</style>
