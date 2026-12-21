enum Source {
  Dashboard = 'DASHBOARD',
  Api = "API",
  Import = `IMPORT`,
}

export enum Channel {
  Email = 'email',
}

declare function sync(source: string, channel: string): void;
declare const row: { source: string; channel: string };

sync('DASHBOARD', 'email'); // expect: no-enum-raw-value x2
export const payload = { source: "API", channel: Channel.Email }; // expect: no-enum-raw-value
if (row.source === `IMPORT`) { // expect: no-enum-raw-value
  sync(Source.Api, Channel.Email);
}

export function label(source: string): string {
  switch (source) {
    case 'DASHBOARD': // expect: no-enum-raw-value
      return 'Dashboard';
    default:
      return source;
  }
}

export function defaults(channel = 'email'): string[] { // expect: no-enum-raw-value
  return ['DASHBOARD', 'API', channel]; // expect: no-enum-raw-value x2
}

namespace Kind {
  export const all = 2;
}

enum Kind {
  Bulk = 'bulk',
}

export const kinds = [Kind.all, 'bulk']; // expect: no-enum-raw-value

declare const paid: Map<string, number>;
declare const configMap: Map<string, number>;
declare const limitsConfig: Map<string, number>;
declare const config: { get(key: string, fallback?: string): string };
declare const it: { each(rows: unknown[]): (name: string, run: () => void) => void };
declare const queue: { each(rows: unknown[]): void };

paid.get('bulk'); // expect: no-enum-raw-value
configMap.get('bulk'); // expect: no-enum-raw-value
config.get('channel', 'email'); // expect: no-enum-raw-value
it.each(['bulk'])('reads %s', () => {}); // expect: no-enum-raw-value
it.each([['one of', 'bulk']])('reads %s %s', () => {}); // expect: no-enum-raw-value
it.each([['bulk', 'Bulk order']])('labels %s', () => {}); // expect: no-enum-raw-value
queue.each([['bulk', Kind.Bulk]]); // expect: no-enum-raw-value
limitsConfig.get('bulk'); // expect: no-enum-raw-value

enum State {
  Done = 'done',
  Failed = 'failed',
}

// The row holds another member, so the first cell is an input, not the title of the case.
it.each([['failed', State.Done]])('moves %s', () => {}); // expect: no-enum-raw-value
it.each([['done', 'failed', State.Failed]])('moves %s to %s', () => {}); // expect: no-enum-raw-value x2
