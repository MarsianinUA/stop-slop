declare function audit(row: string): void;
declare function load(key: string): Promise<number>;
declare function ok(value: boolean): void;

function twice(): void {
  audit('twice');
}

export function pair(): void {
  twice();
  twice();
}

function assertOrder(value: unknown): asserts value is string {
  ok(typeof value === 'string');
}

export function check(value: unknown): string {
  assertOrder(value);
  return value;
}

async function loadFee(count: number): Promise<number> {
  return load(`fee:${count}`);
}

export async function total(count: number): Promise<number> {
  return count + (await loadFee(count));
}

function onRow(row: string): void {
  audit(row);
}

export function each(rows: string[]): void {
  rows.forEach((row) => {
    onRow(row);
  });
}

function handler(): void {}

export const handlers = [handler];

export function exported(): void {
  audit('exported');
}

export function useExported(): void {
  exported();
}

function* ids(): Generator<number> {
  yield 1;
}

export function first(): number {
  const [id] = ids();
  return id ?? 0;
}

function drain(items: string[]): void {
  items.pop();
  drain(items);
}

export class Orders {
  readonly handler = this.bound.bind(this);

  run(): void {
    this.step();
    this.helper();
    this.helper();
  }

  private helper(): void {
    audit('helper');
  }

  protected step(): void {
    audit('step');
  }

  private bound(): void {
    audit('bound');
  }
}

async function bootstrap(): Promise<void> {
  audit('start');
}

bootstrap();

function onClick(): void {
  audit('click');
}

export const buttons = {
  click: () => {
    onClick();
  },
};

function onSave(): void {
  audit('save');
}

export function saveHandlers(): Array<() => void> {
  const list = [onSave];
  return list;
}
