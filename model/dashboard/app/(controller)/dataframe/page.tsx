import { arithmetic, labels, nested, selection, studies } from '@model/dataframe';
import { DataFrameLessons } from '@view/dataframe/lessons';

export const metadata = { title: 'DataFrame · Organon Dashboard' };

export default function DataFrame() {
  return <DataFrameLessons arithmetic={arithmetic} selection={selection} labels={labels} nested={nested} studies={studies} />;
}
