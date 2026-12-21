import type { ReactNode } from 'react';
import type { TableAction, TableColumn, TableShape } from '../../schema/table';
import { Table } from './base';
import { TableRenderer as DataTable } from './renderer';

export { Table } from './base';

type Row = Record<string, unknown>;

interface TableProps {
  shape: TableShape;
  data: Row[];
  renderCell?: (column: TableColumn, item: Row) => ReactNode;
  renderActions?: (item: Row, actions: TableAction[]) => ReactNode;
}

// The SDK accepts callbacks. Generated applications specialize Table directly.
class CallbackTable extends Table<TableShape> {
  constructor(private readonly props: TableProps) {
    super(props.data);
  }
  protected defineShape() { return this.props.shape; }
  renderCell(column: TableColumn, row: Row) {
    return this.props.renderCell ? this.props.renderCell(column, row) : super.renderCell(column, row);
  }
  renderActions(row: Row, actions: TableAction[]) {
    return this.props.renderActions?.(row, actions) ?? null;
  }
}

export function TableRenderer(props: TableProps) {
  return <DataTable table={new CallbackTable(props)} shape={props.shape} data={props.data} />;
}

// Compatibility for SDK callers that pass a specialized Table directly.
export const TableShapeAdapter = {
  toJSX<T extends TableShape>(table: Table<T>, shape: T, data: Row[]) {
    return <DataTable table={table} shape={shape} data={data} />;
  },
};
