import type { ProviderEvent } from 'provider-sdk';
import type { SetRequired } from 'type-fest';

import type { Card, Invoice } from './payment.types';

enum Field {
  Sku = 'sku',
  Price = 'price',
}

enum PaymentKind {
  Card = 'card',
  Invoice = 'invoice',
}

const SORT_ORDERS = ['asc', 'desc'] as const;
type SortOrder = (typeof SORT_ORDERS)[number];
type Status = 'open' | null;
type Code = 'a' | 1;
type Level = 1 | 2 | 3;
type Single = 'only';
type Prefixed = `id-${string}`;
type Keys = keyof { a: 1; b: 2 };
type Payment = { kind: PaymentKind.Card } | { kind: PaymentKind.Invoice };
type Imported = Card | Invoice;
type Tagged = { kind: 'card'; last4: string } | { number: string };
type Reply = { jsonrpc: '2.0'; result: string } | { jsonrpc: '2.0'; error: string };
interface Row { id: string; name: string; phase: SortOrder }

// Pieces of a text to match, not a set of values.
type Trimmed<Text> = Text extends `${' ' | '\n'}${infer Rest}` ? Trimmed<Rest> : Text;
type Integer = `${'u' | ''}int${number}`;

// Keys of another type, not a set of values.
type Cell = Row['id' | 'name'];
type Copy = { [K in 'id' | 'name']: Row[K] };
type Rest = Omit<Row, 'id' | 'name'>;
type Known = Extract<keyof Row, 'id' | 'name'>;
type Others = Exclude<keyof Row, 'id' | 'name'>;
// The words of the type it picks from: a member of an own enum would match none of them.
type Ended = Extract<ProviderEvent, { type: 'done' } | { type: 'failed' }>;
type Going = Exclude<ProviderEvent, { type: 'done' | 'failed' }>;
interface Named extends Pick<Row, 'id' | 'name'> { title: string }
type MakeOptional<T, K extends keyof T> = Omit<T, K> & Partial<Pick<T, K>>;
type RowDraft = MakeOptional<Row, 'id' | 'name'>;
type Column<K extends keyof Row> = Row[K][];
type TextColumn = Column<'id' | 'name'>;
type NamedRow = SetRequired<Partial<Row>, 'id' | 'name'>;
class Entry implements Pick<Row, 'id' | 'name'> {
  id = '';
  name = '';
}

function read<K extends 'id' | 'name'>(row: Row, key: K): Row[K] {
  return row[key];
}

function pick(row: Row): Pick<Row, 'phase'> {
  return row;
}

export { Entry, Field, SORT_ORDERS, pick, read };
export type { Cell, Code, Copy, Ended, Going, Imported, Integer, Keys, Known, Level, Named, NamedRow, Others, Payment, Prefixed, Reply, Rest, Row, RowDraft, Single, SortOrder, Status, Tagged, TextColumn, Trimmed };
