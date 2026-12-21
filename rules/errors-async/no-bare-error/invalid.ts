declare function find(id: string): string | undefined;
declare function fail(error: Error): void;

export function parsePrice(text: string): number {
  const price = Number(text);
  if (Number.isNaN(price)) {
    throw new Error(`not a price: ${text}`); // expect: no-bare-error
  }
  return price;
}

export const assertPositive = (amount: number): void => {
  if (amount <= 0) {
    throw (new RangeError(`amount must be positive: ${amount}`)); // expect: no-bare-error
  }
};

export function never(id: string): never {
  throw new TypeError(`no order ${id}`) as never; // expect: no-bare-error
}

export function missing(id: string): Error {
  return new Error(`order ${id} is missing`); // expect: no-bare-error
}

export function rejected(id: string): Promise<never> {
  return Promise.reject(new Error(`order ${id} was rejected`)); // expect: no-bare-error
}

export function check(id: string): void {
  if (find(id) === undefined) {
    fail(new Error('no order', { cause: new TypeError(id) })); // expect: no-bare-error x2
  }
}

export const failure = new (Error as ErrorConstructor)('order failed'); // expect: no-bare-error
