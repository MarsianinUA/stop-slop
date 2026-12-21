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
