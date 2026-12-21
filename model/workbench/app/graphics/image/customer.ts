import { CustomerImagePathSchema } from '@data/schema/customer';
import type { OperationResult } from '@data/schema/base';
import type { AvatarShape } from '@graphics/schema/image';
import { AvatarImage } from './avatar';

export class CustomerImage extends AvatarImage {
  constructor(config: Partial<AvatarShape>) {
    super({ alt: 'Customer image', size: { width: 100, height: 100 }, ...config });
  }

  protected create(): OperationResult<AvatarShape> {
    if (!CustomerImagePathSchema.safeParse(this.config.src).success) {
      return { status: 'error', data: null, message: 'Expected a local customer image' };
    }
    return super.create();
  }

  // The table already presents the customer's name alongside the avatar.
  static thumbnail(src?: string | null) {
    return new CustomerImage({ src: src ?? '', alt: '', size: { width: 28, height: 28 } }).render().data;
  }
}
