use serde::{Deserialize, Serialize};

/// Represents a CloudFormation resource
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct CfnResource {
    pub logical_id: String,
    pub resource_type: String,
    pub properties: serde_json::Value,
}

/// Represents a relationship between two resources
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ResourceRelationship {
    pub from: String,
    pub to: String,
    pub relationship_type: RelationshipType,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub enum RelationshipType {
    Reference,      // Ref or GetAtt
    DependsOn,      // Explicit DependsOn
    Contains,       // VPC contains Subnet
    AttachedTo,     // SecurityGroup attached to Instance
    RoutesTo,       // RouteTable routes to Gateway
}

/// Parsed CloudFormation template
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ParsedTemplate {
    pub resources: Vec<CfnResource>,
    pub relationships: Vec<ResourceRelationship>,
}

