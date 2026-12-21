import type { OperationResult } from '@data/schema/base';
import { AvatarSchema, type AvatarShape } from '@graphics/schema/image';
import { Image } from './image';

export class AvatarImage extends Image<AvatarShape> {
  constructor(protected readonly config: Partial<AvatarShape>) {
    super();
  }

  protected create(): OperationResult<AvatarShape> {
    const result = AvatarSchema.safeParse({
      alt: 'User avatar', size: { width: 40, height: 40, aspectRatio: '1/1' },
      ...this.config,
    });
    return result.success
      ? { status: 'success', data: result.data, message: 'Avatar ready' }
      : { status: 'error', data: null, message: 'Invalid avatar configuration' };
  }
}
