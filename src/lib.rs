//! AWS CloudFormation Template Parser
//!
//! A high-performance parser for AWS CloudFormation templates that supports:
//! - Both JSON and YAML formats
//! - All CloudFormation intrinsic functions (!Ref, !GetAtt, !Sub, etc.)
//! - Fn::ForEach loops and conditional resources
//! - Automatic template validation
//! - Relationship extraction (DependsOn, Reference, Contains)
//!
//! # Example
//!
//! ```rust,no_run
//! use aws_cfn_parser::parser::parse_template;
//!
//! let parsed = parse_template("path/to/template.yaml").unwrap();
//! println!("Found {} resources", parsed.resources.len());
//! println!("Found {} relationships", parsed.relationships.len());
//! ```

pub mod cfn_yaml;
pub mod models;
pub mod parser;
pub mod validator;

pub use models::{CfnResource, ParsedTemplate, RelationshipType, ResourceRelationship};
pub use parser::parse_template;
