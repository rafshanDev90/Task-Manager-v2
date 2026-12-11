import { PUBLIC_API_BASE_URL } from '$app/env/public';
import type { ApiErrorBody, ApiErrorCode, NewTask, Task, TaskPatch, TaskStatus } from '#lib/types/task.ts';

const BASE_URL = PUBLIC_API_BASE_URL.replace(/\/$/, '');

/** Error thrown by every function in this module. */
export class ApiClientError extends Error {
	readonly status: number;
	readonly code: ApiErrorCode | 'network';

	constructor(message: string, status: number, code: ApiErrorCode | 'network') {
		super(message);
		this.name = 'ApiClientError';
		this.status = status;
		this.code = code;
	}
}

export interface ListTasksParams {
	status?: TaskStatus;
	cursor?: string;
	limit?: number;
}

async function request<T>(path: string, init: RequestInit = {}): Promise<T> {
	let response: Response;

	try {
		response = await fetch(`${BASE_URL}${path}`, init);
	} catch {
		throw new ApiClientError(
			'Could not reach the API server. Is the Rust backend running?',
			0,
			'network'
		);
	}

	if (!response.ok) {
		let body: ApiErrorBody | null = null;

		try {
			body = (await response.json()) as ApiErrorBody;
		} catch {
			// The server may return a non-JSON body (for example from a proxy).
		}

		throw new ApiClientError(
			body?.message ?? `Request failed with status ${response.status}.`,
			response.status,
			body?.error ?? 'internal'
		);
	}

	if (response.status === 204) {
		return undefined as T;
	}

	return (await response.json()) as T;
}

function jsonRequest(method: string, body: unknown): RequestInit {
	return {
		method,
		headers: {
			'Content-Type': 'application/json',
			Accept: 'application/json'
		},
		body: JSON.stringify(body)
	};
}

export function listTasks(params: ListTasksParams = {}): Promise<Task[]> {
	const search = new URLSearchParams();

	if (params.status) search.set('status', params.status);
	if (params.cursor) search.set('cursor', params.cursor);
	if (params.limit !== undefined) search.set('limit', String(params.limit));

	const query = search.toString();

	return request<Task[]>(`/api/v1/tasks${query ? `?${query}` : ''}`);
}

export function createTask(input: NewTask): Promise<Task> {
	return request<Task>('/api/v1/tasks', jsonRequest('POST', input));
}

export function getTask(id: string): Promise<Task> {
	return request<Task>(`/api/v1/tasks/${encodeURIComponent(id)}`);
}

export function patchTask(id: string, patch: TaskPatch): Promise<Task> {
	return request<Task>(
		`/api/v1/tasks/${encodeURIComponent(id)}`,
		jsonRequest('PATCH', patch)
	);
}

export function deleteTask(id: string): Promise<void> {
	return request<void>(`/api/v1/tasks/${encodeURIComponent(id)}`, {
		method: 'DELETE'
	});
}
