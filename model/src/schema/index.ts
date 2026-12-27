/**
 * Model SDK contracts. Logic supplies GDSL. Model owns the SDSL declarations.
 * Model specializes those declarations and projects them into data and views.
 * This entry point can be used without a React runtime.
 */

export * from '../sdsl/specification';
export * from '../sdsl/root-shapes';

// Core MVC schemas
export * from './model';
export * from './fact';
export * from './view';
export * from './controller';
export { ApplicationSchema, createApplication, type Application } from './application';
export { DashboardShapeSchema, DashboardComponentSchema, type DashboardShape, type DashboardComponent } from './dashboard';

// Keep the general Form and the editor projection distinct at the SDK boundary.
export * from './shape';
export {
  FormShapeSchema as RecordFormSchema, type FormShape as RecordFormShape,
  FormFieldSchema as RecordFieldSchema, type FormField as RecordField, recordField,
} from './form';
export * from './card';
export * from './table';
export * from './presentation';
export * from './messaging';
export * from './document';
export * from './list';
export * from './link';
export * from './text';
export * from './button';
export * from './font';
export * from './image';
export * from './graphic';
export * from './workbench';
