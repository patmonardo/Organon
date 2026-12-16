import { notation, reading, studies } from '@model/baseframe';
import { BaseFrameView } from '@view/baseframe';

export const metadata = { title: 'BaseFrame Manager · Organon Dashboard' };

export default function BaseFrame() {
  return <BaseFrameView studies={studies} notation={notation} reading={reading} />;
}
