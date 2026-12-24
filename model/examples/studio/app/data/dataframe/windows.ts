import type { DoctrineStudies } from '../../schema/dataframe';

// Only observations enter the program. The Kernel recomputes the reference
// group and predecessor for each event from the editable input.
export function windowScript({ window_rows }: DoctrineStudies['windows'], placement: 'before' | 'after') {
  const values = (key: 'event' | 'run' | 'tick' | 'signal') => JSON.stringify(window_rows.map(row => row[key]));
  return `const df = tbl_def({
  event: i64(${values('event')}),
  run: str(${values('run')}),
  tick: i64(${values('tick')}),
  signal: i64(${values('signal')}),
});

const keep = col("event").ne(101);
const readings = select(
  ${placement === 'before' ? 'filter(df, keep)' : 'df'},
  col("event"), col("run"), col("signal"),
  col("signal").count().over("run").alias("n"),
  col("signal").mean().over("run").alias("mean"),
  col("event").shift(1).over("run", "tick")
    .alias("previous"),
);
${placement === 'after' ? 'filter(readings, keep);' : 'readings;'}`;
}
