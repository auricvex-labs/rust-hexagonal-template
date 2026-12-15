/**
 * Typed client for the Rust API.
 *
 * The frontend depends on the HTTP API only — never on Rust internals.
 * These types mirror the transport payloads in
 * `crates/infrastructure/incoming/http-axum` by hand; when an endpoint
 * changes shape, update both sides in the same commit (contract drift
 * is a review concern, see AGENTS.md).
 *
 * Paths are relative: in production Axum serves this app same-origin,
 * in development Vite proxies /api to the Rust binary. Session cookies
 * therefore flow without CORS or a BFF. Never put secrets in client
 * code or VITE_* variables — everything here ships to the browser.
 */

/** Payload of `GET /api/health`. */
export interface HealthResponse {
	status: string;
	version: string;
}

/** An API call failed: HTTP error, network failure, or bad payload. */
export class ApiError extends Error {
	/** HTTP status, or 0 when the request never reached the server. */
	readonly status: number;

	constructor(status: number, message: string) {
		super(message);
		this.name = 'ApiError';
		this.status = status;
	}
}

function isHealthResponse(value: unknown): value is HealthResponse {
	if (typeof value !== 'object' || value === null) return false;
	const record = value as Record<string, unknown>;
	return typeof record.status === 'string' && typeof record.version === 'string';
}

/**
 * Fetch server health. Throws {@link ApiError} on HTTP errors, network
 * failure, or a payload that does not match the contract — callers
 * render the error state instead of crashing on bad data.
 */
export async function fetchHealth(fetchFn: typeof fetch = fetch): Promise<HealthResponse> {
	let response: Response;
	try {
		response = await fetchFn('/api/health', { headers: { accept: 'application/json' } });
	} catch {
		throw new ApiError(0, 'Could not reach the server. Is the Rust binary running?');
	}
	if (!response.ok) {
		throw new ApiError(response.status, `Health check failed with HTTP ${response.status}.`);
	}
	const payload: unknown = await response.json().catch(() => null);
	if (!isHealthResponse(payload)) {
		throw new ApiError(response.status, 'Health check returned an unexpected payload.');
	}
	return payload;
}
