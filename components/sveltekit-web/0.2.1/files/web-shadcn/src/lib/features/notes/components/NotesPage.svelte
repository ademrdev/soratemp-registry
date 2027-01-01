<script lang="ts">
	// Notes home page: create form plus list. Data loading and state live
	// in the feature; the route (`src/routes/+page.svelte`) only composes
	// this component.
	import { createNote, listNotes } from '../api/notes.ts';
	import type { Note, NoteFormValues } from '../types/note.ts';
	import NoteForm from './NoteForm.svelte';
	import NoteList from './NoteList.svelte';
	import { onMount } from 'svelte';

	let notes = $state<Note[]>([]);
	let loading = $state(true);
	let loadError = $state<string | undefined>(undefined);
	// Remounts the create form after a successful submit so it clears.
	let formKey = $state(0);

	async function load(): Promise<void> {
		loading = true;
		loadError = undefined;
		try {
			notes = await listNotes();
		} catch (cause) {
			loadError = cause instanceof Error ? cause.message : 'Could not load notes.';
		} finally {
			loading = false;
		}
	}

	onMount(load);

	async function handleCreate(values: NoteFormValues): Promise<void> {
		const created = await createNote(values);
		notes = [created, ...notes];
		formKey += 1;
	}
</script>

<svelte:head>
	<title>Notes</title>
</svelte:head>

<div class="flex flex-col gap-8">
	<section class="flex flex-col gap-4">
		<h1 class="text-2xl font-semibold tracking-tight">Notes</h1>
		{#key formKey}
			<NoteForm submitLabel="Create note" onsubmit={handleCreate} />
		{/key}
	</section>

	<section aria-label="Your notes">
		{#if loading}
			<p class="text-sm text-muted-foreground">Loading notes…</p>
		{:else if loadError}
			<p role="alert" class="text-sm text-destructive">{loadError}</p>
		{:else}
			<NoteList {notes} />
		{/if}
	</section>
</div>
