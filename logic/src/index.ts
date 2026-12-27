// logic package public API.
// This package is the TS discursive/relative layer that authors kernel calls.

import * as schemaNamespace from './schema';

export const schema = schemaNamespace;

export * from './schema';

// Absolute Logic exposes the JSON boundary independently of the Node transports.
export { createAbsoluteFormClient, type AbsoluteFormSession } from './absolute/core/gds-link.client';
export * from './absolute/core/kernel-port';
export * from './absolute/core/kernel-trace';
export * from './absolute/core/kernel-session';
export * from './absolute/form';
export { inspectInference } from './relative/inference';
export { FormDB } from './repository/formdb';
export * from './absolute/collections';
