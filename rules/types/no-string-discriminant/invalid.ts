type Payment = { kind: 'card' } | { kind: 'invoice' }; // expect: no-string-discriminant x2

interface Bot {
  readonly kind: 'bot'; // expect: no-string-discriminant
  readonly id: string;
}
type Person = {
  readonly kind: 'person'; // expect: no-string-discriminant
  readonly name: string;
};
type Caller = Bot | Readonly<Person> | null;
type Subject = Bot | Person;

function find(id: string): { status: 'found'; id: string } | { status: 'missing' } { // expect: no-string-discriminant x2
  return id === '' ? { status: 'missing' } : { status: 'found', id };
}

export { find };
export type { Caller, Payment, Subject };
