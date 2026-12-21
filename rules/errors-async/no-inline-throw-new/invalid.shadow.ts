import { Error } from './order-errors';

export function orderGone(id: string): never {
  throw new Error(`order ${id} is gone`); // expect: no-inline-throw-new
}
