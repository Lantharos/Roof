import { createApi } from './v1/create.ts';

export const API_VERSIONS = { 1: createApi } as const;
