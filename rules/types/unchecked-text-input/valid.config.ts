// @path src/config/app.config.ts
import { z } from 'zod';

export const envSchema = z.object({ SERVICE_NAME: z.string() });
