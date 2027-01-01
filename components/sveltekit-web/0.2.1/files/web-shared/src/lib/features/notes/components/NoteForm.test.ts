import { fireEvent, render, screen } from '@testing-library/svelte';
import { describe, expect, it, vi } from 'vitest';
import NoteForm from './NoteForm.svelte';

describe('NoteForm', () => {
	it('submits the entered title and body', async () => {
		const onsubmit = vi.fn(async () => {});
		render(NoteForm, { props: { submitLabel: 'Create note', onsubmit } });

		await fireEvent.input(screen.getByLabelText('Title'), { target: { value: 'Shopping' } });
		await fireEvent.input(screen.getByLabelText('Body'), { target: { value: 'Eggs and rice' } });
		await fireEvent.click(screen.getByRole('button', { name: 'Create note' }));

		expect(onsubmit).toHaveBeenCalledWith({ title: 'Shopping', body: 'Eggs and rice' });
	});

	it('shows a validation message and does not submit without a title', async () => {
		const onsubmit = vi.fn(async () => {});
		render(NoteForm, { props: { submitLabel: 'Create note', onsubmit } });

		await fireEvent.click(screen.getByRole('button', { name: 'Create note' }));

		const alert = await screen.findByRole('alert');
		expect(alert.textContent).toContain('Title is required.');
		expect(onsubmit).not.toHaveBeenCalled();
	});
});
