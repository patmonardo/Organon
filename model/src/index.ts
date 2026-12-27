/**
 * @organon/model — schema-driven Form and Agent MVC.
 *
 * Define SDSL Models, Features and Plans over Logic's GDSL and project
 * them into forms, React views and Agent contexts.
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
