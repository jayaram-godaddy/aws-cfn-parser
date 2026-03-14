use aws_cfn_parser::parser::parse_template;
use std::collections::HashMap;

fn main() {
    let args: Vec<String> = std::env::args().collect();

    if args.len() < 2 {
        eprintln!("Usage: analyze_template <template-file>");
        std::process::exit(1);
    }

    let template_path = &args[1];

    println!("Analyzing CloudFormation Template");
    println!("{}", "=".repeat(80));
    println!("File: {}\n", template_path);

    match parse_template(template_path) {
        Ok(parsed) => {
            let resource_count = parsed.resources.len();
            let relationship_count = parsed.relationships.len();

            println!("✓ Successfully parsed template");
            println!("  Resources: {}", resource_count);
            println!("  Relationships: {}", relationship_count);
            println!();

            // List all resources by type
            println!("{}", "=".repeat(80));
            println!("AWS RESOURCES ({} total)", resource_count);
            println!("{}", "=".repeat(80));
            println!();

            // Group resources by type
            let mut resources_by_type: HashMap<String, Vec<String>> = HashMap::new();
            for resource in &parsed.resources {
                resources_by_type
                    .entry(resource.resource_type.clone())
                    .or_insert_with(Vec::new)
                    .push(resource.logical_id.clone());
            }

            // Sort by type name
            let mut types: Vec<_> = resources_by_type.keys().collect();
            types.sort();

            for resource_type in types {
                let resources = resources_by_type.get(resource_type).unwrap();
                println!("{} ({} instances)", resource_type, resources.len());
                for logical_id in resources {
                    println!("  - {}", logical_id);
                }
                println!();
            }

            // Show relationships
            if !parsed.relationships.is_empty() {
                println!("{}", "=".repeat(80));
                println!("RESOURCE RELATIONSHIPS ({} total)", relationship_count);
                println!("{}", "=".repeat(80));
                println!();

                // Group by relationship type
                let mut rels_by_type: HashMap<String, Vec<(String, String)>> = HashMap::new();
                for rel in &parsed.relationships {
                    let rel_type = format!("{:?}", rel.relationship_type);
                    rels_by_type
                        .entry(rel_type)
                        .or_insert_with(Vec::new)
                        .push((rel.from.clone(), rel.to.clone()));
                }

                // Show each relationship type
                let mut rel_types: Vec<_> = rels_by_type.keys().collect();
                rel_types.sort();

                for rel_type in rel_types {
                    let relationships = rels_by_type.get(rel_type).unwrap();
                    println!("{} Relationships ({})", rel_type, relationships.len());
                    println!("{}", "-".repeat(80));

                    for (from, to) in relationships {
                        // Get resource types
                        let from_type = parsed.resources.iter()
                            .find(|r| r.logical_id == *from)
                            .map(|r| r.resource_type.as_str())
                            .unwrap_or("Unknown");

                        let to_type = parsed.resources.iter()
                            .find(|r| r.logical_id == *to)
                            .map(|r| r.resource_type.as_str())
                            .unwrap_or("Unknown");

                        println!("  {} ({}) → {} ({})",
                            from,
                            from_type,
                            to,
                            to_type
                        );
                    }
                    println!();
                }

                // Show relationship graph in text format
                println!("{}", "=".repeat(80));
                println!("DEPENDENCY GRAPH");
                println!("{}", "=".repeat(80));
                println!();

                // Show resources with their dependencies
                for resource in &parsed.resources {
                    let outgoing: Vec<_> = parsed.relationships.iter()
                        .filter(|r| r.from == resource.logical_id)
                        .collect();

                    let incoming: Vec<_> = parsed.relationships.iter()
                        .filter(|r| r.to == resource.logical_id)
                        .collect();

                    if !outgoing.is_empty() || !incoming.is_empty() {
                        println!("{} ({})", resource.logical_id, resource.resource_type);

                        if !outgoing.is_empty() {
                            println!("  Depends on:");
                            for rel in outgoing {
                                let target_type = parsed.resources.iter()
                                    .find(|r| r.logical_id == rel.to)
                                    .map(|r| r.resource_type.as_str())
                                    .unwrap_or("Unknown");
                                println!("    → {} ({}) via {:?}",
                                    rel.to,
                                    target_type,
                                    rel.relationship_type
                                );
                            }
                        }

                        if !incoming.is_empty() {
                            println!("  Used by:");
                            for rel in incoming {
                                let source_type = parsed.resources.iter()
                                    .find(|r| r.logical_id == rel.from)
                                    .map(|r| r.resource_type.as_str())
                                    .unwrap_or("Unknown");
                                println!("    ← {} ({}) via {:?}",
                                    rel.from,
                                    source_type,
                                    rel.relationship_type
                                );
                            }
                        }

                        println!();
                    }
                }
            } else {
                println!("{}", "=".repeat(80));
                println!("No explicit relationships found");
                println!("{}", "=".repeat(80));
            }
        }
        Err(e) => {
            eprintln!("✗ Failed to parse template: {}", e);
            std::process::exit(1);
        }
    }
}
