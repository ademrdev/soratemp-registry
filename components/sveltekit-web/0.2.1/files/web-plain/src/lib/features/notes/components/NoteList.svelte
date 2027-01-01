<script lang="ts">
	import { resolve } from '$app/paths';
	import type { Note } from '../types/note.ts';

	interface Props {
		notes: Note[];
	}

	let { notes }: Props = $props();

	function formatDate(iso: string): string {
		const date = new Date(iso);
		return Number.isNaN(date.getTime()) ? iso : date.toLocaleString();
	}
</script>

{#if notes.length === 0}
	<p class="muted">No notes yet. Create the first one above.</p>
{:else}
	<ul class="note-list">
		{#each notes as note (note.id)}
			<li>
				<a href={resolve('/notes/[id]', { id: note.id })} class="note-card-link">
					<div class="note-card">
						<p class="note-card-title">{note.title}</p>
						<p class="note-card-meta">Updated {formatDate(note.updated_at)}</p>
						{#if note.body}
							<p class="note-card-body">{note.body}</p>
						{/if}
					</div>
				</a>
			</li>
		{/each}
	</ul>
{/if}
