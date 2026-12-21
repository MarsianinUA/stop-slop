// @path src/orders/orders-db.provider.ts
import { ORDERS_DB } from './orders.constants';
import { createDb } from './orders.factories';

export const ordersDbProvider = {
  provide: ORDERS_DB,
  useFactory: (url: string) => {
    return createDb(url);
  },
};
