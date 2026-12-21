enum Status {
  Open = 'open',
  Paid = 'paid',
}

type Shape = { kind: 'circle'; radius: number } | { kind: 'square'; side: number };

const Mode = { Fast: 'fast', Slow: 'slow' } as const;
type Mode = (typeof Mode)[keyof typeof Mode];

// Without a member these functions can end with no `return`, and `tsc` reports that.
export function label(status: Status): string {
  switch (status) {
    case Status.Open:
      return 'open';
    case Status.Paid:
      return 'paid';
  }
}

export async function area(shape: Shape): Promise<number | null> {
  const scale = await Promise.resolve(2);
  switch (shape.kind) {
    case 'circle':
      return Math.PI * shape.radius ** scale;
    case 'square':
      return shape.side ** scale;
  }
}

export const delay = (mode: Mode): number => {
  switch (mode) {
    case Mode.Fast:
      return 10;
    case Mode.Slow:
      return 100;
  }
};

export class Labels {
  of(status: Status): string {
    switch (status) {
      case Status.Open:
        return 'open';
      case Status.Paid:
        return 'paid';
    }
  }
}

// A type argument, the result of a returned function or the item of a list may hold `undefined`;
// the function itself still has to return.
export function payload(status: Status): Record<string, unknown> {
  switch (status) {
    case Status.Open:
      return { open: true };
    case Status.Paid:
      return { paid: true };
  }
}

export function action(status: Status): () => void {
  switch (status) {
    case Status.Open:
      return () => {};
    case Status.Paid:
      return () => {};
  }
}

export function rows(status: Status): any[] {
  switch (status) {
    case Status.Open:
      return ['open'];
    case Status.Paid:
      return ['paid'];
  }
}

export async function labels(status: Status): Promise<Map<string, string | undefined>> {
  switch (status) {
    case Status.Open:
      return new Map([['open', undefined]]);
    case Status.Paid:
      return new Map([['paid', 'Paid']]);
  }
}

// Without `async` the function gives the promise itself, and `undefined` is no promise.
export function send(status: Status): Promise<void> {
  switch (status) {
    case Status.Open:
      return Promise.resolve();
    case Status.Paid:
      return Promise.reject(new Error('paid'));
  }
}
