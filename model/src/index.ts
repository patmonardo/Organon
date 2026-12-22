/**
 * @organon/model — schema-driven Form and Agent MVC.
 *
 * Specialize @organon/logic specifications into Models and Features,
 * then project them into forms, React views and Agent contexts.
 * The Organon Dashboard owns its PostgreSQL persistence.
 */
export * from './model';
export * from './sdsl';
export * from './execution';
export * from './data';
export * as schema from './schema';
export * from './sdsl/react';
export { generateApplication, installComponents } from './generator/application/idea';
export { generateRuntime } from './generator/application/runtime';
