import { z } from 'zod';

export const orderSchema = z.object({
  name: z.string(), // expect: text-without-bounds
  comment: z.string().trim().min(1), // expect: text-without-bounds
  displayName: z.string().nullable().default(null), // expect: text-without-bounds
  title: z.string().min(1).max(80), // expect: text-without-bounds
  symbol: z.string().length(8), // expect: text-without-bounds
  'refund_reason': z // expect: text-without-bounds
    .string()
    .describe('Why the money goes back')
    .optional(),
  lines: z.array(z.object({ label: z.string() })), // expect: text-without-bounds
});
