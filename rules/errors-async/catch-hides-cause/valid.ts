import { OrderFailed, OrderNotFoundError, ProviderError } from './errors/order.errors';

declare function load(id: string): Promise<string>;
declare const logger: { warn(message: string, error?: unknown): void };
declare const orderSchema: { safeParse(value: unknown): { data?: string } };

export async function order(id: string): Promise<string> {
  try {
    return await load(id);
  } catch (error) {
    throw new OrderNotFoundError(`order ${id} not found`, { cause: error });
  }
}

export async function orderFromFactory(id: string): Promise<string> {
  try {
    return await load(id);
  } catch (error) {
    throw OrderFailed(id, error as Error);
  }
}

export async function orderLogged(id: string): Promise<string> {
  try {
    return await load(id);
  } catch (error) {
    logger.warn(`order ${id} failed`, error);
    throw OrderFailed(id);
  }
}

export async function readOrNull(id: string): Promise<string | null> {
  try {
    return await load(id);
  } catch (error) {
    logger.warn(`read failed for ${id}: ${String(error)}`);
    return null;
  }
}

export async function partial(id: string): Promise<{ failure: ProviderError | null }> {
  try {
    await load(id);
  } catch (error) {
    if (!(error instanceof ProviderError)) {
      throw error;
    }
    return { failure: error };
  }
  return { failure: null };
}

export async function missingOnly(id: string): Promise<string | null> {
  try {
    return await load(id);
  } catch (error) {
    if ((error as { code?: string }).code === 'ENOENT') {
      return null;
    }
    throw error;
  }
}

export async function rethrown(id: string): Promise<string> {
  try {
    return await load(id);
  } catch (error) {
    logger.warn(`read failed for ${id}`);
    throw error;
  }
}

export async function fallback(id: string): Promise<string> {
  let value = 'none';
  try {
    value = await load(id);
  } catch {
    value = 'default';
  }
  return value;
}

export async function later(id: string, retries: (() => string)[]): Promise<void> {
  try {
    await load(id);
  } catch {
    retries.push(() => {
      return id;
    });
  }
}

export function parsed(text: string): unknown {
  try {
    const order = orderSchema.safeParse(JSON.parse(text.trim()));
    return order.data;
  } catch {
    return null;
  }
}

export function isUrl(text: string): boolean {
  try {
    new URL(text.includes('://') ? text : `https://${text}`);
    return true;
  } catch {
    return false;
  }
}

export function amount(text: string): bigint {
  try {
    return BigInt(text.split('.')[0] ?? '');
  } catch {
    throw OrderFailed(text);
  }
}

export function path(text: string): string | undefined {
  try {
    return decodeURIComponent(text);
  } catch {
    return undefined;
  }
}

export function origin(text: string): string | null {
  try {
    return new URL(text).toString();
  } catch {
    return null;
  }
}

export function units(text: string): string | null {
  try {
    return BigInt(text).toString();
  } catch {
    return null;
  }
}

export function hostname(text: string): string | null {
  try {
    return new URL(text).hostname.toLowerCase();
  } catch {
    return null;
  }
}

export function decoded(text: string): string | null {
  try {
    return Buffer.from(text, 'base64').toString('utf8');
  } catch {
    return null;
  }
}
