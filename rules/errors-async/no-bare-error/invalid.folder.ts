// @path src/orders/errors-legacy/order.errors.ts
export function OrderGone(id: string): Error {
  return new Error(`order ${id} is gone`); // expect: no-bare-error
}
