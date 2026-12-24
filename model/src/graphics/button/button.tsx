'use client';

import type { ButtonShape, ButtonControl } from '../../schema/button';
import { ButtonRenderer as Control } from './renderer';

type ButtonProps = ButtonControl & Partial<Pick<ButtonShape, 'id' | 'name'>>;

export function ButtonRenderer({ shape }: { shape: ButtonProps }) {
  return <Control shape={shape} />;
}
