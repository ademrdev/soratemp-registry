<script lang="ts">
	// Shared page shell (header, navigation, footer). Layout components
	// live here, separate from the shadcn-svelte ui primitives in
	// `src/lib/components/ui/`; the root route layout only composes this.
	import { getPublicConfig } from '#lib/api/config.ts';
	import { resolve } from '$app/paths';
	import { onMount } from 'svelte';
	import type { Snippet } from 'svelte';

	interface Props {
		children: Snippet;
	}

	let { children }: Props = $props();

	// The app name varies per deployment, so it comes from /api/config at
	// runtime rather than from the static build. The placeholder title in
	// app.html covers the brief moment before this resolves (and the case
	// where the API is unreachable, e.g. `vite preview` without a backend).
	let appName = $state('{{project_name}}');

	onMount(async () => {
		try {
			const config = await getPublicConfig();
			appName = config.app_name;
			document.title = config.app_name;
		} catch {
			// Keep the build-time placeholder; pages surface API errors.
		}
	});
</script>

<div class="mx-auto flex min-h-screen w-full max-w-3xl flex-col px-4">
	<header class="flex items-center justify-between border-b py-4">
		<a href={resolve('/')} class="text-lg font-semibold tracking-tight">{appName}</a>
		<nav class="flex gap-4 text-sm">
			<a href={resolve('/')} class="text-muted-foreground transition-colors hover:text-foreground">
				Notes
			</a>
		</nav>
	</header>
	<main class="flex-1 py-8">
		{@render children()}
	</main>
	<footer class="border-t py-4 text-sm text-muted-foreground">
		Built with Rust, Axum and SvelteKit.
	</footer>
</div>
