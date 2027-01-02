// Run in ref/flowquery with its own dependencies. No network or persistent graph.
const assert = require("node:assert/strict");
const Runner = require("./src/compute/runner").default;
const { cases, started, operators } = JSON.parse(require("node:fs").readFileSync(0, "utf8"));

async function column(query) {
    const runner = new Runner(query);
    await runner.run();
    return JSON.parse(JSON.stringify(runner.results)).map(row => {
        const cells = Object.values(row);
        assert.equal(cells.length, 1, query);
        return cells[0];
    });
}

const key = f => f.category + "/" + f.name;
const parameter = p => [p.name, p.type, p.required ?? true];

function signature(native, reference) {
    assert.equal(native.output.type, reference.output.type, key(native));
    if (reference.output.items?.type) {
        assert.equal(native.output.items.type, reference.output.items.type, key(native));
    }
    const params = reference.parameters.map(parameter);
    // These signatures follow accepted calls, including omitted arguments.
    if (["join", "round", "split", "substring"].includes(native.name)) params.at(-1)[2] = false;
    if (native.name === "stringify") params.push(["indent", "integer", false]);
    assert.deepEqual(native.parameters.map(parameter), params, key(native));
}

// Keep order, multiplicity, public properties and endpoints. Memorygraph uses
// numeric IDs and BaseFrame carries additional graph columns on Path records.
const node = n => ({ id: String(n.id), name: n.name });
const link = e => ({
    id: String(e.id), type: e.type, properties: e.properties,
    startNode: node(e.startNode), endNode: node(e.endNode),
});

function comparable(name, value) {
    switch (name) {
        case "id": return String(value);
        case "nodes": return value.map(node);
        case "relationships": return value.map(link);
        case "functions": return value.map(key);
        case "rand": return typeof value === "number" && value >= 0 && value < 1;
        case "timestamp": return Number.isSafeInteger(value) && value >= started && value <= Date.now();
        default: return value;
    }
}

async function main() {
    const definitions = require("./src/parsing/expressions/operator");
    const names = Object.keys(definitions).filter(name =>
        definitions[name]?.prototype instanceof definitions.Operator);
    assert.deepEqual(operators.map(op => op.name).sort(), names.sort());
    for (const { expression, value } of operators) {
        // Predicate operators in FlowQuery expose 1 and 0.
        const expected = typeof value === "boolean" ? Number(value) : value;
        assert.deepEqual(await column("RETURN " + expression + " AS value"), [expected], expression);
    }
    const [catalog] = await column("RETURN functions() AS catalog");
    const entries = catalog.filter(f => f.category !== "async");
    assert.deepEqual(cases.map(c => key(c.entry)).sort(), entries.map(key).sort());
    const lookup = new Map(entries.map(f => [key(f), f]));
    await column("USE GRAPH memorygraph($request)");
    try {
        await column("CREATE (a:Item {name:'alpha'}) CREATE (b:Item {name:'beta'}) " +
            "CREATE (a)-[:USES {weight:4}]->(b) RETURN id(a) AS id");
        for (const { entry, results } of cases) {
            signature(entry, lookup.get(key(entry)));
            for (const [i, query] of entry.examples.entries()) {
                const project = value => comparable(entry.name, value);
                const expected = (await column(query)).map(project);
                if (entry.name === "rand" || entry.name === "timestamp") {
                    assert.deepEqual(expected, [true], query);
                }
                assert.deepEqual(results[i].map(project), expected, query);
            }
        }
    } finally {
        await column("DROP GRAPH");
    }
}

main().catch(error => { console.error(error); process.exitCode = 1; });
