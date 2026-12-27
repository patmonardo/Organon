export function windowScript(placement: 'before' | 'after') {
  return `const df = tbl_def({
  event: i64([102, 203, 101, 201, 103, 202]),
  run: str(["red", "blue", "red", "blue", "red", "blue"]),
  tick: i64([2, 3, 1, 1, 3, 2]),
  signal: i64([12, 4, 20, 8, 4, 6]),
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
