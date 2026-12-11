export type TaskStatus = 'open' | 'done' | 'archived';

/** A task as returned by the Rust API. Dates are RFC 3339 strings. */
export interface Task {
	id: string;
	user_id: string;
	title: string;
	notes: string | null;
	status: TaskStatus;
	due_at: string | null;
	created_at: string;
	updated_at: string;
}

export interface NewTask {
	title: string;
	notes?: string | null;
	status?: TaskStatus;
	due_at?: string | null;
}

/**
 * Partial update. Omitted fields are left unchanged; an explicit `null` for
 * `notes` or `due_at` clears that field.
 */
export interface TaskPatch {
	title?: string;
	notes?: string | null;
	status?: TaskStatus;
	due_at?: string | null;
}

export type ApiErrorCode = 'not_found' | 'invalid_input' | 'conflict' | 'internal';

export interface ApiErrorBody {
	error: ApiErrorCode;
	message: string;
}
