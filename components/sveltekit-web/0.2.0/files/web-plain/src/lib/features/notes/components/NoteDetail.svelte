<script lang="ts">
	// Single-note page: load, edit and delete one note. Data loading and
	// state live in the feature; the route
	// (`src/routes/notes/[id]/+page.svelte`) only passes the id from the
	// URL and composes this component.
	import { goto } from '$app/navigation';
	import { resolve } from '$app/paths';
	import { deleteNote, getNote, updateNote } from '../api/notes.ts';
	import type { Note, NoteFormValues } from '../types/note.ts';
	import NoteForm from './NoteForm.svelte';

	interface Props {
		id: string;
	}

	let { id }: Props = $props();

	let note = $state<Note | undefined>(undefined);
	let loadError = $state<string | undefined>(undefined);
	let deleting = $state(false);

	// Runs on first render (including a deep-link reload served the SPA
	// shell) and again if the id in the URL changes.
	$effect(() => {
		const noteId = id;
		let cancelled = false;
		note = undefined;
		loadError = undefined;
		getNote(noteId)
			.then((loaded) => {
				if (!cancelled) note = loaded;
			})
			.catch((cause: unknown) => {
				if (!cancelled) {
					loadError = cause instanceof Error ? cause.message : 'Could not load this note.';
				}
			});
		return () => {
			cancelled = true;
		};
	});

	async function handleUpdate(values: NoteFormValues): Promise<void> {
		if (note === undefined) return;
		note = await updateNote(note.id, values);
	}

	async function handleDelete(): Promise<void> {
		if (note === undefined) return;
		deleting = true;
		try {
			await deleteNote(note.id);
			await goto(resolve('/'));
		} catch (cause) {
			loadError = cause instanceof Error ? cause.message : 'Could not delete this note.';
			deleting = false;
		}
	}
</script>

<svelte:head>
	<title>{note ? note.title : 'Note'}</title>
</svelte:head>

<div class="stack-lg">
	<div>
		<a href={resolve('/')} class="btn btn-ghost">← All notes</a>
	</div>

	{#if loadError}
		<p role="alert" class="error">{loadError}</p>
	{:else if note === undefined}
		<p class="muted">Loading note…</p>
	{:else}
		<h1 class="page-title">{note.title}</h1>
		{#key note.id + note.updated_at}
			<NoteForm
				initialTitle={note.title}
				initialBody={note.body}
				submitLabel="Save changes"
				onsubmit={handleUpdate}
			/>
		{/key}
		<div class="divider-top">
			<button class="btn btn-destructive" disabled={deleting} onclick={handleDelete}>
				Delete note
			</button>
		</div>
	{/if}
</div>
