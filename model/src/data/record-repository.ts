import type { RecordSpec } from '../sdsl/record-model';
import type { RecordListRequest } from '../sdsl/record-plan';
import { recordData, type Row } from './record-values';

export type { RecordListRequest };

// The Model presents the Repository's Records to the editor. The generated
// subclass uses the provider's typed client for queries and writes.
export abstract class RepositoryModel {
  private readonly data;

  constructor(readonly specification: RecordSpec) {
    this.data = recordData(specification);
  }

  abstract list(request: RecordListRequest): Promise<{ rows: Row[]; count: number; totalPages: number }>;
  abstract find(id: string): Promise<Row | null>;
  abstract remove(id: string): Promise<boolean>;
  protected abstract write(id: string | null, values: Record<string, string>): Promise<{ id: string }>;

  async save(id: string | null, input: Record<string, string>) {
    const parsed = this.data.validate(input);
    if (!parsed.ok) return parsed;
    try {
      const row = await this.write(id, parsed.data);
      return { ok: true, id: row.id } as const;
    } catch (error) {
      if (!(error instanceof RecordConflict)) throw error;
      return { ok: false, errors: this.data.conflict(error.field, error.message) } as const;
    }
  }
}

export class RecordConflict extends Error {
  constructor(message: string, readonly field?: string) {
    super(message);
  }
}
