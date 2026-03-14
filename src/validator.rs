use anyhow::Result;
use serde_json::Value;

/// Check if a file is likely a CloudFormation template
pub fn is_cloudformation_template(content: &str, file_path: &str) -> bool {
    // Skip obvious non-CFN files by extension/path
    if is_non_cfn_file(file_path) {
        return false;
    }

    // Do a simple string check for CFN markers before parsing
    // This is faster and works even if intrinsic functions prevent full parsing
    if content.contains("AWSTemplateFormatVersion")
        || content.contains("Resources:")
        || content.contains("\"Resources\"")
        || (content.contains("Parameters:") && content.contains("Type: String"))
        || (content.contains("Transform:") && content.contains("AWS::"))
    {
        return true;
    }

    // Try to parse as YAML/JSON as fallback
    let parsed = if file_path.ends_with(".json") {
        serde_json::from_str::<Value>(content).ok()
    } else {
        serde_yaml::from_str::<Value>(content).ok()
    };

    if let Some(value) = parsed {
        // Check for CFN-specific markers
        has_cfn_markers(&value)
    } else {
        // If we can't parse but it's yaml/json file, assume it might be CFN
        // (our CFN parser will handle it better)
        true
    }
}

/// Check if file path indicates non-CFN file
/// Note: This is a fast pre-filter. Content-based checks in has_cfn_markers() are authoritative.
fn is_non_cfn_file(file_path: &str) -> bool {
    // Only check for very specific non-CFN file patterns
    // Avoid broad patterns that might catch valid CFN templates

    // Buildspec files specifically named "buildspec"
    if file_path.contains("buildspec.y") {  // buildspec.yml/buildspec.yaml
        return true;
    }

    // GitHub workflows directory
    if file_path.contains(".github/workflows") {
        return true;
    }

    // Kubernetes manifest files (but not all files containing "manifest")
    if file_path.ends_with("manifest.yml") || file_path.ends_with("manifest.yaml") {
        return true;
    }

    // Test event data
    if file_path.contains("/events/") {
        return true;
    }

    // CDK config files
    if file_path.ends_with("cdk.json") || file_path.contains("cdk.context") {
        return true;
    }

    // SAM config
    if file_path.ends_with("samconfig.toml") {
        return true;
    }

    // Bandit config files (security scanner)
    if file_path.ends_with("bandit.yml") || file_path.ends_with("bandit.json") {
        return true;
    }

    false
}

/// Check if parsed content has CloudFormation markers
fn has_cfn_markers(value: &Value) -> bool {
    if !value.is_object() {
        return false;
    }

    let obj = value.as_object().unwrap();

    // Check for NON-CFN markers first (exclude these)

    // CodeBuild buildspec
    if obj.contains_key("version") && obj.contains_key("phases") {
        return false;
    }

    // GitHub Actions workflow
    if obj.contains_key("name") && obj.contains_key("on") {
        return false;
    }

    // Kubernetes manifest
    if obj.contains_key("apiVersion") && obj.contains_key("kind") {
        return false;
    }

    // Rain module template (uses Rain::Module instead of AWS resource types)
    if let Some(resources) = obj.get("Resources").and_then(|r| r.as_object()) {
        for resource in resources.values() {
            if let Some(type_field) = resource.get("Type") {
                // Rain modules have Type as an object with Rain::Module key
                if type_field.is_object() {
                    if type_field.as_object().unwrap().contains_key("Rain::Module") {
                        return false;
                    }
                }
            }
        }
    }

    // Now check for CFN markers (accept these)

    // Strong indicator
    if obj.contains_key("AWSTemplateFormatVersion") {
        return true;
    }

    // Most templates have Resources
    if obj.contains_key("Resources") {
        return true;
    }

    // CFN-specific top-level keys
    let cfn_keys = ["Parameters", "Mappings", "Conditions", "Outputs", "Transform"];
    if cfn_keys.iter().any(|key| obj.contains_key(*key)) {
        return true;
    }

    // Default: if we can't tell, assume it's NOT CFN (be conservative)
    false
}

/// Validate CloudFormation template structure
pub fn validate_template_structure(value: &Value) -> Result<()> {
    if !value.is_object() {
        anyhow::bail!("Template must be a JSON object");
    }

    let obj = value.as_object().unwrap();

    // Check for Rain module templates (not pure CFN)
    if let Some(resources) = obj.get("Resources").and_then(|r| r.as_object()) {
        for resource in resources.values() {
            if let Some(type_field) = resource.get("Type") {
                // Rain modules have Type as an object with Rain::Module key
                if type_field.is_object() {
                    if type_field.as_object().unwrap().contains_key("Rain::Module") {
                        anyhow::bail!("File is not a CloudFormation template (Rain module template - needs Rain preprocessing)");
                    }
                }
            }
        }
    }

    // Must have Resources section (unless it uses Fn::ForEach at root level)
    if !obj.contains_key("Resources") {
        // Check if it's using Fn::ForEach
        let has_foreach = obj.keys().any(|k| k.starts_with("Fn::ForEach::"));
        if !has_foreach {
            anyhow::bail!("Template must have a Resources section");
        }
    }

    Ok(())
}
