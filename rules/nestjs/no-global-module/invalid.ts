import { Global, Global as Everywhere, Module } from '@nestjs/common';

@Global() // expect: no-global-module
@Module({})
export class DatabaseModule {}

@Module({})
@Everywhere() // expect: no-global-module
export class CacheModule {}
