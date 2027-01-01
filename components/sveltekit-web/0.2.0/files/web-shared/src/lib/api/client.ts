/**
 * Typed fetch wrapper for the same-origin Axum API.
 *
 * Every response body is treated as `unknown` and passed through a shape
 * guard before it is trusted — network data is never cast with `as`, so a
 * drift between the Rust DTOs and the generated TypeScript types fails
 * loudly here instead of corrupting UI state. Errors use the RFC 9457
 * `application/problem+json` shape the API returns.
 */

/** One field-level validation failure from a problem response. */
export interface FieldError {
	field: string;
	message: string;
}

/** An API failure: either a problem+json response or a local shape/network error. */
export class ApiError extends Error {
	readonly status: number;
	readonly code: string;
	readonly detail: string | undefined;
	readonly correlationId: string | undefined;
	readonly fieldErrors: FieldError[];

	constructor(options: {
		status: number;
		code: string;
		title: string;
		detail?: string;
		correlationId?: string;
		fieldErrors?: FieldError[];
	}) {
		super(options.title);
		this.name = 'ApiError';
		this.status = options.status;
		this.code = options.code;
		this.detail = options.detail;
		this.correlationId = options.correlationId;
		this.fieldErrors = options.fieldErrors ?? [];
	}
}

function isRecord(value: unknown): value is Record<string, unknown> {
	return typeof value === 'object' && value !== null && !Array.isArray(value);
}

function invalidResponse(what: string): ApiError {
	return new ApiError({
		status: 0,
		code: 'invalid_response',
		title: `Unexpected response shape: ${what}`
	});
}

/** Read a required string field from an unknown record, or throw. */
export function expectString(record: Record<string, unknown>, field: string): string {
	const value = record[field];
	if (typeof value !== 'string') {
		throw invalidResponse(`expected string field "${field}"`);
	}
	return value;
}

/** Narrow unknown JSON to a record, or throw an ApiError. */
export function expectRecord(data: unknown, what: string): Record<string, unknown> {
	if (!isRecord(data)) {
		throw invalidResponse(`expected object for ${what}`);
	}
	return data;
}

function parseFieldErrors(value: unknown): FieldError[] {
	if (!Array.isArray(value)) return [];
	const errors: FieldError[] = [];
	for (const entry of value) {
		if (isRecord(entry) && typeof entry.field === 'string' && typeof entry.message === 'string') {
			errors.push({ field: entry.field, message: entry.message });
		}
	}
	return errors;
}

async function toApiError(response: Response): Promise<ApiError> {
	let data: unknown;
	try {
		data = await response.json();
	} catch {
		data = undefined;
	}
	if (isRecord(data) && typeof data.title === 'string') {
		return new ApiError({
			status: typeof data.status === 'number' ? data.status : response.status,
			code: typeof data.code === 'string' ? data.code : 'unknown_error',
			title: data.title,
			...(typeof data.detail === 'string' ? { detail: data.detail } : {}),
			...(typeof data.correlation_id === 'string' ? { correlationId: data.correlation_id } : {}),
			fieldErrors: parseFieldErrors(data.errors)
		});
	}
	return new ApiError({
		status: response.status,
		code: 'unknown_error',
		title: `Request failed with status ${response.status}`
	});
}

async function send(path: string, init: RequestInit): Promise<Response> {
	const headers = new Headers(init.headers);
	headers.set('accept', 'application/json');
	if (init.body !== undefined) {
		headers.set('content-type', 'application/json');
	}
	let response: Response;
	try {
		response = await fetch(path, { ...init, headers, credentials: 'same-origin' });
	} catch {
		throw new ApiError({
			status: 0,
			code: 'network_error',
			title: 'Could not reach the server'
		});
	}
	if (!response.ok) {
		throw await toApiError(response);
	}
	return response;
}

/**
 * Call the API and parse the JSON body with `parse`, a shape guard that
 * turns `unknown` into `T` or throws an ApiError.
 */
export async function apiRequest<T>(
	path: string,
	parse: (data: unknown) => T,
	init: RequestInit = {}
): Promise<T> {
	const response = await send(path, init);
	let data: unknown;
	try {
		data = await response.json();
	} catch {
		throw invalidResponse('body is not JSON');
	}
	return parse(data);
}

/** Call the API where success has no body (e.g. DELETE returning 204). */
export async function apiRequestVoid(path: string, init: RequestInit = {}): Promise<void> {
	await send(path, init);
}
