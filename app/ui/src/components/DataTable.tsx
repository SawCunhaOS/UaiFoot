import type { ReactNode } from 'react';

export interface DataColumn<T> {
  id: string;
  header: string;
  cell: (row: T) => ReactNode;
  /** Cabecalho clicavel; `active` marca a coluna que ordena. */
  sort?: { active: 'ascending' | 'descending' | null; onSort: () => void } | undefined;
}

export interface DataTableProps<T> {
  caption: string;
  columns: readonly DataColumn<T>[];
  rows: readonly T[];
  rowKey: (row: T) => string | number;
}

// ponytail: tabela nativa; paginacao e virtualizacao chegam na Story 8.1
export function DataTable<T>({ caption, columns, rows, rowKey }: DataTableProps<T>) {
  return (
    <div className="uaifoot-table-wrap">
      <table className="uaifoot-table">
        <caption className="uaifoot-sr-only">{caption}</caption>
        <thead>
          <tr>
            {columns.map((c) => (
              <th key={c.id} scope="col" aria-sort={c.sort?.active ?? undefined}>
                {c.sort ? (
                  <button type="button" className="uaifoot-th-sort" onClick={c.sort.onSort}>
                    {c.header}
                  </button>
                ) : (
                  c.header
                )}
              </th>
            ))}
          </tr>
        </thead>
        <tbody>
          {rows.map((row) => (
            <tr key={rowKey(row)}>
              {columns.map((c) => (
                <td key={c.id}>{c.cell(row)}</td>
              ))}
            </tr>
          ))}
        </tbody>
      </table>
    </div>
  );
}
