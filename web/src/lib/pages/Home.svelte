<script lang="ts">
	import StatusCard from '$lib/components/StatusCard.svelte';
</script>

<div class="space-y-6">
	<div>
		<h1 class="text-2xl font-bold tracking-tight">Home</h1>
		<p class="mt-2 text-muted-foreground">
			This page is a Svelte static app served by the Rust binary from the same origin. The API lives
			under <code class="font-mono text-sm">/api</code>; everything else falls back to this shell so
			client routes deep-link.
		</p>
	</div>

	<StatusCard />
</div>
