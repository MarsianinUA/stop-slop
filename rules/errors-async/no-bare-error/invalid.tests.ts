// @path src/orders/order.spec.ts
export const load = (): Promise<string> => Promise.reject(new Error('offline')); // expect: no-bare-error

export function failingLoad(): string {
  throw new TypeError('load failed'); // expect: no-bare-error
}
