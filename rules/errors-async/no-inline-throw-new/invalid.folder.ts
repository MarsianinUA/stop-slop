// @path src/orders/errors-legacy/order-missing.helper.ts
import { OrderError } from '../order-error';

export function orderGone(id: string): never {
  throw new OrderError(`order ${id} is gone`); // expect: no-inline-throw-new
}
