import type { ProviderEvent } from 'provider-sdk';

import type { Card, Invoice } from './payment.types';

enum PaymentKind {
  Card = 'card',
  Invoice = 'invoice',
}

type Payment = { kind: PaymentKind.Card } | { kind: PaymentKind.Invoice };
type Imported = Card | Invoice;
// One member with a literal, or one literal everywhere, tells nothing apart.
type Tagged = { kind: 'card'; last4: string } | { number: string };
type Reply = { jsonrpc: '2.0'; result: string } | { jsonrpc: '2.0'; error: string };
// A set of values, which `no-string-literal-union` reports.
type Mode = 'peek' | 'charge';
// The words of the type it picks from: a member of an own enum would match none of them.
type Ended = Extract<ProviderEvent, { type: 'done' } | { type: 'failed' }>;
type Going = Exclude<ProviderEvent, { type: 'done' } | { type: 'failed' }>;

export type { Ended, Going, Imported, Mode, Payment, Reply, Tagged };
