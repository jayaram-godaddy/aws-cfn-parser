use crate::cfn_yaml;
use crate::models::{CfnResource, ParsedTemplate, RelationshipType, ResourceRelationship};
use crate::validator;
use anyhow::{Context, Result};
use serde_json::Value;
use std::collections::HashMap;
use std::fs;

/// Parse a CloudFormation template file (YAML or JSON)
pub fn parse_template(file_path: &str) -> Result<ParsedTemplate> {
    let content = fs::read_to_string(file_path)
        .context("Failed to read template file")?;

    // Check if this is actually a CloudFormation template
    if !validator::is_cloudformation_template(&content, file_path) {
        anyhow::bail!("File is not a CloudFormation template (might be CodeBuild spec, GitHub workflow, K8s manifest, or test data)");
    }

    let template_value: Value = if file_path.ends_with(".yaml") || file_path.ends_with(".yml") {
        // Use CFN-aware YAML parser that handles intrinsic functions
        cfn_yaml::parse_cfn_yaml(&content)
            .context("Failed to parse YAML template")?
    } else {
        serde_json::from_str(&content)
            .context("Failed to parse JSON template")?
    };

    // Validate basic template structure
    validator::validate_template_structure(&template_value)?;

    // Handle Fn::ForEach expansion if present
    let expanded_template = expand_foreach(&template_value)?;

    let resources = extract_resources(&expanded_template)?;
    let relationships = analyze_relationships(&resources, &expanded_template)?;

    Ok(ParsedTemplate {
        resources,
        relationships,
    })
}

/// Expand Fn::ForEach loops in the template
/// Fn::ForEach creates multiple resources from a loop construct
fn expand_foreach(template: &Value) -> Result<Value> {
    if !template.is_object() {
        return Ok(template.clone());
    }

    let mut expanded = template.clone();
    let obj = expanded.as_object_mut().unwrap();

    // Check if Resources section has Fn::ForEach
    if let Some(resources) = obj.get("Resources").and_then(|r| r.as_object()) {
        let mut new_resources = serde_json::Map::new();

        for (key, value) in resources {
            if key.starts_with("Fn::ForEach::") {
                // This is a ForEach loop - expand it
                if let Some(expanded_items) = expand_foreach_loop(key, value)? {
                    for (expanded_key, expanded_value) in expanded_items {
                        new_resources.insert(expanded_key, expanded_value);
                    }
                }
            } else {
                // Regular resource
                new_resources.insert(key.clone(), value.clone());
            }
        }

        obj.insert("Resources".to_string(), Value::Object(new_resources));
    }

    // Also handle Fn::ForEach in Outputs
    if let Some(outputs) = obj.get("Outputs").and_then(|o| o.as_object()) {
        let mut new_outputs = serde_json::Map::new();

        for (key, value) in outputs {
            if key.starts_with("Fn::ForEach::") {
                // This is a ForEach loop in outputs - for now, skip it
                // Full implementation would expand these too
                continue;
            } else {
                new_outputs.insert(key.clone(), value.clone());
            }
        }

        obj.insert("Outputs".to_string(), Value::Object(new_outputs));
    }

    Ok(expanded)
}

/// Expand a single Fn::ForEach loop
fn expand_foreach_loop(
    _loop_name: &str,
    loop_def: &Value,
) -> Result<Option<serde_json::Map<String, Value>>> {
    // Fn::ForEach format:
    // Fn::ForEach::LoopName:
    //   - Identifier      # Variable name
    //   - [A, B, C]      # Collection to iterate
    //   - Resource${}:   # Template with ${Identifier}
    //       Type: ...

    if !loop_def.is_array() {
        return Ok(None);
    }

    let loop_array = loop_def.as_array().unwrap();
    if loop_array.len() != 3 {
        return Ok(None);
    }

    // Extract loop components
    let identifier = loop_array[0].as_str();
    let collection = loop_array[1].as_array();
    let resource_template = &loop_array[2];

    if identifier.is_none() || collection.is_none() {
        return Ok(None);
    }

    let identifier = identifier.unwrap();
    let collection = collection.unwrap();

    // Expand the loop
    let mut expanded_resources = serde_json::Map::new();

    for item in collection {
        let item_value = if let Some(s) = item.as_str() {
            s
        } else {
            continue;
        };

        // Expand resource template for this iteration
        if let Some(obj) = resource_template.as_object() {
            for (template_key, template_value) in obj {
                // Replace ${Identifier} with actual value
                let expanded_key = template_key.replace(&format!("${{{}}}", identifier), item_value);
                let expanded_value = expand_template_string(template_value, identifier, item_value);

                expanded_resources.insert(expanded_key, expanded_value);
            }
        }
    }

    Ok(Some(expanded_resources))
}

