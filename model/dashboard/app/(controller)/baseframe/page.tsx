import { notation, reading, studies } from '@model/baseframe';
import { BaseFrameDesign } from '@view/baseframe-design';

export const metadata = { title: 'BaseFrame · Organon Dashboard' };

export default function BaseFrame() {
  return <BaseFrameDesign studies={studies} notation={notation} reading={reading} />;
}
