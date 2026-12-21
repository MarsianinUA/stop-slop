import { OrderFailed, OrderNotFoundError, ProviderError } from './errors/order.errors';

declare function load(id: string): Promise<string>;
declare function readFile(path: string): Promise<string>;
declare function readFileSync(path: string): string;
declare function urlExists(url: string): boolean;
declare function parseRemote(id: string): Promise<string>;
declare const logger: { warn(message: string): void };

export async function readOrNull(id: string): Promise<string | null> {
  try {
    return await load(id);
  } catch { // expect: catch-hides-cause
    return null;
  }
}

export async function readOrEmpty(id: string): Promise<string> {
  try {
    return await load(id);
  } catch (error) { // expect: catch-hides-cause
    logger.warn(`read failed for ${id}`);
    return '';
  }
}

export async function refresh(id: string): Promise<void> {
  try {
    await load(id);
  } catch { // expect: catch-hides-cause
    return;
  }
}

export async function partial(id: string): Promise<{ isComplete: boolean }> {
  try {
    await load(id);
  } catch (error) { // expect: catch-hides-cause
    if (!(error instanceof ProviderError)) {
      throw error;
    }
    return { isComplete: false };
  }
  return { isComplete: true };
}

export async function sortByAssertion(id: string): Promise<boolean> {
  try {
    await load(id);
    return true;
  } catch (error) { // expect: catch-hides-cause
    if ((error as object) instanceof ProviderError) {
      return false;
    }
    throw error as Error;
  }
}

export async function order(id: string): Promise<string> {
  try {
    return await load(id);
  } catch { // expect: catch-hides-cause
    throw OrderFailed(id);
  }
}

export async function orderWithText(id: string): Promise<string> {
  try {
    return await load(id);
  } catch (error) { // expect: catch-hides-cause
    throw new OrderNotFoundError(`order ${id}: ${(error as Error).message}`);
  }
}

export async function orderWithCheckedText(id: string): Promise<string> {
  try {
    return await load(id);
  } catch (error) { // expect: catch-hides-cause
    throw OrderFailed(error instanceof Error ? error.message : 'unknown');
  }
}

export async function warmUp(id: string): Promise<string> {
  try {
    await load(id);
  } catch {
    try {
      await load(`${id}:retry`);
    } catch { // expect: catch-hides-cause
      return '';
    }
  }
  return id;
}

export async function config(path: string): Promise<unknown> {
  try {
    return JSON.parse(await readFile(path));
  } catch { // expect: catch-hides-cause
    return null;
  }
}

export async function parseAndLoad(text: string): Promise<string | null> {
  try {
    return await load(JSON.parse(text));
  } catch { // expect: catch-hides-cause
    return null;
  }
}

export function configNow(path: string): unknown {
  try {
    return JSON.parse(readFileSync(path));
  } catch { // expect: catch-hides-cause
    return null;
  }
}

export async function remote(id: string): Promise<string | null> {
  try {
    return await parseRemote(id);
  } catch { // expect: catch-hides-cause
    return null;
  }
}

export function trimmed(path: string): string | null {
  try {
    return String(readFileSync(path)).trim();
  } catch { // expect: catch-hides-cause
    return null;
  }
}

export function shaped(text: string): string | null {
  try {
    return text.trim();
  } catch { // expect: catch-hides-cause
    return null;
  }
}

export function isLive(url: string): boolean {
  try {
    return urlExists(url);
  } catch { // expect: catch-hides-cause
    return false;
  }
}

export async function orderByCode(id: string): Promise<string> {
  try {
    return await load(id);
  } catch (error) { // expect: catch-hides-cause
    if ((error as { code?: string })['code'] === 'ENOENT') {
      throw OrderFailed(id);
    }
    throw error;
  }
}
