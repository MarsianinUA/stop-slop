declare function query(sql: string): Promise<string[]>;
declare function audit(rows: string[]): void;

async function loadRows(table: string): Promise<string[]> { // expect: inline-single-caller
  return query(`select * from ${table}`);
}

function auditRows(rows: string[]): void { // expect: inline-single-caller
  audit(rows);
}

export async function report(table: string): Promise<number> {
  const rows = await loadRows(table);
  auditRows(rows);
  return rows.length;
}

export class Orders {
  async sync(): Promise<number> {
    await this.prepare();
    this.#finish();
    return 1;
  }

  private async prepare(): Promise<void> { // expect: inline-single-caller
    await query('begin');
  }

  #finish(): void { // expect: inline-single-caller
    audit([]);
  }
}

export async function outer(): Promise<void> {
  const inner = (): Promise<string[]> => query('commit'); // expect: inline-single-caller
  const last = (): void => audit([]); // expect: inline-single-caller
  await inner();
  last();
}

// Six lines, the limit.
async function copyRows(from: string, to: string): Promise<void> { // expect: inline-single-caller
  const rows = await query(`select * from ${from}`);
  const values = rows.map((row) => `('${row}')`);

  await query(`insert into ${to} values ${values.join()}`);
  audit(rows);
  audit(values);
}

export async function backup(table: string): Promise<void> {
  await copyRows(table, `${table}_backup`);
}

function auditAll(rows: string[]): void { audit(rows); } // expect: inline-single-caller

export function auditTwice(rows: string[]): void {
  auditAll(rows);
  audit(rows);
}
