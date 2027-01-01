import { afterEach, describe, expect, it, vi } from 'vitest';
import { ApiError, apiRequest, apiRequestVoid, expectRecord, expectString } from './client.ts';

// Core-client tests stay feature-agnostic: they exercise the typed fetch
// wrapper itself, not any one feature's endpoints (those live with the
// feature, e.g. `src/lib/features/notes/api/notes.test.ts`).

interface Widget {
	id: string;
	name: string;
}

function parseWidget(data: unknown): Widget {
	const record = expectRecord(data, 'Widget');
	return { id: expectString(record, 'id'), name: expectString(record, 'name') };
}

function jsonResponse(body: unknown, init: ResponseInit = {}): Response {
	return new Response(JSON.stringify(body), {
		status: 200,
		headers: { 'content-type': 'application/json' },
		...init
	});
}

afterEach(() => {
	vi.unstubAllGlobals();
});

describe('api client', () => {
	it('parses a successful response through the shape guard', async () => {
		const fetchMock = vi.fn(async () => jsonResponse({ id: 'w-1', name: 'First' }));
		vi.stubGlobal('fetch', fetchMock);

		await expect(apiRequest('/api/widgets/w-1', parseWidget)).resolves.toEqual({
			id: 'w-1',
			name: 'First'
		});
		expect(fetchMock).toHaveBeenCalledWith(
			'/api/widgets/w-1',
			expect.objectContaining({ credentials: 'same-origin' })
		);
	});

	it('maps a problem+json error to ApiError with field errors', async () => {
		vi.stubGlobal(
			'fetch',
			vi.fn(async () =>
				jsonResponse(
					{
						type: 'about:blank',
						title: 'Validation failed',
						status: 422,
						detail: 'One field is invalid',
						code: 'validation_failed',
						correlation_id: 'corr-123',
						errors: [{ field: 'title', message: 'must not be empty' }]
					},
					{ status: 422, headers: { 'content-type': 'application/problem+json' } }
				)
			)
		);

		const failure = await apiRequest('/api/widgets', parseWidget, {
			method: 'POST',
			body: JSON.stringify({ title: '', body: '' })
		}).catch((cause: unknown) => cause);
		expect(failure).toBeInstanceOf(ApiError);
		const apiError = failure as ApiError;
		expect(apiError.status).toBe(422);
		expect(apiError.code).toBe('validation_failed');
		expect(apiError.message).toBe('Validation failed');
		expect(apiError.detail).toBe('One field is invalid');
		expect(apiError.correlationId).toBe('corr-123');
		expect(apiError.fieldErrors).toEqual([{ field: 'title', message: 'must not be empty' }]);
	});

	it('rejects a response whose shape does not match the guard', async () => {
		vi.stubGlobal(
			'fetch',
			vi.fn(async () => jsonResponse({ id: 42, name: 'Broken' }))
		);

		const failure = await apiRequest('/api/widgets/w-1', parseWidget).catch(
			(cause: unknown) => cause
		);
		expect(failure).toBeInstanceOf(ApiError);
		expect((failure as ApiError).code).toBe('invalid_response');
	});

	it('accepts a 204 with no body on a void request', async () => {
		vi.stubGlobal(
			'fetch',
			vi.fn(async () => new Response(null, { status: 204 }))
		);

		await expect(apiRequestVoid('/api/widgets/w-1', { method: 'DELETE' })).resolves.toBeUndefined();
	});

	it('maps a network failure to ApiError', async () => {
		vi.stubGlobal(
			'fetch',
			vi.fn(async () => {
				throw new TypeError('fetch failed');
			})
		);

		const failure = await apiRequest('/api/widgets/w-1', parseWidget).catch(
			(cause: unknown) => cause
		);
		expect(failure).toBeInstanceOf(ApiError);
		expect((failure as ApiError).code).toBe('network_error');
	});
});
