type Payment = { kind: 'card' } | { kind: 'invoice' }; // expect: no-string-literal-union x2

interface Bot {
  readonly kind: 'bot'; // expect: no-string-literal-union
  readonly id: string;
}
type Person = {
  readonly kind: 'person'; // expect: no-string-literal-union
  readonly name: string;
};
type Caller = Bot | Readonly<Person> | null;
type Subject = Bot | Person;

function find(id: string): { status: 'found'; id: string } | { status: 'missing' } { // expect: no-string-literal-union x2
  return id === '' ? { status: 'missing' } : { status: 'found', id };
}

export { find };
export type { Caller, Payment, Subject };
