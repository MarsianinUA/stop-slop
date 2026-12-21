import { OrderNotFound } from './errors/order.errors';

declare function find(id: string): string | undefined;
declare function save(id: string): Promise<void>;
declare const errors: { OrderError: new (id: string) => Error };

export function order(id: string): string {
  const found = find(id);
  if (found === undefined) {
    throw OrderNotFound(id);
  }
  return found;
}

export async function store(id: string): Promise<void> {
  try {
    await save(id);
  } catch (error) {
    throw error;
  }
}

// `no-bare-error` reports this one.
export function missing(id: string): never {
  throw new Error(`order ${id} is missing`);
}

export function rejected(id: string): Promise<never> {
  return Promise.reject(new errors.OrderError(id));
}
