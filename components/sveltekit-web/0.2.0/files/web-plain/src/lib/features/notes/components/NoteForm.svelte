<script lang="ts">
	import type { NoteFormValues } from '../types/note.ts';

	interface Props {
		initialTitle?: string;
		initialBody?: string;
		submitLabel: string;
		onsubmit: (values: NoteFormValues) => Promise<void>;
	}

	let { initialTitle = '', initialBody = '', submitLabel, onsubmit }: Props = $props();

	// Initial values seed the form once; the parent remounts (via {#key})
	// when a different note is loaded, so no effect syncing is needed.
	// svelte-ignore state_referenced_locally
	let title = $state(initialTitle);
	// svelte-ignore state_referenced_locally
	let body = $state(initialBody);
	let error = $state<string | undefined>(undefined);
	let submitting = $state(false);

	async function handleSubmit(event: SubmitEvent): Promise<void> {
		event.preventDefault();
		if (title.trim() === '') {
			error = 'Title is required.';
			return;
		}
		error = undefined;
		submitting = true;
		try {
			await onsubmit({ title: title.trim(), body });
		} catch (cause) {
			error = cause instanceof Error ? cause.message : 'Something went wrong.';
		} finally {
			submitting = false;
		}
	}
</script>

<form class="stack-sm" onsubmit={handleSubmit} novalidate>
	<div class="field">
		<label for="note-title">Title</label>
		<input
			class="input"
			id="note-title"
			name="title"
			placeholder="Note title"
			bind:value={title}
			aria-invalid={error !== undefined}
		/>
	</div>
	<div class="field">
		<label for="note-body">Body</label>
		<textarea
			class="textarea"
			id="note-body"
			name="body"
			placeholder="Write something…"
			rows={5}
			bind:value={body}></textarea>
	</div>
	{#if error}
		<p role="alert" class="error">{error}</p>
	{/if}
	<div>
		<button class="btn" type="submit" disabled={submitting}>{submitLabel}</button>
	</div>
</form>
