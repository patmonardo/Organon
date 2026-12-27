// Shared React components and their display adapters.
export * from '../sdsl/react';

// Button Components
export * from './button/button';
export * from './button/link';

// Card Components
export * from './card/card';
export * from './card/primitives';

export { CountBars, type CountBar } from './chart/count-bars';

// List Components
export * from './list/list';
export { DirectoryList, type DirectoryItem } from './list/directory';
export * from './list/breadcrumbs';
export * from './list/pagination';
export * from './list/navlinks';
export * from './list/sidenav';
export * from './dashboard/empty';

// Search Components
export * from './search/search';

// Table Components
export * from './table/table';

// Text Components
export * from './text/text';
export { TokenStrip, type TokenSpan } from './text/token-strip';

// Loading Skeletons
export * from './skeleton/skeletons';

// Theme
export * from './theme';
export * from './theme/typography';

// Utilities
export { cn } from './lib/utils';

// Reusable Dashboard components and their validated Shape inputs.
export { RecordForm, type RecordActions, type RecordDraft } from './form/record';
export { FieldRenderer } from './form/field';
export { FormRenderer, FormButton } from './form/renderer';
export { ShapeToJSXAdapter } from './form/compat';
export { renderList } from './list/render';
export { renderLink } from './list/link';
export { CustomerAvatar as Avatar } from './image/renderer';
export { Card, ContainerCard, StatCard, type CardProps, type ContainerCardProps } from './card/summary';
export { TableRenderer as DataTable } from './table/renderer';
export { FormShapeSchema as RecordFormSchema, type FormShape as RecordFormShape } from '../schema/form';
export { AvatarSchema, type AvatarShape } from '../schema/image';
export { LinkSchema, type Link as PageLink } from '../schema/link';
export { DisplayListSchema, type DisplayList } from '../schema/list';
