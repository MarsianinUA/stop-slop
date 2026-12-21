import { OrderNotFound } from './errors/order.errors';
import * as errors from './order-errors';

export class OrderError extends Error {
  constructor(id: string) {
    super(`order ${id} failed`);
  }
}

export function order(id: string): never {
  throw OrderNotFound(id);
}

export function refuse(id: string): never {
  throw new OrderError(id);
}

export function reject(id: string): Promise<never> {
  return Promise.reject(new errors.Error(id));
}

export function isTimeout(error: unknown): boolean {
  return error instanceof Error && error.name === 'TimeoutError';
}
