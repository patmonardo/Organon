import type { OperationResult } from '@data/schema/base';
import type { ImageShape } from '@graphics/schema/image';

export abstract class Image<T extends ImageShape> {
  protected abstract create(): OperationResult<T>;

  protected edit(): OperationResult<T> {
    return this.create();
  }

  render(): OperationResult<T> {
    return this.create();
  }
}
