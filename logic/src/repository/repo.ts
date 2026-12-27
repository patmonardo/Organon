import type { z } from "zod";
import type { Base } from "../schema";
import { Label } from "../schema";

export type IdLike = string;

export interface FindOptions {
  limit?: number;
  offset?: number;
}

export interface Concurrency {
  expectedRevision?: number;
}

export type RepositoryDocument = Base | { id: string; type?: string; tags?: unknown[] };

export interface Repository<TDoc extends RepositoryDocument> {
  get(id: IdLike): Promise<TDoc | null>;
  create(doc: TDoc): Promise<TDoc>;
  update(
    id: IdLike,
    patch: Partial<TDoc> | ((current: TDoc) => TDoc),
    opts?: Concurrency
  ): Promise<TDoc>;
  delete(id: IdLike): Promise<boolean>;
  list(opts?: FindOptions): Promise<TDoc[]>;
  byType(type: string, opts?: FindOptions): Promise<TDoc[]>;
  byTag(tag: z.infer<typeof Label>, opts?: FindOptions): Promise<TDoc[]>;
}

// Base documents have a header. Pillar representations carry their own keys.
export function getId(doc: RepositoryDocument): string {
  return "shape" in doc ? doc.shape.core.id : doc.id;
}
export function getType(doc: RepositoryDocument): string {
  if ("shape" in doc) return doc.shape.core.type;
  return doc.type ?? ("fields" in doc ? "FormShape" : "DialecticalForm");
}
export function getTags(doc: RepositoryDocument): string[] {
  const tags = "shape" in doc ? doc.shape.state.tags : doc.tags;
  if (!Array.isArray(tags)) return [];
  return tags.flatMap(tag => {
    const value = typeof tag === 'string' ? tag : tag?.value;
    return typeof value === 'string' ? [value] : [];
  });
}
