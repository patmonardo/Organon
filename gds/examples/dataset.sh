for f in dataset_gql_*.rs; do
  c=${f%.rs}
  echo $c:
  cargo run --example "$c"
done