/// Recursively replace ${Identifier} in template values
fn expand_template_string(value: &Value, identifier: &str, replacement: &str) -> Value {
    match value {
        Value::String(s) => {
            let expanded = s.replace(&format!("${{{}}}", identifier), replacement);
            Value::String(expanded)
        }
        Value::Array(arr) => {
            let expanded: Vec<Value> = arr
                .iter()
                .map(|v| expand_template_string(v, identifier, replacement))
                .collect();
            Value::Array(expanded)
        }
        Value::Object(obj) => {
            let mut expanded = serde_json::Map::new();
            for (k, v) in obj {
                let expanded_key = k.replace(&format!("${{{}}}", identifier), replacement);
                let expanded_value = expand_template_string(v, identifier, replacement);
                expanded.insert(expanded_key, expanded_value);
            }
            Value::Object(expanded)
        }
        _ => value.clone(),
    }
}

/// Extract resources from the CloudFormation template
fn extract_resources(template: &Value) -> Result<Vec<CfnResource>> {
    let resources_obj = template
        .get("Resources")
        .and_then(|r| r.as_object())
        .context("Template must have a Resources section")?;

    let mut resources = Vec::new();

    for (logical_id, resource_def) in resources_obj {
        let resource_type = resource_def
            .get("Type")
            .and_then(|t| t.as_str())
            .context(format!("Resource {} missing Type", logical_id))?
            .to_string();

        let properties = resource_def
            .get("Properties")
            .cloned()
            .unwrap_or(Value::Null);

        resources.push(CfnResource {
            logical_id: logical_id.clone(),
            resource_type,
            properties,
        });
    }

    Ok(resources)
}

/// Analyze relationships between resources
fn analyze_relationships(
    resources: &[CfnResource],
    template: &Value,
) -> Result<Vec<ResourceRelationship>> {
    let mut relationships = Vec::new();

    // Extract relationships from Resources section
    if let Some(resources_obj) = template.get("Resources").and_then(|r| r.as_object()) {
        for (logical_id, resource_def) in resources_obj {
            // Check for explicit DependsOn
            if let Some(depends_on) = resource_def.get("DependsOn") {
                if let Some(dep) = depends_on.as_str() {
                    relationships.push(ResourceRelationship {
                        from: logical_id.clone(),
                        to: dep.to_string(),
                        relationship_type: RelationshipType::DependsOn,
                    });
                } else if let Some(deps) = depends_on.as_array() {
                    for dep in deps {
                        if let Some(dep_str) = dep.as_str() {
                            relationships.push(ResourceRelationship {
                                from: logical_id.clone(),
                                to: dep_str.to_string(),
                                relationship_type: RelationshipType::DependsOn,
                            });
                        }
                    }
                }
            }

            // Analyze properties for references
            if let Some(properties) = resource_def.get("Properties") {
                find_references(logical_id, properties, &mut relationships);
            }
        }
    }

    // Analyze network-specific relationships
    add_network_relationships(resources, &mut relationships);

    Ok(relationships)
}

/// Recursively find Ref and GetAtt references in properties
fn find_references(
    from_id: &str,
    value: &Value,
    relationships: &mut Vec<ResourceRelationship>,
) {
    match value {
        Value::Object(map) => {
            // Check for Ref
            if let Some(ref_value) = map.get("Ref").and_then(|v| v.as_str()) {
                // Skip AWS pseudo parameters
                if !ref_value.starts_with("AWS::") {
                    relationships.push(ResourceRelationship {
                        from: from_id.to_string(),
                        to: ref_value.to_string(),
                        relationship_type: RelationshipType::Reference,
                    });
                }
            }
            // Check for Fn::GetAtt
            else if let Some(getatt) = map.get("Fn::GetAtt") {
                if let Some(arr) = getatt.as_array() {
                    if let Some(target) = arr.first().and_then(|v| v.as_str()) {
                        relationships.push(ResourceRelationship {
                            from: from_id.to_string(),
                            to: target.to_string(),
                            relationship_type: RelationshipType::Reference,
                        });
                    }
                }
            }
            // Recursively search nested objects
            else {
                for val in map.values() {
                    find_references(from_id, val, relationships);
                }
            }
        }
        Value::Array(arr) => {
            for val in arr {
                find_references(from_id, val, relationships);
            }
        }
        _ => {}
    }
}

/// Add network-specific relationships (VPC contains Subnet, etc.)
fn add_network_relationships(
    resources: &[CfnResource],
    relationships: &mut Vec<ResourceRelationship>,
) {
    // Map of VPC -> Subnets
    let mut vpc_to_subnets: HashMap<String, Vec<String>> = HashMap::new();

    // Find subnets and their VPCs
    for resource in resources {
        if resource.resource_type == "AWS::EC2::Subnet" {
            if let Some(vpc_ref) = find_property_ref(&resource.properties, "VpcId") {
                vpc_to_subnets
                    .entry(vpc_ref)
                    .or_insert_with(Vec::new)
                    .push(resource.logical_id.clone());
            }
        }
    }

    // Add Contains relationships for VPC -> Subnet
    for (vpc_id, subnets) in vpc_to_subnets {
        for subnet_id in subnets {
            relationships.push(ResourceRelationship {
                from: vpc_id.clone(),
                to: subnet_id,
                relationship_type: RelationshipType::Contains,
            });
        }
    }
}

/// Find a property reference (Ref) in a properties object
fn find_property_ref(properties: &Value, property_name: &str) -> Option<String> {
    properties
        .get(property_name)?
        .get("Ref")
        .and_then(|v| v.as_str())
        .map(|s| s.to_string())
}
