<script lang="ts">
	// Single-note page: load, edit and delete one note. Data loading and
	// state live in the feature; the route
	// (`src/routes/notes/[id]/+page.svelte`) only passes the id from the
	// URL and composes this component.
	import { Button, buttonVariants } from '#lib/components/ui/button/index.ts';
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

<div class="flex flex-col gap-6">
	<div>
		<a href={resolve('/')} class={buttonVariants({ variant: 'ghost', size: 'sm' })}>← All notes</a>
	</div>

	{#if loadError}
		<p role="alert" class="text-sm text-destructive">{loadError}</p>
	{:else if note === undefined}
		<p class="text-sm text-muted-foreground">Loading note…</p>
	{:else}
		<h1 class="text-2xl font-semibold tracking-tight">{note.title}</h1>
		{#key note.id + note.updated_at}
			<NoteForm
				initialTitle={note.title}
				initialBody={note.body}
				submitLabel="Save changes"
				onsubmit={handleUpdate}
			/>
		{/key}
		<div class="border-t pt-6">
			<Button variant="destructive" disabled={deleting} onclick={handleDelete}>Delete note</Button>
		</div>
	{/if}
</div>
