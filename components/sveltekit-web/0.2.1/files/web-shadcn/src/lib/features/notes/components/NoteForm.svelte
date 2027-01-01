<script lang="ts">
	import { Button } from '#lib/components/ui/button/index.ts';
	import { Input } from '#lib/components/ui/input/index.ts';
	import { Textarea } from '#lib/components/ui/textarea/index.ts';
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

<form class="flex flex-col gap-4" onsubmit={handleSubmit} novalidate>
	<div class="flex flex-col gap-2">
		<label class="text-sm font-medium" for="note-title">Title</label>
		<Input
			id="note-title"
			name="title"
			placeholder="Note title"
			bind:value={title}
			aria-invalid={error !== undefined}
		/>
	</div>
	<div class="flex flex-col gap-2">
		<label class="text-sm font-medium" for="note-body">Body</label>
		<Textarea
			id="note-body"
			name="body"
			placeholder="Write something…"
			rows={5}
			bind:value={body}
		/>
	</div>
	{#if error}
		<p role="alert" class="text-sm text-destructive">{error}</p>
	{/if}
	<div>
		<Button type="submit" disabled={submitting}>{submitLabel}</Button>
	</div>
</form>
