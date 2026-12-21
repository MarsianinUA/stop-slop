declare function query(sql: string): Promise<string[]>;
declare function audit(row: string): void;

// Seven lines, one past the limit.
async function copyRows(from: string, to: string): Promise<void> {
  const rows = await query(`select * from ${from}`);
  const values = rows.map((row) => `('${row}')`);

  await query(`insert into ${to} values ${values.join()}`);
  audit(from);
  audit(to);
  audit('copied');
}

const sync = (table: string): Promise<string[]> =>
  query(
    [
      `insert into ${table}`,
      'select *',
      'from source',
      `where source.name = '${table}'`,
    ].join(' '),
  );

async function dropRows(rows: string[]): Promise<void> {
  for (const row of rows) {
    await query(`delete ${row}`);
  }
}

async function tryAudit(row: string): Promise<void> {
  try {
    await query(row);
  } catch (error) {
    audit(String(error));
  }
}

function auditKind(kind: string): void {
  switch (kind) {
    case 'a':
      audit('first');
      break;
    default:
      audit('other');
  }
}

function auditKnown(row: string): void {
  if (row !== '') {
    audit(row);
  }
}

// The branch sits in a callback, and a reader still has to follow it.
function auditFilled(rows: string[]): void {
  rows.forEach((row) => {
    if (row !== '') {
      audit(row);
    }
  });
}

const auditEach = (rows: string[]): void =>
  rows.forEach((row) => {
    for (const part of row) audit(part);
  });

function countRows(rows: string[]): number {
  return rows.length;
}

const mapKey = (table: string): string => `rows:${table}`;

export class Report {
  async run(table: string): Promise<number> {
    await copyRows(table, 'copy');
    await sync(table);
    const rows = await query(table);
    await dropRows(rows);
    await tryAudit(table);
    auditKind(table);
    auditKnown(table);
    auditFilled(rows);
    auditEach(rows);
    const key = mapKey(table);
    audit(key);
    const title = this.title();
    audit(title);
    return countRows(rows);
  }

  private title(): string {
    return 'report';
  }
}
