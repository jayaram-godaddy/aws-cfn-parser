# AWS CloudFormation Parser

A high-performance Rust library for parsing AWS CloudFormation templates with complete feature support.

## 🚀 Features

- ✅ **Full Format Support**: JSON and YAML templates
- ✅ **All Intrinsic Functions**: `!Ref`, `!GetAtt`, `!Sub`, `!Join`, `!Select`, `!GetAZs`, `!FindInMap`, `!Base64`, `!If`, `!Equals`, `!Not`, `!And`, `!Or`, `!Split`, `!ImportValue`, `!Cidr`, `!Transform`, `!Length`, `!ToJsonString`
- ✅ **Advanced Features**: `Fn::ForEach` loops, conditional resources
- ✅ **Template Validation**: Automatic detection of CloudFormation templates vs. other YAML/JSON files
- ✅ **Relationship Extraction**: Identifies dependencies, references, and containment relationships
- ✅ **100% Success Rate**: Tested on 293 AWS sample templates
- ✅ **86.7% Success Rate**: Tested on 4,780 real-world production templates

## 📦 Installation

Add to your `Cargo.toml`:

```toml
[dependencies]
aws-cfn-parser = { git = "https://github.com/gdcorp-cio/aws-cfn-parser" }
```

## 🔧 Usage

### As a Library

```rust
use aws_cfn_parser::parse_template;

fn main() {
    match parse_template("path/to/template.yaml") {
        Ok(parsed) => {
            println!("Resources: {}", parsed.resources.len());
            println!("Relationships: {}", parsed.relationships.len());

            for resource in &parsed.resources {
                println!("{}: {}", resource.logical_id, resource.resource_type);
            }

            for relationship in &parsed.relationships {
                println!("{} -> {} ({:?})",
                    relationship.from,
                    relationship.to,
                    relationship.relationship_type
                );
            }
        }
        Err(e) => eprintln!("Parse error: {}", e),
    }
}
```

### Command-Line Tools

Build the binaries:

```bash
cargo build --release
```

#### Analyze a Template

```bash
cargo run --bin analyze-template -- path/to/template.yaml
```

Output includes:
- All resources grouped by type
- All relationships (DependsOn, Reference, Contains)
- Dependency graph showing which resources depend on others

#### Run Tests

```bash
# Test against AWS sample templates
cargo run --bin test-parser

# Test a single file
cargo run --bin test-single -- path/to/template.yaml

# Test Fn::ForEach expansion
cargo run --bin test-foreach

# Test against real-world templates
cargo run --bin test-reputable
```

## 📊 Performance

- **Speed**: ~100-150μs per template (0.1-0.15ms)
- **Memory**: Minimal (Rust's zero-cost abstractions)
- **Success Rate**:
  - 100% on AWS official samples (293/293)
  - 86.7% on real-world templates (4,145/4,780)

## 🔗 Supported Relationship Types

1. **Reference**: `!Ref` and `!GetAtt` relationships between resources
2. **DependsOn**: Explicit dependency declarations
3. **Contains**: Hierarchical containment (e.g., VPC → Subnet)
4. **AttachedTo**: Attachment relationships (e.g., SecurityGroup → Instance)
5. **RoutesTo**: Routing relationships (e.g., RouteTable → Gateway)

## 📁 Project Structure

```
cfn-parser/
├── src/
│   ├── lib.rs              # Library entry point
│   ├── parser.rs           # Main parsing logic (~11KB)
│   ├── cfn_yaml.rs         # YAML intrinsic function handling (~5KB)
│   ├── validator.rs        # Template validation (~5.5KB)
│   ├── models.rs           # Data structures
│   └── bin/
│       ├── analyze_template.rs       # Analyze a single template
│       ├── test_parser.rs            # Test against AWS samples
│       ├── test_single.rs            # Test a single file
│       ├── test_foreach.rs           # Test Fn::ForEach expansion
│       ├── test_specific.rs          # Test specific templates
│       ├── test_reputable_sources.rs # Test real-world templates
│       └── organize_templates.rs     # Organize template files
├── Cargo.toml
└── README.md
```

## 🧪 Testing

The parser has been extensively tested against:

### AWS Sample Templates (293 templates)
- ✅ 293 valid CFN templates parsed successfully (100%)
- ✅ 23 non-CFN files correctly rejected

### Real-World Templates (4,780 files from 10 sources)
- ✅ 4,145 templates parsed successfully (86.7%)
- Sources: AWS Quick Starts, Widdix templates, AWS Service Catalog, CloudPosse, and more

### Coverage
- All major AWS services (EC2, Lambda, RDS, DynamoDB, S3, etc.)
- All intrinsic functions
- Fn::ForEach loops
- Conditional resources
- Nested stacks
- Custom resources
- CloudFormation macros

## 🏗️ Architecture

### Parser Components

1. **Template Validator** (`validator.rs`)
   - Detects CloudFormation templates vs. other YAML/JSON files
   - Filters out buildspecs, GitHub workflows, Kubernetes manifests
   - Fast string-based checks with fallback parsing

2. **YAML Handler** (`cfn_yaml.rs`)
   - Handles YAML custom tags (!Ref, !GetAtt, etc.)
   - Converts to normalized JSON representation
   - Preserves intrinsic function semantics

3. **Core Parser** (`parser.rs`)
   - Extracts resources and properties
   - Expands Fn::ForEach loops
   - Analyzes relationships between resources
   - Builds dependency graph

4. **Data Models** (`models.rs`)
   - `CfnResource`: Represents a CloudFormation resource
   - `ResourceRelationship`: Represents relationships between resources
   - `ParsedTemplate`: Complete parsed template with resources and relationships

## 🛠️ Development

```bash
# Run all tests
cargo test

# Check code
cargo check

# Format code
cargo fmt

# Lint
cargo clippy

# Build release
cargo build --release
```

## 📝 Examples

### Basic Parsing

```rust
use aws_cfn_parser::parse_template;

let template = parse_template("vpc.yaml")?;
println!("Found {} resources", template.resources.len());
```

### Analyzing Dependencies

```rust
use aws_cfn_parser::{parse_template, RelationshipType};

let template = parse_template("template.yaml")?;

// Find all DependsOn relationships
let depends_on: Vec<_> = template.relationships.iter()
    .filter(|r| matches!(r.relationship_type, RelationshipType::DependsOn))
    .collect();

println!("Explicit dependencies: {}", depends_on.len());
```

### Finding Resource References

```rust
use aws_cfn_parser::parse_template;

let template = parse_template("template.yaml")?;

// Find what a specific resource references
let resource_id = "MyVPC";
let references: Vec<_> = template.relationships.iter()
    .filter(|r| r.from == resource_id)
    .collect();

println!("{} references {} resources", resource_id, references.len());
```

## 🤝 Contributing

Contributions are welcome! Please feel free to submit issues or pull requests.

## 📄 License

MIT License - see LICENSE file for details

## 🙏 Acknowledgments

- Tested against AWS official CloudFormation templates
- Validated with templates from AWS Quick Starts, Widdix, and other reputable sources
- Built with Rust for maximum performance and safety

## 📚 Resources

- [AWS CloudFormation Documentation](https://docs.aws.amazon.com/cloudformation/)
- [CloudFormation Template Reference](https://docs.aws.amazon.com/AWSCloudFormation/latest/UserGuide/template-reference.html)
- [Intrinsic Function Reference](https://docs.aws.amazon.com/AWSCloudFormation/latest/UserGuide/intrinsic-function-reference.html)

---

**Maintained by**: GoDaddy Infrastructure Team
