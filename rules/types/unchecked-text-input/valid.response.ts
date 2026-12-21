// @path src/orders/dto/order.response.dto.ts
import { IsString } from 'class-validator';

export class OrderResponseDto {
  @IsString()
  name!: string;
}
