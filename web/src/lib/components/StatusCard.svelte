<script lang="ts">
	import { onMount } from 'svelte';
	import { ArrowsClockwise, CheckCircle, WarningCircle } from 'phosphor-svelte';

	import { ApiError, fetchHealth, type HealthResponse } from '$lib/api';
	import Button from '$lib/components/Button.svelte';

	type State =
		| { kind: 'loading' }
		| { kind: 'ok'; health: HealthResponse }
		| { kind: 'error'; message: string };

	let state = $state<State>({ kind: 'loading' });

	async function load() {
		state = { kind: 'loading' };
		try {
			state = { kind: 'ok', health: await fetchHealth() };
		} catch (error) {
			state = {
				kind: 'error',
				message: error instanceof ApiError ? error.message : 'Unexpected error.'
			};
		}
	}

	onMount(load);
</script>

<section class="rounded-xl border bg-card p-5 text-card-foreground shadow-sm">
	<div class="flex items-start justify-between gap-4">
		<div>
			<h2 class="font-semibold">Server status</h2>
			<p class="mt-1 text-sm text-muted-foreground">
				Live from <code class="font-mono text-xs">GET /api/health</code> through the typed client in
				<code class="font-mono text-xs">src/lib/api.ts</code>.
			</p>
		</div>
		<Button variant="ghost" onclick={load} aria-label="Refresh server status">
			<ArrowsClockwise class="size-5" />
		</Button>
	</div>

	<div class="mt-4" aria-live="polite">
		{#if state.kind === 'loading'}
			<p class="text-sm text-muted-foreground">Checking…</p>
		{:else if state.kind === 'ok'}
			<p class="flex items-center gap-2 text-sm">
				<CheckCircle class="size-5 text-emerald-600 dark:text-emerald-400" weight="fill" />
				<span>
					Status <strong>{state.health.status}</strong>, server version
					<span class="font-mono">{state.health.version}</span>
				</span>
			</p>
		{:else}
			<p class="flex items-center gap-2 text-sm text-destructive">
				<WarningCircle class="size-5 shrink-0" weight="fill" />
				<span>{state.message}</span>
			</p>
		{/if}
	</div>
</section>
