import { z } from 'zod';

export const orderSchema = z.object({
  name: z.string(), // expect: unchecked-text-input
  comment: z.string().trim().min(1), // expect: unchecked-text-input
  displayName: z.string().nullable().default(null), // expect: unchecked-text-input
  title: z.string().min(1).max(80), // expect: unchecked-text-input
  symbol: z.string().length(8), // expect: unchecked-text-input
  'refund_reason': z // expect: unchecked-text-input
    .string()
    .describe('Why the money goes back')
    .optional(),
  lines: z.array(z.object({ label: z.string() })), // expect: unchecked-text-input
});
