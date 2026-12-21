// @path src/orders/order.spec.ts
import { OrderError } from './order-error';

export function failingLoad(): Promise<string> {
  throw new OrderError('load failed');
}
