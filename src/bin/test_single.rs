use aws_cfn_parser::parser::parse_template;
use std::env;

fn main() {
    let args: Vec<String> = env::args().collect();

    if args.len() < 2 {
        eprintln!("Usage: {} <template-file>", args[0]);
        std::process::exit(1);
    }

    let file_path = &args[1];
    println!("Parsing: {}\n", file_path);

    match parse_template(file_path) {
        Ok(parsed) => {
            println!("✓ SUCCESS");
            println!("Resources: {}", parsed.resources.len());
            println!("Relationships: {}", parsed.relationships.len());
            println!("\nResources:");
            for resource in &parsed.resources {
                println!("  - {} ({})", resource.logical_id, resource.resource_type);
            }
            println!("\nRelationships:");
            for rel in &parsed.relationships {
                println!("  - {} -> {} ({:?})", rel.from, rel.to, rel.relationship_type);
            }
        }
        Err(e) => {
            eprintln!("✗ FAILED");
            eprintln!("Error: {}", e);
            eprintln!("\nError chain:");
            let mut current = e.source();
            while let Some(cause) = current {
                eprintln!("  Caused by: {}", cause);
                current = cause.source();
            }
            std::process::exit(1);
        }
    }
}
