//! Validate the optional artifacts attached to a Form evaluation.

use serde_json::Value;

pub(crate) fn parse_form_eval_hook_artifacts(request: &Value) -> Result<Value, String> {
    let Some(artifacts) = request.get("artifacts") else {
        return Ok(serde_json::json!({
            "enabled": false,
            "validated": false,
        }));
    };

    let artifact_obj = artifacts
        .as_object()
        .ok_or_else(|| "artifacts must be an object when provided".to_string())?;

    let mut validated = false;
    let mut hook_payload = serde_json::Map::new();

    if let Some(store_contract) = artifact_obj.get("storeContract") {
        let store_obj = store_contract
            .as_object()
            .ok_or_else(|| "artifacts.storeContract must be an object".to_string())?;
        if !(store_obj.contains_key("formCatalog")
            && store_obj.contains_key("factStore")
            && store_obj.contains_key("knowledgeStore"))
        {
            return Err(
                "artifacts.storeContract must contain formCatalog, factStore, and knowledgeStore"
                    .to_string(),
            );
        }

        if let Some(fact_store) = store_obj.get("factStore") {
            let fact_store_obj = fact_store
                .as_object()
                .ok_or_else(|| "artifacts.storeContract.factStore must be an object".to_string())?;

            if let Some(data_access) = fact_store_obj.get("dataAccess") {
                let data_access_obj = data_access.as_object().ok_or_else(|| {
                    "artifacts.storeContract.factStore.dataAccess must be an object".to_string()
                })?;

                let polars = data_access_obj
                    .get("polars")
                    .and_then(Value::as_object)
                    .ok_or_else(|| {
                        "artifacts.storeContract.factStore.dataAccess.polars must be an object"
                            .to_string()
                    })?;
                let kernel = data_access_obj
                    .get("kernel")
                    .and_then(Value::as_object)
                    .ok_or_else(|| {
                        "artifacts.storeContract.factStore.dataAccess.kernel must be an object"
                            .to_string()
                    })?;

                let polars_postgres = polars
                    .get("postgres")
                    .and_then(Value::as_str)
                    .ok_or_else(|| {
                        "artifacts.storeContract.factStore.dataAccess.polars.postgres must be a string"
                            .to_string()
                    })?;
                let polars_filesystem = polars
                    .get("filesystem")
                    .and_then(Value::as_str)
                    .ok_or_else(|| {
                        "artifacts.storeContract.factStore.dataAccess.polars.filesystem must be a string"
                            .to_string()
                    })?;
                let kernel_neo4j =
                    kernel.get("neo4j").and_then(Value::as_str).ok_or_else(|| {
                        "artifacts.storeContract.factStore.dataAccess.kernel.neo4j must be a string"
                            .to_string()
                    })?;
                let kernel_postgres = kernel
                    .get("postgres")
                    .and_then(Value::as_str)
                    .ok_or_else(|| {
                        "artifacts.storeContract.factStore.dataAccess.kernel.postgres must be a string"
                            .to_string()
                    })?;
                let kernel_filesystem = kernel
                    .get("filesystem")
                    .and_then(Value::as_str)
                    .ok_or_else(|| {
                        "artifacts.storeContract.factStore.dataAccess.kernel.filesystem must be a string"
                            .to_string()
                    })?;

                hook_payload.insert(
                    "factStoreDataAccess".to_string(),
                    serde_json::json!({
                        "polars": {
                            "postgres": polars_postgres,
                            "filesystem": polars_filesystem,
                        },
                        "kernel": {
                            "neo4j": kernel_neo4j,
                            "postgres": kernel_postgres,
                            "filesystem": kernel_filesystem,
                        }
                    }),
                );
            }

            if let Some(agent_monitoring) = fact_store_obj.get("agentMonitoring") {
                let monitoring_obj = agent_monitoring.as_object().ok_or_else(|| {
                    "artifacts.storeContract.factStore.agentMonitoring must be an object"
                        .to_string()
                })?;

                let enabled = monitoring_obj
                    .get("enabled")
                    .and_then(Value::as_bool)
                    .ok_or_else(|| {
                        "artifacts.storeContract.factStore.agentMonitoring.enabled must be a boolean"
                            .to_string()
                    })?;
                let scope = monitoring_obj
                    .get("scope")
                    .and_then(Value::as_str)
                    .ok_or_else(|| {
                        "artifacts.storeContract.factStore.agentMonitoring.scope must be a string"
                            .to_string()
                    })?;
                let channels = monitoring_obj
                    .get("channels")
                    .and_then(Value::as_array)
                    .ok_or_else(|| {
                        "artifacts.storeContract.factStore.agentMonitoring.channels must be an array"
                            .to_string()
                    })?;

                hook_payload.insert(
                    "factStoreAgentMonitoring".to_string(),
                    serde_json::json!({
                        "enabled": enabled,
                        "scope": scope,
                        "channelCount": channels.len(),
                    }),
                );
            }
        }

        hook_payload.insert("storeContract".to_string(), store_contract.clone());
        validated = true;
    }

    if let Some(doctrine) = artifact_obj.get("doctrine") {
        let doctrine_obj = doctrine
            .as_object()
            .ok_or_else(|| "artifacts.doctrine must be an object".to_string())?;

        let authority = doctrine_obj
            .get("authority")
            .and_then(Value::as_str)
            .ok_or_else(|| "artifacts.doctrine.authority must be a string".to_string())?;
        let substrate = doctrine_obj
            .get("substrate")
            .and_then(Value::as_str)
            .ok_or_else(|| "artifacts.doctrine.substrate must be a string".to_string())?;
        let kernel_role = doctrine_obj
            .get("kernelRole")
            .and_then(Value::as_str)
            .ok_or_else(|| "artifacts.doctrine.kernelRole must be a string".to_string())?;

        hook_payload.insert(
            "doctrine".to_string(),
            serde_json::json!({
                "authority": authority,
                "substrate": substrate,
                "kernelRole": kernel_role,
            }),
        );
        validated = true;
    }

    if let Some(boundary_contract) = artifact_obj.get("boundaryContract") {
        let boundary_obj = boundary_contract
            .as_object()
            .ok_or_else(|| "artifacts.boundaryContract must be an object".to_string())?;

        let epistemic_processor = boundary_obj
            .get("epistemicProcessor")
            .and_then(Value::as_object)
            .ok_or_else(|| {
                "artifacts.boundaryContract.epistemicProcessor must be an object".to_string()
            })?;
        let transcendental_kernel = boundary_obj
            .get("transcendentalKernel")
            .and_then(Value::as_object)
            .ok_or_else(|| {
                "artifacts.boundaryContract.transcendentalKernel must be an object".to_string()
            })?;
        let handoff = boundary_obj
            .get("handoff")
            .and_then(Value::as_object)
            .ok_or_else(|| "artifacts.boundaryContract.handoff must be an object".to_string())?;

        let epistemic_mode = epistemic_processor
            .get("mode")
            .and_then(Value::as_str)
            .ok_or_else(|| {
                "artifacts.boundaryContract.epistemicProcessor.mode must be a string".to_string()
            })?;
        let transcendental_mode = transcendental_kernel
            .get("mode")
            .and_then(Value::as_str)
            .ok_or_else(|| {
                "artifacts.boundaryContract.transcendentalKernel.mode must be a string".to_string()
            })?;

        let invariants = handoff
            .get("invariants")
            .and_then(Value::as_array)
            .ok_or_else(|| {
                "artifacts.boundaryContract.handoff.invariants must be an array".to_string()
            })?;
        let proof_obligations = handoff
            .get("proofObligations")
            .and_then(Value::as_array)
            .ok_or_else(|| {
                "artifacts.boundaryContract.handoff.proofObligations must be an array".to_string()
            })?;

        if invariants.is_empty() {
            return Err(
                "artifacts.boundaryContract.handoff.invariants must contain at least one entry"
                    .to_string(),
            );
        }
        if proof_obligations.is_empty() {
            return Err("artifacts.boundaryContract.handoff.proofObligations must contain at least one entry".to_string());
        }

        hook_payload.insert(
            "boundaryContract".to_string(),
            serde_json::json!({
                "epistemicMode": epistemic_mode,
                "transcendentalMode": transcendental_mode,
                "invariantCount": invariants.len(),
                "proofObligationCount": proof_obligations.len(),
            }),
        );
        validated = true;
    }

    if let Some(ontology_image) = artifact_obj.get("ontologyImage") {
        let image_obj = ontology_image
            .as_object()
            .ok_or_else(|| "artifacts.ontologyImage must be an object".to_string())?;

        let tables = image_obj
            .get("tables")
            .and_then(Value::as_object)
            .ok_or_else(|| "artifacts.ontologyImage.tables must be an object".to_string())?;

        let models = tables
            .get("models")
            .and_then(Value::as_array)
            .ok_or_else(|| "artifacts.ontologyImage.tables.models must be an array".to_string())?;
        let features = tables
            .get("features")
            .and_then(Value::as_array)
            .ok_or_else(|| {
                "artifacts.ontologyImage.tables.features must be an array".to_string()
            })?;
        let queries = tables
            .get("queries")
            .and_then(Value::as_array)
            .ok_or_else(|| "artifacts.ontologyImage.tables.queries must be an array".to_string())?;
        let constraints = tables
            .get("constraints")
            .and_then(Value::as_array)
            .ok_or_else(|| {
                "artifacts.ontologyImage.tables.constraints must be an array".to_string()
            })?;

        hook_payload.insert(
            "ontologyImage".to_string(),
            serde_json::json!({
                "imageId": image_obj.get("imageId").cloned().unwrap_or(Value::Null),
                "engine": image_obj.get("engine").cloned().unwrap_or(Value::Null),
                "tableCounts": {
                    "models": models.len(),
                    "features": features.len(),
                    "queries": queries.len(),
                    "constraints": constraints.len(),
                }
            }),
        );
        validated = true;
    }

    Ok(serde_json::json!({
        "enabled": validated,
        "validated": validated,
        "hooks": hook_payload,
    }))
}
