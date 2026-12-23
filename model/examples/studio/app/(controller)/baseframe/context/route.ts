import { BaseFrameController } from '@/controller/baseframe';

export function GET(request: Request) {
  return BaseFrameController.context(request);
}
