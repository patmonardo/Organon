import { ReactNode } from 'react';
import type { ButtonControl } from '@graphics/schema/button';
import { ButtonRenderer } from './renderer';

/**
 * Abstract base class for all button types
 */
export abstract class Button<T extends ButtonControl> {
  /**
   * Get the button shape configuration
   */
  protected abstract getButtonShape(): T;

  /**
   * Render the button as a React component
   */
  public render(): ReactNode {
    const shape = this.getButtonShape();
    return this.renderButton(shape);
  }

  /**
   * Render implementation - uses adapter
   */
  protected renderButton(shape: T): ReactNode {
    return <ButtonRenderer shape={shape} />;
  }
}
