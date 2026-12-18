import type { OperationResult } from '@data/schema/base';
import { ImageShapeSchema, type ImageShape } from '@graphics/schema/image';
import { Image } from './image';

export class AvatarImage extends Image<ImageShape> {
  constructor(protected readonly config: Partial<ImageShape>) {
    super();
  }

  protected create(): OperationResult<ImageShape> {
    const result = ImageShapeSchema.safeParse({
      alt: 'User avatar', size: { width: 40, height: 40, aspectRatio: '1/1' },
      ...this.config,
    });
    return result.success
      ? { status: 'success', data: result.data, message: 'Avatar ready' }
      : { status: 'error', data: null, message: 'Invalid avatar configuration' };
  }
}
