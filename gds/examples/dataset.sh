for f in dataset_*gql*.rs; do
  c=${f%.rs}
  echo $c:
  cargo run --example "$c"
done
