// @path src/orders/order.service.ts
declare function Inject(token: symbol): ParameterDecorator;

export const ORDERS_TOKEN = Symbol('ORDERS'); // expect: no-constant-in-class-file
const CLOCK_TOKEN = Symbol.for('clock') as symbol; // expect: no-constant-in-class-file

export class OrderService {
  constructor(
    @Inject(ORDERS_TOKEN) private readonly orders: string[],
    @Inject(CLOCK_TOKEN) private readonly now: () => number,
  ) {}
}
