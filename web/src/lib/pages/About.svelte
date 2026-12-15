<script lang="ts"></script>

<div class="space-y-6">
	<div>
		<h1 class="text-2xl font-bold tracking-tight">About</h1>
		<p class="mt-2 text-muted-foreground">
			You reached <code class="font-mono text-sm">/about</code> — reload the page and it still
			works, because Axum serves <code class="font-mono text-sm">index.html</code> for unknown non-API
			paths and this router renders the matching view.
		</p>
	</div>

	<section class="rounded-xl border bg-card p-5 text-card-foreground shadow-sm">
		<h2 class="font-semibold">How this fits the hexagon</h2>
		<ul class="mt-3 list-disc space-y-2 pl-5 text-sm text-muted-foreground">
			<li>The frontend is outside the hexagon: it depends on the HTTP API only.</li>
			<li>Domain and application crates never know the UI exists.</li>
			<li>Delete <code class="font-mono text-xs">web/</code> and the server runs API-only.</li>
		</ul>
	</section>
</div>
