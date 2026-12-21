interface Row { phase: 'backfill' | 'live' } // expect: no-string-literal-union

class Meter {
  #state: 'idle' | 'busy' | undefined; // expect: no-string-literal-union

  charge(mode: 'peek' | 'charge' = 'peek'): Promise<'ok' | 'error'> { // expect: no-string-literal-union x2
    this.#state = mode === 'peek' ? 'idle' : 'busy';
    return Promise.resolve('ok');
  }
}

const totals: Record<'supply' | 'borrow', number> = { supply: 0, borrow: 0 }; // expect: no-string-literal-union
const phases = new Map<string, 'backfill' | 'live'>(); // expect: no-string-literal-union
const sides: ('bid' | 'ask')[] = []; // expect: no-string-literal-union
type Flags = { [K in keyof Row]: 'on' | 'off' }; // expect: no-string-literal-union

function emit<E extends 'open' | 'close'>(event: E): E { // expect: no-string-literal-union
  return event;
}

type Slot<T, S> = { value: T; state: S };
type Shift = Slot<string, 'day' | 'night'>; // expect: no-string-literal-union
type Running = Exclude<'idle' | 'live' | 'done', 'idle'>; // expect: no-string-literal-union

export { Meter, emit, phases, sides, totals };
export type { Flags, Row, Running, Shift };
