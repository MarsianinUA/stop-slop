// @path src/orders/orders.module.ts
import { Module } from '@nestjs/common';
import { ConfigService } from '@nestjs/config';
import { LoggerModule } from 'nestjs-pino';

import { ORDERS_DB, ORDERS_PORT, ORDERS_QUEUE } from './orders.constants';
import { createDb, createQueue } from './orders.factories';

// `no-constant-in-class-file` reports this one.
const queueProvider = {
  provide: ORDERS_QUEUE,
  useFactory: () => {
    return createQueue();
  },
};

@Module({
  imports: [
    LoggerModule.forRootAsync({
      inject: [ConfigService],
      useFactory: (config: ConfigService) => ({ level: config.getOrThrow<string>('log.level') }),
    }),
  ],
  providers: [
    queueProvider,
    { provide: ORDERS_DB, useFactory: createDb },
    { provide: ORDERS_PORT, useFactory: (config: ConfigService) => config.getOrThrow('port') },
  ],
})
export class OrdersModule {}
