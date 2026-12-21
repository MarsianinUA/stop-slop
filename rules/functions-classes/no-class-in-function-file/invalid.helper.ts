// @path src/orders/rounding.helper.ts
const DIGITS = 2;

export class Rounding { // expect: no-class-in-function-file
  round(price: number): string {
    return price.toFixed(DIGITS);
  }
}

export function roundPrice(price: number): string {
  return new Rounding().round(price);
}
