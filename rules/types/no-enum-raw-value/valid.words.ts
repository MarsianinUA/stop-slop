import { ConfigService, registerAs } from '@nestjs/config';

enum Kind {
  Number = 'number',
  Prices = 'prices',
  Failed = 'failed',
}

declare const value: unknown;
declare const config: { get(key: string): string };
declare const it: { each(rows: unknown[]): (name: string, run: () => void) => void };
declare const describe: { only: typeof it };

export const isNumber = typeof value === 'number';
export const isOther = 'number' !== typeof value;

export function width(): number {
  switch (typeof value) {
    case 'number':
      return 8;
    default:
      return 0;
  }
}

export const pricesConfig = registerAs('prices', () => ({ ttlMs: 1000 }));
export const prices = config.get('prices');

export class Prices {
  readonly #config: ConfigService;

  constructor(private readonly configService: ConfigService) {
    this.#config = configService;
  }

  load(): string[] {
    return [this.configService.getOrThrow('prices'), this.#config.get('prices')];
  }
}

it.each([
  ['failed', Kind.Failed],
  ['number', Kind.Number],
])('reads %s', () => {});
describe.only.each([['failed', Kind.Failed]] as const)('reads %s', () => {});
it.each([['failed', Kind.Failed]] satisfies [string, Kind][])('reads %s', () => {});
