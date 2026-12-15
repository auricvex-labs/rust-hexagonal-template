<script lang="ts">
	import { Moon, Sun } from 'phosphor-svelte';

	import Button from '$lib/components/Button.svelte';
	import About from '$lib/pages/About.svelte';
	import Home from '$lib/pages/Home.svelte';
	import { cn } from '$lib/utils';

	// Minimal history routing: enough to prove SPA deep-linking without
	// a router dependency. Add routes by extending this map; reach for a
	// router library only when nested layouts or params earn it.
	const routes = {
		'/': Home,
		'/about': About
	} as const;
	type RoutePath = keyof typeof routes;

	function currentPath(): RoutePath {
		return window.location.pathname in routes ? (window.location.pathname as RoutePath) : '/';
	}

	let path = $state<RoutePath>(currentPath());
	let dark = $state(document.documentElement.classList.contains('dark'));

	function navigate(event: MouseEvent, to: RoutePath) {
		event.preventDefault();
		if (to !== path) {
			history.pushState(null, '', to);
			path = to;
		}
	}

	function toggleTheme() {
		dark = !dark;
		document.documentElement.classList.toggle('dark', dark);
		try {
			localStorage.setItem('theme', dark ? 'dark' : 'light');
		} catch {
			// Storage unavailable (private mode): theme lasts this session.
		}
	}

	const Page = $derived(routes[path]);
</script>

<svelte:window onpopstate={() => (path = currentPath())} />

<div class="mx-auto flex min-h-dvh w-full max-w-3xl flex-col px-4 sm:px-6">
	<header class="flex items-center justify-between gap-4 py-4">
		<a href="/" onclick={(event) => navigate(event, '/')} class="font-bold tracking-tight">
			rust-hexagonal-template
		</a>
		<div class="flex items-center gap-1">
			<nav class="flex items-center gap-1" aria-label="Primary">
				<a
					href="/"
					onclick={(event) => navigate(event, '/')}
					class={cn(
						'rounded-md px-3 py-2 text-sm font-medium hover:bg-accent hover:text-accent-foreground',
						path === '/' && 'bg-accent text-accent-foreground'
					)}
					aria-current={path === '/' ? 'page' : undefined}
				>
					Home
				</a>
				<a
					href="/about"
					onclick={(event) => navigate(event, '/about')}
					class={cn(
						'rounded-md px-3 py-2 text-sm font-medium hover:bg-accent hover:text-accent-foreground',
						path === '/about' && 'bg-accent text-accent-foreground'
					)}
					aria-current={path === '/about' ? 'page' : undefined}
				>
					About
				</a>
			</nav>
			<Button
				variant="ghost"
				onclick={toggleTheme}
				aria-label={dark ? 'Switch to light theme' : 'Switch to dark theme'}
			>
				{#if dark}
					<Sun class="size-5" />
				{:else}
					<Moon class="size-5" />
				{/if}
			</Button>
		</div>
	</header>

	<main class="flex-1 py-6">
		<Page />
	</main>

	<footer class="border-t py-4 text-sm text-muted-foreground">
		Svelte static frontend, served same-origin by Axum. API under
		<code class="font-mono text-xs">/api</code>.
	</footer>
</div>
