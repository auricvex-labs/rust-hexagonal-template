import { clsx, type ClassValue } from 'clsx';
import { twMerge } from 'tailwind-merge';

/**
 * Merge conditional class names, resolving Tailwind conflicts so the
 * last utility wins. The one styling helper components share.
 */
export function cn(...inputs: ClassValue[]): string {
	return twMerge(clsx(inputs));
}
