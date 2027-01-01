<script lang="ts">
	// Shared page shell (header, navigation, footer). Plain-CSS
	// variant (ui = "plain"): semantic classes from `src/app.css`,
	// no component library. The root route layout only composes this.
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
	let appName = $state('full-plain');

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

<div class="shell">
	<header class="shell-header">
		<a href={resolve('/')} class="shell-title">{appName}</a>
		<nav class="shell-nav">
			<a href={resolve('/')}>Notes</a>
		</nav>
	</header>
	<main class="shell-main">
		{@render children()}
	</main>
	<footer class="shell-footer">Built with Rust, Axum and SvelteKit.</footer>
</div>
