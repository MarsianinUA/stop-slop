import { Module } from '@nestjs/common';

import { Global as Shared } from './global';

function Global(): ClassDecorator {
  return () => undefined;
}

@Module({})
export class OrdersModule {}

@Global()
@Module({})
export class LocalModule {}

@Shared()
@Module({})
export class ImportedModule {}
