// @path src/__tests__/errors/test.error.ts
export function PlainError(message: string): Error {
  return new Error(message);
}
