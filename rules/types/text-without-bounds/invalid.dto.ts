// @path src/orders/dto/create-order.request.dto.ts
import { ApiProperty } from '@nestjs/swagger';
import { Transform } from 'class-transformer';
import { IsNotEmpty, IsOptional, IsString, Length, MaxLength, MinLength } from 'class-validator';

export class CreateOrderRequestDto {
  @ApiProperty({ type: String, maxLength: 256 })
  @IsString()
  name!: string; // expect: text-without-bounds

  @Transform(({ value }: { value: string }) => value.trim())
  @IsOptional()
  @IsString()
  @IsNotEmpty()
  @MinLength(1)
  comment?: string; // expect: text-without-bounds

  @IsString()
  @MaxLength(80)
  title!: string; // expect: text-without-bounds

  @IsString()
  @Length(1, 80)
  label!: string; // expect: text-without-bounds
}
