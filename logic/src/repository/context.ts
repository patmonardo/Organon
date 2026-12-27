import type { Neo4jConnection } from './neo4j-client';
import { PillarRecords } from './records';
import { ContextShapeSchema, type ContextShapeRepo } from '../schema/context';

/**
 * ContextRepository
 *
 * Persists ContextShapeRepo records into Neo4j (FormDB) using a lean, record-only schema.
 */
export class ContextRepository {
  private readonly records: PillarRecords<typeof ContextShapeSchema>;

  constructor(connection: Neo4jConnection) {
    this.records = new PillarRecords(connection, 'Context', ContextShapeSchema);
  }

  saveContext(data: Partial<ContextShapeRepo>): Promise<ContextShapeRepo> {
    return this.records.save({ ...data, type: data.type ?? 'context.unknown' });
  }

  getContextById(id: string): Promise<ContextShapeRepo | null> {
    return this.records.get(id);
  }

  findContexts(criteria: { type?: string } = {}): Promise<ContextShapeRepo[]> {
    return this.records.find(criteria);
  }

  deleteContext(id: string): Promise<boolean> {
    return this.records.remove(id);
  }
}
