/**
 * React UI Components
 *
 * Basic dashboard components (Button, Card, List, etc.)
 */

// Button Components
export * from './button/button';
export * from './button/link';

// Card Components
export * from './card/card';
export * from './card/primitives';

// List Components
export * from './list/list';
export * from './list/breadcrumbs';
export * from './list/pagination';
export * from './list/navlinks';
export * from './list/sidenav';

// Search Components
export * from './search/search';

// Table Components
export * from './table/table';

// Text Components
export * from './text/text';

// Loading Skeletons
export * from './skeleton/skeletons';

// Theme
export * from './theme';
export * from './theme/typography';

// Utilities
export { cn } from './lib/utils';

// Reusable Dashboard components and their validated Shape inputs.
export { RecordForm, type RecordActions, type RecordDraft } from './form/record';
export { ShapeToJSXAdapter } from './adapter/jsx';
export { renderList } from './list/render';
export { renderLink } from './list/link';
export { CustomerAvatar as Avatar } from './image/renderer';
export { Card, ContainerCard, StatCard, type CardProps, type ContainerCardProps } from './card/summary';
export { TableShapeAdapter } from './table/adapter';
export { TableRenderer as DataTable } from './table/renderer';
export { FormShapeSchema as RecordFormSchema, type FormShape as RecordFormShape } from '../../schema/graphics/form';
export { ImageShapeSchema as AvatarSchema, type ImageShape as AvatarShape } from '../../schema/graphics/image';
export { LinkSchema, type Link as PageLink } from '../../schema/graphics/link';
export { ListShapeSchema as DisplayListSchema, type ListShape as DisplayList } from '../../schema/graphics/list';
