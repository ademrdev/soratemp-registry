<script lang="ts">
	// Thin root layout: global CSS plus the shared app shell. Layout
	// markup and runtime-config loading live in
	// `src/lib/components/layout/AppShell.svelte`.
	import '../app.css';
	import AppShell from '#lib/components/layout/AppShell.svelte';
	import type { Snippet } from 'svelte';

	interface Props {
		children: Snippet;
	}

	let { children }: Props = $props();
</script>

<AppShell>
	{@render children()}
</AppShell>
