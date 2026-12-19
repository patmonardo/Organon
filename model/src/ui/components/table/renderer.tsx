//@graphics/table/renderer.tsx
import { ReactNode } from "react";
import { TableShape, TableData } from "@graphics/schema/table";
import type { Table } from "@graphics/table/table";
import Link from "next/link";
import Search from "@graphics/search/search";
import Pagination from "@graphics/list/pagination";
import { PlusIcon } from "@heroicons/react/24/outline";

/**
 * TableRenderer
 */
export function TableRenderer<T extends TableShape>({
  table,
  shape,
  data,
}: {
  table: Table<T>;
  shape: T;
  data: TableData[];
}): ReactNode {
  const { layout, state } = shape;
  const title = layout.title || "Table";
  const search = 'Search ' + title.toLowerCase();

  return (
    <div className="flex w-full min-w-0 flex-col gap-5">
      <div className="flex flex-wrap items-center justify-between gap-3">
        <h1 className="text-2xl font-semibold tracking-tight text-ink">{title}</h1>
        {layout.addButton && (
          <Link
            href={layout.addButton.href || "#"}
            className="flex items-center gap-2 rounded-md bg-action px-4 py-2 text-sm font-medium text-white hover:bg-action-hover"
          >
            <span>{layout.addButton.label || "Add New"}</span>
            <PlusIcon className="h-5 w-5" aria-hidden="true" />
          </Link>
        )}
      </div>
      {layout.searchable && <Search label={search} placeholder={search + '…'} />}
      <TableComponent table={table} shape={shape} data={data} />
      {layout.paginated && state.totalPages > 1 && (
        <div className="flex w-full justify-center">
          <Pagination totalPages={state.totalPages} />
        </div>
      )}
    </div>
  );
}

/**
 * Internal component for rendering the actual table
 */
function TableComponent<T extends TableShape>({
  table,
  shape,
  data,
}: {
  table: Table<T>;
  shape: T;
  data: TableData[];
}) {
  const { columns, layout, actions = [] } = shape;
  if (data.length === 0) {
    return (
      <p role="status" className="rounded-xl border border-dashed bg-slate-50 px-4 py-10 text-center text-sm text-slate-600">
        No {layout.title.toLowerCase()} to display.
      </p>
    );
  }

  return (
    <div className="overflow-x-auto rounded-xl border border-slate-200 bg-surface shadow-panel">
      <table aria-label={layout.title}
        className={`min-w-full divide-y divide-slate-200 ${layout.responsive ? "responsive-table" : ""}`}>
        <thead className="bg-slate-50">
          <tr>
            {columns.map((column) => (
              <th
                scope="col" key={column.key}
                className={`px-3 py-3.5 text-sm font-semibold text-gray-900 ${
                  column.className || "text-left"
                }`}
              >
                {column.label}
              </th>
            ))}
            {actions.length > 0 && (
              <th scope="col" className="relative py-3.5 pl-3 pr-4 sm:pr-6">
                <span className="sr-only">Actions</span>
              </th>
            )}
          </tr>
        </thead>

        {/* Table Body */}
        <tbody className="divide-y divide-gray-200 bg-white">
          {data.map((item, rowIndex) => (
            <tr
              key={item.id ?? rowIndex}
              className={`${layout.striped ? "even:bg-slate-50" : ""} ${layout.hoverable ? "hover:bg-blue-50/60" : ""}`}
            >
              {columns.map((column) => (
                <td
                  key={column.key}
                  data-label={column.label}
                  className={`px-3 py-3.5 text-sm text-slate-600 sm:whitespace-nowrap ${column.className || ""}`}
                >
                  {table.renderCell(column, item)}
                </td>
              ))}

              {actions.length > 0 && (
                <td className="whitespace-nowrap py-3 pl-3 pr-4 text-right text-sm font-medium sm:pr-6">
                  <div className="flex justify-end gap-3">
                    {table.renderActions(item, actions)}
                  </div>
                </td>
              )}
            </tr>
          ))}
        </tbody>
      </table>
    </div>
  );
}
