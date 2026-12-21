// @path src/orders/order.errors.ts
import { OrderError } from './order-error';

export function orderMissing(id: string): never {
  throw new OrderError(`order ${id} is missing`); // expect: no-inline-throw-new
}
