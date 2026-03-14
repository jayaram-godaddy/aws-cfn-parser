use aws_cfn_parser::parser::parse_template;

fn main() {
    let files = vec![
        "./aws-cloudformation-templates-main/Solutions/CodeBuildAndCodePipeline/cloudformation-codebuild-template.yaml",
        "./aws-cloudformation-templates-main/Solutions/CodeBuildAndCodePipeline/cloudformation-codebuild-template.json",
    ];

    println!("Testing previously misclassified CloudFormation templates:\n");

    for file in files {
        println!("File: {}", file);
        match parse_template(file) {
            Ok(parsed) => {
                println!("  ✓ SUCCESS");
                println!("  Resources: {}", parsed.resources.len());
                println!("  Relationships: {}", parsed.relationships.len());
            }
            Err(e) => {
                println!("  ✗ FAILED: {}", e);
            }
        }
        println!();
    }
}
