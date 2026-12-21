// @path src/orders.spec.ts
type Case = { kind: 'empty' } | { kind: 'full'; rows: number };

const cases: Case[] = [{ kind: 'empty' }, { kind: 'full', rows: 2 }];

export { cases };
