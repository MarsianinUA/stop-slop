import { Chain } from './chain';

enum Status {
  Open = 'open',
  Paid = 'paid',
}

type Shape = { kind: 'circle'; radius: number } | { kind: 'square'; side: number };

declare function log(text: string): void;

export function audit(status: Status): void {
  switch (status) { // expect: exhaustive-switch
    case Status.Open:
      return log('open');
    case Status.Paid:
      return log('paid');
  }
}

export function label(status: Status) {
  switch (status) { // expect: exhaustive-switch
    case Status.Open:
      return 'open';
    case Status.Paid:
      return 'paid';
  }
}

export async function area(shape: Shape): Promise<number | undefined> {
  switch (shape.kind) { // expect: exhaustive-switch
    case 'circle':
      return Math.PI * shape.radius ** 2;
    case 'square':
      return shape.side ** 2;
  }
}

export async function store(status: Status): Promise<void> {
  switch (status) { // expect: exhaustive-switch
    case Status.Open:
      return log('open');
    case Status.Paid:
      return log('paid');
  }
}

export function assertOpen(status: Status): asserts status is Status.Open {
  switch (status) { // expect: exhaustive-switch
    case Status.Paid:
      throw new Error('paid');
  }
}

export function* labels(status: Status): Generator<string> {
  switch (status) { // expect: exhaustive-switch
    case Status.Open:
      yield 'open';
  }
}

export function nested(status: Status, isShort: boolean): string {
  if (isShort) {
    switch (status) { // expect: exhaustive-switch
      case Status.Open:
        return 'o';
    }
  }
  return 'long';
}

export function notes(status: Status, chain: Chain, shape?: Shape): string[] {
  const lines: string[] = [];
  switch (status) { // expect: exhaustive-switch
    case Status.Paid:
      lines.push('paid');
      break;
  }
  switch (chain) { // expect: exhaustive-switch
    case Chain.Ethereum:
    case Chain.Base:
      lines.push('evm');
      break;
  }
  switch (shape?.kind) { // expect: exhaustive-switch
    case 'circle':
      lines.push('round');
      break;
  }
  return lines;
}

const Mode = { Fast: 'fast', Slow: 'slow' } as const;
type Mode = (typeof Mode)[keyof typeof Mode];

export const delay = (mode: Mode) => {
  switch (mode) { // expect: exhaustive-switch
    case Mode.Fast:
      return 10;
    case Mode.Slow:
      return 100;
  }
};
