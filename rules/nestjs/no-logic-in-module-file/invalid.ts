// @path src/orders/orders.module.ts
import { Module } from '@nestjs/common';
import type { DynamicModule } from '@nestjs/common';
import { JwtModule } from '@nestjs/jwt';

import { ORDERS_CLIENT, ORDERS_DB, ORDERS_QUEUE } from './orders.constants';
import { createClient, createDb, createQueue } from './orders.factories';

export default {
  provide: ORDERS_QUEUE,
  useFactory: () => { // expect: no-logic-in-module-file
    return createQueue();
  },
};

@Module({
  imports: [
    JwtModule.registerAsync({
      useFactory: () => { // expect: no-logic-in-module-file
        return { secret: 'orders' };
      },
    }),
  ],
  providers: [
    {
      provide: ORDERS_DB,
      useFactory: (url: string) => { // expect: no-logic-in-module-file
        const db = createDb(url);
        return db;
      },
    },
    {
      provide: ORDERS_QUEUE,
      async useFactory() { // expect: no-logic-in-module-file
        return createQueue();
      },
    },
  ],
})
export class OrdersModule {
  static register(url: string): DynamicModule {
    const client = {
      provide: ORDERS_CLIENT,
      useFactory: function () { // expect: no-logic-in-module-file
        return createClient(url);
      },
    };
    return { module: OrdersModule, providers: [client] };
  }
}
