use std::collections::BTreeMap;

use gds::types::graph_store::GraphStoreRead;
use relate::{Database, Value};

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let database = Database::open(":memory:")?;
    let mut connection = database.connect()?;
    connection.query(
        "CREATE (:Person {name: 'Ada'})-[:KNOWS]->(:Person {name: 'Grace'})
                -[:KNOWS]->(:Person {name: 'Noor'})",
    )?;

    let neighbors = connection.query_with_params(
        "MATCH (:Person {name: $name})-[:KNOWS]->(friend:Person)
         RETURN friend.name AS friend",
        BTreeMap::from([("name".to_owned(), Value::String("Ada".into()))]),
    )?;
    assert_eq!(neighbors.header.columns, ["friend"]);
    assert_eq!(neighbors.rows, [vec![Value::String("Grace".into())]]);
    println!(
        "Relate Cypher one-hop match: Ada -> {}",
        neighbors.rows[0][0]
    );

    let paths = connection.query(
        "MATCH (start:Person)-[:KNOWS]->(via:Person)-[:KNOWS]->(end:Person)
         RETURN start.name AS start, via.name AS via, end.name AS end",
    )?;
    assert_eq!(paths.header.columns, ["start", "via", "end"]);
    assert_eq!(
        paths.rows,
        [vec![
            Value::String("Ada".into()),
            Value::String("Grace".into()),
            Value::String("Noor".into()),
        ]]
    );
    let path = &paths.rows[0];
    println!(
        "Relate Cypher two-hop match: {} -> {} -> {}",
        path[0], path[1], path[2]
    );

    println!(
        "Organon read interface type: {}",
        std::any::type_name::<dyn GraphStoreRead>()
    );
    Ok(())
}
