// @path src/orders/dto/create-order.request.dto.ts
import { IsIn, IsString, Matches, MaxLength, NotContains } from 'class-validator';

import { IsLabel } from './is-label.decorator';
import { IsString as IsText } from './is-text.decorator';

export class CreateOrderRequestDto {
  @IsString()
  @MaxLength(80)
  @NotContains('\u0000')
  name!: string;

  @IsString()
  @Matches(/^[A-Z]{2,10}$/)
  symbol!: string;

  @IsString()
  @IsIn(['late', 'broken'])
  reason!: string;

  @IsString()
  @IsLabel()
  label!: string;

  @IsText()
  text!: string;

  @IsString()
  id!: string;

  note = 'none';
}
