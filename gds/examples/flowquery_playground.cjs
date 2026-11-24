// Run from the repository root: node gds/examples/flowquery_playground.cjs
// Uses the original TypeScript FlowQuery source and its installed dependencies.
// This graph lives in RAM for this process; nothing is persisted.
const path = require('node:path');
const reference = path.resolve(__dirname, '../../ref/FlowQuery');
require(path.join(reference, 'node_modules/ts-node')).register({
    project: path.join(reference, 'tsconfig.json'),
    transpileOnly: true,
});
const FlowQuery = require(path.join(reference, 'src/index.node')).default;

async function run(statement) {
    console.log(`\n${statement.trim()}`);
    const query = new FlowQuery(statement);
    await query.run();
    if (query.results.length) console.table(query.results);
    return query;
}

async function main() {
    await run("USE GRAPH memorygraph($request, 'oculus-playground')");

    await run(`
        CREATE (m:Model {name: 'tagger'})
        CREATE (f:Feature {name: 'pos'})
        CREATE (m)-[:USES {note: 'initial'}]->(f)
        RETURN id(m) AS model_id, id(f) AS feature_id
    `);

    await run(`
        MATCH (m:Model)-[r:USES]->(f:Feature)
        RETURN m.name AS model, r.note AS note, f.name AS feature
    `);

    await run(`
        MATCH (m:Model)-[r:USES]->(f:Feature)
        SET m.name = 'revised tagger', r.note = 'revised'
        RETURN m.name AS model, r.note AS note, f.name AS feature
    `);

    await run(`
        MERGE (f:Feature {name: 'pos'})
        ON MATCH SET f.status = 'ready'
    `);
    // This checkout's MERGE RETURN can retain an earlier row value.
    // A fresh MATCH reads the committed property update.
    await run('MATCH (f:Feature) RETURN f.name AS feature, f.status AS status');

    await run(`
        MATCH (m:Model)
        DETACH DELETE m
    `);

    await run('MATCH (f:Feature) RETURN f.name AS remaining, f.status AS status');
}

main().catch(error => {
    console.error(error);
    process.exitCode = 1;
});
