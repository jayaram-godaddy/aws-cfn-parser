use aws_cfn_parser::parser::parse_template;
use std::fs;
use std::path::{Path, PathBuf};
use walkdir::WalkDir;

fn main() {
    let samples_dir = "./aws-cloudformation-templates-main";
    let organized_dir = "./organized-templates";

    // Create organized directory structure
    fs::create_dir_all(format!("{}/valid-cfn-templates", organized_dir)).unwrap();
    fs::create_dir_all(format!("{}/non-cfn-files/rain-modules", organized_dir)).unwrap();
    fs::create_dir_all(format!("{}/non-cfn-files/codebuild-buildspecs", organized_dir)).unwrap();
    fs::create_dir_all(format!("{}/non-cfn-files/test-events", organized_dir)).unwrap();
    fs::create_dir_all(format!("{}/non-cfn-files/config-files", organized_dir)).unwrap();
    fs::create_dir_all(format!("{}/non-cfn-files/kubernetes", organized_dir)).unwrap();
    fs::create_dir_all(format!("{}/non-cfn-files/github-workflows", organized_dir)).unwrap();

    let mut valid_count = 0;
    let mut rain_count = 0;
    let mut buildspec_count = 0;
    let mut test_event_count = 0;
    let mut config_count = 0;
    let mut k8s_count = 0;
    let mut github_count = 0;

    println!("Organizing AWS CloudFormation sample templates...\n");

    // Find all template files
    let template_files: Vec<PathBuf> = WalkDir::new(samples_dir)
        .into_iter()
        .filter_map(|e| e.ok())
        .filter(|e| {
            let path = e.path();
            path.is_file()
                && (path.extension().and_then(|s| s.to_str()) == Some("yaml")
                    || path.extension().and_then(|s| s.to_str()) == Some("yml")
                    || path.extension().and_then(|s| s.to_str()) == Some("json"))
        })
        .map(|e| e.path().to_path_buf())
        .collect();

    let total_files = template_files.len();
    println!("Found {} YAML/JSON files to organize\n", total_files);

    for template_path in template_files {
        let relative_path = template_path
            .strip_prefix(samples_dir)
            .unwrap_or(&template_path);

        match parse_template(template_path.to_str().unwrap()) {
            Ok(_) => {
                // Valid CFN template - copy to valid-cfn-templates maintaining structure
                let target_path = Path::new(organized_dir)
                    .join("valid-cfn-templates")
                    .join(relative_path);

                if let Some(parent) = target_path.parent() {
                    fs::create_dir_all(parent).ok();
                }
                fs::copy(&template_path, &target_path).ok();
                valid_count += 1;
                println!("✓ {}", relative_path.display());
            }
            Err(e) => {
                let error_msg = e.to_string();
                let path_str = template_path.to_str().unwrap();

                // Categorize based on error message or path
                let target_subdir = if error_msg.contains("Rain module") {
                    rain_count += 1;
                    "rain-modules"
                } else if path_str.contains("buildspec") ||
                          (error_msg.contains("CodeBuild") && path_str.contains(".yml")) {
                    buildspec_count += 1;
                    "codebuild-buildspecs"
                } else if path_str.contains("/events/") ||
                          error_msg.contains("must have a Resources section") {
                    test_event_count += 1;
                    "test-events"
                } else if path_str.contains("cdk.json") ||
                          path_str.contains("config.json") ||
                          path_str.contains("bandit") {
                    config_count += 1;
                    "config-files"
                } else if path_str.contains("manifest.yml") ||
                          error_msg.contains("K8s manifest") {
                    k8s_count += 1;
                    "kubernetes"
                } else if path_str.contains(".github/workflows") {
                    github_count += 1;
                    "github-workflows"
                } else {
                    // Default to test-events for unrecognized errors
                    test_event_count += 1;
                    "test-events"
                };

                let target_path = Path::new(organized_dir)
                    .join("non-cfn-files")
                    .join(target_subdir)
                    .join(relative_path.file_name().unwrap());

                fs::copy(&template_path, &target_path).ok();
                println!("✗ {} -> {}", relative_path.display(), target_subdir);
            }
        }
    }

    println!("\n{}", "=".repeat(60));
    println!("ORGANIZATION COMPLETE");
    println!("{}", "=".repeat(60));
    println!("\nValid CloudFormation Templates: {}", valid_count);
    println!("  Location: {}/valid-cfn-templates/", organized_dir);
    println!("\nNon-CFN Files: {}", total_files - valid_count);
    println!("  Rain modules: {} -> {}/non-cfn-files/rain-modules/", rain_count, organized_dir);
    println!("  CodeBuild buildspecs: {} -> {}/non-cfn-files/codebuild-buildspecs/", buildspec_count, organized_dir);
    println!("  Test events: {} -> {}/non-cfn-files/test-events/", test_event_count, organized_dir);
    println!("  Config files: {} -> {}/non-cfn-files/config-files/", config_count, organized_dir);
    println!("  Kubernetes manifests: {} -> {}/non-cfn-files/kubernetes/", k8s_count, organized_dir);
    println!("  GitHub workflows: {} -> {}/non-cfn-files/github-workflows/", github_count, organized_dir);
    println!("\n{}", "=".repeat(60));
}
