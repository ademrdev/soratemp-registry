/**
 * Notes endpoint functions — part of the removable notes example slice.
 * Delete `src/lib/features/notes/` together with the notes routes; the
 * shared client in `src/lib/api/` and the generated DTOs stay.
 */
import {
	ApiError,
	apiRequest,
	apiRequestVoid,
	expectRecord,
	expectString
} from '#lib/api/client.ts';
import type { CreateNoteInput, Note, UpdateNoteInput } from '../types/note.ts';

/** Shape guard: unknown JSON -> Note, throwing ApiError on mismatch. */
export function parseNote(data: unknown): Note {
	const record = expectRecord(data, 'Note');
	return {
		id: expectString(record, 'id'),
		title: expectString(record, 'title'),
		body: expectString(record, 'body'),
		created_at: expectString(record, 'created_at'),
		updated_at: expectString(record, 'updated_at')
	};
}

function parseNoteList(data: unknown): Note[] {
	if (!Array.isArray(data)) {
		throw new ApiError({
			status: 0,
			code: 'invalid_response',
			title: 'Unexpected response shape: expected array of Note'
		});
	}
	return data.map(parseNote);
}

export function listNotes(): Promise<Note[]> {
	return apiRequest('/api/notes', parseNoteList);
}

export function getNote(id: string): Promise<Note> {
	return apiRequest(`/api/notes/${encodeURIComponent(id)}`, parseNote);
}

export function createNote(input: CreateNoteInput): Promise<Note> {
	return apiRequest('/api/notes', parseNote, {
		method: 'POST',
		body: JSON.stringify(input)
	});
}

export function updateNote(id: string, input: UpdateNoteInput): Promise<Note> {
	return apiRequest(`/api/notes/${encodeURIComponent(id)}`, parseNote, {
		method: 'PUT',
		body: JSON.stringify(input)
	});
}

export function deleteNote(id: string): Promise<void> {
	return apiRequestVoid(`/api/notes/${encodeURIComponent(id)}`, { method: 'DELETE' });
}
