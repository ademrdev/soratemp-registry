<script lang="ts">
	import { resolve } from '$app/paths';
	import type { Note } from '../types/note.ts';
	import {
		Card,
		CardContent,
		CardDescription,
		CardHeader,
		CardTitle
	} from '#lib/components/ui/card/index.ts';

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
	<p class="text-sm text-muted-foreground">No notes yet. Create the first one above.</p>
{:else}
	<ul class="flex flex-col gap-4">
		{#each notes as note (note.id)}
			<li>
				<a
					href={resolve('/notes/[id]', { id: note.id })}
					class="block rounded-xl focus-visible:ring-[3px] focus-visible:ring-ring/50 focus-visible:outline-none"
				>
					<Card class="transition-shadow hover:shadow-md">
						<CardHeader>
							<CardTitle>{note.title}</CardTitle>
							<CardDescription>Updated {formatDate(note.updated_at)}</CardDescription>
						</CardHeader>
						{#if note.body}
							<CardContent>
								<p class="line-clamp-3 text-sm whitespace-pre-wrap">{note.body}</p>
							</CardContent>
						{/if}
					</Card>
				</a>
			</li>
		{/each}
	</ul>
{/if}
