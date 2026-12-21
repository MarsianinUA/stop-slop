import { z } from 'zod';

const textSchema = z.string().refine((text) => !text.includes('\u0000'));

export const orderSchema = z.object({
  name: z.string().trim().min(1).max(80).regex(/^[^\0]+$/),
  symbol: z.string().regex(/^[A-Z]{2,10}$/),
  note: z.string().refine((text) => !text.includes('\u0000')),
  comment: textSchema,
  label: z.enum(['new', 'paid']),
  id: z.string(),
  nameHash: z.string(),
});

// The answer of a provider, not an input.
export const tokenSchema = z.looseObject({
  symbol: z.string(),
  info: z.object({ name: z.string() }),
});

export const order = { name: String(orderSchema), title: 'Order' };
