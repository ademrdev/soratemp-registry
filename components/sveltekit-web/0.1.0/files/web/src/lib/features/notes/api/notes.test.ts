import { afterEach, describe, expect, it, vi } from 'vitest';
import { ApiError } from '#lib/api/client.ts';
import { createNote, deleteNote, listNotes } from './notes.ts';

const note = {
	id: 'note-1',
	title: 'First',
	body: 'Hello',
	created_at: '2026-12-31T00:00:00Z',
	updated_at: '2026-12-31T00:00:00Z'
};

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

describe('notes api', () => {
	it('parses a successful notes list response', async () => {
		const fetchMock = vi.fn(async () => jsonResponse([note]));
		vi.stubGlobal('fetch', fetchMock);

		await expect(listNotes()).resolves.toEqual([note]);
		expect(fetchMock).toHaveBeenCalledWith(
			'/api/notes',
			expect.objectContaining({ credentials: 'same-origin' })
		);
	});

	it('sends JSON and parses the created note', async () => {
		const fetchMock = vi.fn(async (_input: string, _init?: RequestInit) =>
			jsonResponse(note, { status: 201 })
		);
		vi.stubGlobal('fetch', fetchMock);

		await expect(createNote({ title: 'First', body: 'Hello' })).resolves.toEqual(note);
		const init = fetchMock.mock.calls[0]?.[1];
		expect(init?.method).toBe('POST');
		expect(init?.body).toBe(JSON.stringify({ title: 'First', body: 'Hello' }));
	});

	it('rejects a response whose shape does not match Note', async () => {
		vi.stubGlobal(
			'fetch',
			vi.fn(async () => jsonResponse([{ id: 42, title: 'Broken' }]))
		);

		const failure = await listNotes().catch((cause: unknown) => cause);
		expect(failure).toBeInstanceOf(ApiError);
		expect((failure as ApiError).code).toBe('invalid_response');
	});

	it('accepts a 204 with no body on delete', async () => {
		vi.stubGlobal(
			'fetch',
			vi.fn(async () => new Response(null, { status: 204 }))
		);

		await expect(deleteNote('note-1')).resolves.toBeUndefined();
	});
});
