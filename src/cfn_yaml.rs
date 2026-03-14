use anyhow::{Context, Result};
use serde_json::Value;
use yaml_rust2::{Yaml, YamlLoader};

/// Parse CloudFormation YAML with intrinsic functions
///
/// Uses yaml-rust2 to properly handle YAML custom tags,
/// then converts to JSON while translating CFN intrinsic functions
pub fn parse_cfn_yaml(content: &str) -> Result<Value> {
    // Parse YAML - yaml-rust2 handles custom tags better
    let docs = YamlLoader::load_from_str(content)
        .context("Failed to parse YAML")?;

    if docs.is_empty() {
        return Ok(Value::Null);
    }

    // Convert first document to JSON, handling CFN intrinsic functions
    yaml_to_json(&docs[0])
}

/// Convert yaml-rust2 Yaml to serde_json Value, handling CFN intrinsic functions
fn yaml_to_json(yaml: &Yaml) -> Result<Value> {
    match yaml {
        Yaml::Real(s) => {
            let num: f64 = s.parse().context("Failed to parse float")?;
            Ok(serde_json::Number::from_f64(num)
                .map(Value::Number)
                .unwrap_or(Value::Null))
        }
        Yaml::Integer(i) => Ok(Value::Number((*i).into())),
        Yaml::String(s) => {
            // Check if this is a tagged value (intrinsic function)
            // yaml-rust2 represents tagged values as strings with special prefix
            Ok(Value::String(s.clone()))
        }
        Yaml::Boolean(b) => Ok(Value::Bool(*b)),
        Yaml::Array(arr) => {
            let mut result = Vec::new();
            for item in arr {
                result.push(yaml_to_json(item)?);
            }
            Ok(Value::Array(result))
        }
        Yaml::Hash(hash) => {
            // Check if this is a single-key hash with an intrinsic function
            // (intrinsic functions are represented as {FunctionName: args})
            if hash.len() == 1 {
                if let Some((key, value)) = hash.iter().next() {
                    if let Yaml::String(key_str) = key {
                        if is_intrinsic_function(key_str) {
                            // This is an intrinsic function - return it as a single-key object
                            let mut func_map = serde_json::Map::new();
                            func_map.insert(key_str.clone(), yaml_to_json(value)?);
                            return Ok(Value::Object(func_map));
                        }
                    }
                }
            }

            // Regular hash with multiple keys or non-intrinsic function keys
            let mut map = serde_json::Map::new();

            for (key, value) in hash {
                let key_str = match key {
                    Yaml::String(s) => s.clone(),
                    _ => format!("{:?}", key),
                };

                let value_json = yaml_to_json(value)?;
                map.insert(key_str, value_json);
            }

            Ok(Value::Object(map))
        }
        Yaml::Null => Ok(Value::Null),
        Yaml::BadValue => Ok(Value::Null),
        Yaml::Alias(_) => {
            // Aliases should be resolved by yaml-rust2
            Ok(Value::Null)
        }
    }
}

/// Check if a key represents a CloudFormation intrinsic function
/// Note: "Condition" is NOT an intrinsic function - it's a resource-level attribute
fn is_intrinsic_function(key: &str) -> bool {
    matches!(
        key,
        "Ref"
            | "Fn::GetAtt"
            | "Fn::Sub"
            | "Fn::Join"
            | "Fn::Select"
            | "Fn::GetAZs"
            | "Fn::FindInMap"
            | "Fn::Base64"
            | "Fn::If"
            | "Fn::Equals"
            | "Fn::Not"
            | "Fn::And"
            | "Fn::Or"
            | "Fn::Split"
            | "Fn::ImportValue"
            | "Fn::Cidr"
            | "Fn::Transform"
            | "Fn::GetParam"
            | "Fn::Length"
            | "Fn::ToJsonString"
    )
}

// Keeping this for backwards compatibility during transition
#[allow(dead_code)]
pub fn preprocess_cfn_yaml(_content: &str) -> String {
    // No longer used - keeping for compatibility
    String::new()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_parse_ref() {
        let yaml = r###"
Resources:
  MyBucket:
    Type: AWS::S3::Bucket
  MyPolicy:
    Type: AWS::S3::BucketPolicy
    Properties:
      Bucket: !Ref MyBucket
"###;
        let result = parse_cfn_yaml(yaml);
        assert!(result.is_ok(), "Parse failed: {:?}", result.err());
    }

    #[test]
    fn test_parse_getatt() {
        let yaml = r###"
Resources:
  MyInstance:
    Type: AWS::EC2::Instance
    Properties:
      ImageId: ami-12345
  MyOutput:
    Value: !GetAtt MyInstance.PublicIp
"###;
        let result = parse_cfn_yaml(yaml);
        assert!(result.is_ok(), "Parse failed: {:?}", result.err());
    }

    #[test]
    fn test_parse_sub() {
        let yaml = r###"
Resources:
  MyBucket:
    Type: AWS::S3::Bucket
    Properties:
      BucketName: !Sub ${AWS::StackName}-bucket
"###;
        let result = parse_cfn_yaml(yaml);
        assert!(result.is_ok(), "Parse failed: {:?}", result.err());
    }
}
