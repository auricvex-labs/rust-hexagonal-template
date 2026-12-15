import { describe, expect, it, vi } from 'vitest';

import { ApiError, fetchHealth } from './api';

function jsonResponse(body: unknown, status = 200): Response {
	return new Response(JSON.stringify(body), {
		status,
		headers: { 'content-type': 'application/json' }
	});
}

describe('fetchHealth', () => {
	it('returns the typed payload on success', async () => {
		const fetchFn = vi.fn(async () => jsonResponse({ status: 'ok', version: '0.1.0' }));
		await expect(fetchHealth(fetchFn)).resolves.toEqual({ status: 'ok', version: '0.1.0' });
		expect(fetchFn).toHaveBeenCalledWith('/api/health', {
			headers: { accept: 'application/json' }
		});
	});

	it('throws ApiError with the status on HTTP error', async () => {
		const fetchFn = vi.fn(async () => jsonResponse({ error: 'not_found' }, 404));
		const error = await fetchHealth(fetchFn).catch((e: unknown) => e);
		expect(error).toBeInstanceOf(ApiError);
		expect((error as ApiError).status).toBe(404);
	});

	it('throws ApiError with status 0 on network failure', async () => {
		const fetchFn = vi.fn(async () => {
			throw new TypeError('fetch failed');
		});
		const error = await fetchHealth(fetchFn).catch((e: unknown) => e);
		expect(error).toBeInstanceOf(ApiError);
		expect((error as ApiError).status).toBe(0);
	});

	it('rejects a payload that does not match the contract', async () => {
		const fetchFn = vi.fn(async () => jsonResponse({ status: 'ok' }));
		await expect(fetchHealth(fetchFn)).rejects.toBeInstanceOf(ApiError);
	});
});
