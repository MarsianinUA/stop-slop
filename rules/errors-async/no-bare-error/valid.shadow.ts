import { Error } from './order-errors';

export function missing(id: string): Error {
  return new Error(`order ${id} is missing`);
}

export function build(TypeError: new (message: string) => object): object {
  return new TypeError('no order');
}
