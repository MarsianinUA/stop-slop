// @path src/orders/order.row.ts
import { z } from 'zod';

export const orderRowSchema = z.object({ name: z.string() });
