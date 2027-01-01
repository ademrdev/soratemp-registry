import { apiRequest, expectRecord, expectString } from '#lib/api/client.ts';
import type { PublicConfigDto } from '#lib/api/generated/PublicConfigDto.ts';

function parsePublicConfig(data: unknown): PublicConfigDto {
	const record = expectRecord(data, 'PublicConfigDto');
	return {
		app_name: expectString(record, 'app_name'),
		environment: expectString(record, 'environment')
	};
}

/**
 * Runtime configuration from the binary serving this app. A static build
 * cannot carry per-deployment values, so anything that varies by
 * deployment is fetched from here instead of baked in at build time.
 */
export function getPublicConfig(): Promise<PublicConfigDto> {
	return apiRequest('/api/config', parsePublicConfig);
}
