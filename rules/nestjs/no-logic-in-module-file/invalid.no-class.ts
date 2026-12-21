// @path src/orders/orders.module.ts
import { ORDERS_DB } from './orders.constants';
import { createDb } from './orders.factories';

export const ordersDbProvider = {
  provide: ORDERS_DB,
  useFactory: (url: string) => { // expect: no-logic-in-module-file
    return createDb(url);
  },
};
