<script lang="ts">
	// Thin route: composition only. The id comes from the URL; data
	// loading and state live in the notes feature
	// (`src/lib/features/notes/`).
	import NoteDetail from '#lib/features/notes/components/NoteDetail.svelte';
	import { page } from '$app/state';

	const id = $derived(page.params.id);
</script>

{#if id !== undefined}
	<NoteDetail {id} />
{/if}
