import { ApiClientError, createTask, deleteTask, listTasks, patchTask } from '#lib/api/tasks.ts';
import type { ApiErrorBody, NewTask, Task, TaskPatch, TaskStatus } from '#lib/types/task.ts';

const PAGE_SIZE = 100;
const MAX_PAGES = 50;
const TEMP_USER_ID = 'local';

export type StatusFilter = TaskStatus | 'all';

function applyPatch(task: Task, patch: TaskPatch): Task {
	const next: Task = { ...task, updated_at: new Date().toISOString() };

	if (patch.title !== undefined) next.title = patch.title;
	if (patch.status !== undefined) next.status = patch.status;
	// `in` distinguishes an explicit null (clear) from an omitted field.
	if ('notes' in patch) next.notes = patch.notes ?? null;
	if ('due_at' in patch) next.due_at = patch.due_at ?? null;

	return next;
}

function toErrorBody(error: unknown): ApiErrorBody {
	if (error instanceof ApiClientError) {
		return {
			error: error.code === 'network' ? 'internal' : error.code,
			message: error.message
		};
	}

	return {
		error: 'internal',
		message: error instanceof Error ? error.message : 'Something went wrong.'
	};
}

class TaskStore {
	tasks = $state<Task[]>([]);
	pendingIds = $state<string[]>([]);
	statusFilter = $state<StatusFilter>('all');
	loading = $state(false);
	error = $state<ApiErrorBody | null>(null);

	visibleTasks = $derived(
		this.statusFilter === 'all'
			? this.tasks
			: this.tasks.filter((task) => task.status === this.statusFilter)
	);

	isPending(id: string): boolean {
		return this.pendingIds.includes(id);
	}

	setFilter(filter: StatusFilter): void {
		this.statusFilter = filter;
	}

	clearError(): void {
		this.error = null;
	}

	/** Fetches every page of tasks and replaces the local cache. */
	async load(): Promise<void> {
		if (this.loading) return;

		this.loading = true;
		this.error = null;

		try {
			const all: Task[] = [];
			let cursor: string | undefined;

			for (let page = 0; page < MAX_PAGES; page += 1) {
				const batch = await listTasks({ cursor, limit: PAGE_SIZE });
				all.push(...batch);

				if (batch.length < PAGE_SIZE) break;
				cursor = batch[batch.length - 1].id;
			}

			this.tasks = all;
		} catch (error) {
			this.error = toErrorBody(error);
		} finally {
			this.loading = false;
		}
	}

	/** Optimistically inserts a task, then reconciles with the server copy. */
	async create(input: NewTask): Promise<void> {
		const now = new Date().toISOString();
		const tempId = `temp-${crypto.randomUUID()}`;
		const optimistic: Task = {
			id: tempId,
			user_id: TEMP_USER_ID,
			title: input.title,
			notes: input.notes ?? null,
			status: input.status ?? 'open',
			due_at: input.due_at ?? null,
			created_at: now,
			updated_at: now
		};

		this.error = null;
		this.tasks = [optimistic, ...this.tasks];
		this.markPending(tempId);

		try {
			const created = await createTask(input);
			this.tasks = this.tasks.map((task) => (task.id === tempId ? created : task));
		} catch (error) {
			this.tasks = this.tasks.filter((task) => task.id !== tempId);
			this.error = toErrorBody(error);
		} finally {
			this.clearPending(tempId);
		}
	}

	/** Applies a patch immediately and rolls it back if the request fails. */
	async update(id: string, patch: TaskPatch): Promise<void> {
		if (this.isPending(id)) return;

		const task = this.tasks.find((candidate) => candidate.id === id);
		if (!task) return;

		const previous: Task = { ...task };

		this.error = null;
		this.tasks = this.tasks.map((candidate) =>
			candidate.id === id ? applyPatch(candidate, patch) : candidate
		);
		this.markPending(id);

		try {
			const updated = await patchTask(id, patch);
			this.tasks = this.tasks.map((candidate) => (candidate.id === id ? updated : candidate));
		} catch (error) {
			this.tasks = this.tasks.map((candidate) => (candidate.id === id ? previous : candidate));
			this.error = toErrorBody(error);
		} finally {
			this.clearPending(id);
		}
	}

	async toggleStatus(id: string): Promise<void> {
		const task = this.tasks.find((candidate) => candidate.id === id);
		if (!task) return;

		await this.update(id, { status: task.status === 'done' ? 'open' : 'done' });
	}

	/** Removes a task immediately and restores it at its old index on failure. */
	async remove(id: string): Promise<void> {
		if (this.isPending(id)) return;

		const index = this.tasks.findIndex((candidate) => candidate.id === id);
		if (index === -1) return;

		const removed = this.tasks[index];

		this.error = null;
		this.tasks = this.tasks.filter((candidate) => candidate.id !== id);
		this.markPending(id);

		try {
			await deleteTask(id);
		} catch (error) {
			const restoreAt = Math.min(index, this.tasks.length);
			this.tasks = [
				...this.tasks.slice(0, restoreAt),
				removed,
				...this.tasks.slice(restoreAt)
			];
			this.error = toErrorBody(error);
		} finally {
			this.clearPending(id);
		}
	}

	private markPending(id: string): void {
		if (!this.pendingIds.includes(id)) {
			this.pendingIds = [...this.pendingIds, id];
		}
	}

	private clearPending(id: string): void {
		this.pendingIds = this.pendingIds.filter((pendingId) => pendingId !== id);
	}
}

export const tasksStore = new TaskStore();
