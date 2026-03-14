use aws_cfn_parser::parser::parse_template;

fn main() {
    let files = vec![
        "./aws-cloudformation-templates-main/CloudFormation/fn-foreach-ddb.yaml",
        "./aws-cloudformation-templates-main/CloudFormation/fn-foreach-ddb.json",
        "./aws-cloudformation-templates-main/CloudFormation/fn-foreach-s3-outputs.yaml",
        "./aws-cloudformation-templates-main/CloudFormation/fn-foreach-s3-outputs.json",
    ];

    for file in files {
        println!("\n{}", "=".repeat(60));
        println!("Testing: {}", file);
        println!("{}", "=".repeat(60));

        match parse_template(file) {
            Ok(parsed) => {
                println!("✓ SUCCESS");
                println!("  Resources: {}", parsed.resources.len());
                println!("  Relationships: {}", parsed.relationships.len());

                println!("\n  Resources:");
                for resource in &parsed.resources {
                    println!("    - {} ({})", resource.logical_id, resource.resource_type);
                }
            }
            Err(e) => {
                println!("✗ FAILED: {}", e);
            }
        }
    }
}
