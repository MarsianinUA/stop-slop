// @path src/orders/order.spec.ts
declare function load(id: string): Promise<string>;

export async function isLoaded(id: string): Promise<boolean> {
  try {
    await load(id);
    return true;
  } catch {
    return false;
  }
}
