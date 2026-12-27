import { makeInMemoryRepository } from './memory';
import {
  FormDBFormSchema,
  ContextShapeSchema,
  MorphShapeSchema,
  FormDBEntitySchema,
  PropertyShapeSchema,
  AspectShapeSchema,
  DialecticalFormSchema,
} from '../schema';

export const Repos = {
  form: () => makeInMemoryRepository(FormDBFormSchema),
  context: () => makeInMemoryRepository(ContextShapeSchema),
  morph: () => makeInMemoryRepository(MorphShapeSchema),
  entity: () => makeInMemoryRepository(FormDBEntitySchema),
  property: () => makeInMemoryRepository(PropertyShapeSchema),
  aspect: () => makeInMemoryRepository(AspectShapeSchema),
  dialecticalForm: () => makeInMemoryRepository(DialecticalFormSchema),
};
