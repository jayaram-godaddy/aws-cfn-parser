use aws_cfn_parser::parser::parse_template;
use std::path::PathBuf;
use std::time::Instant;
use walkdir::WalkDir;

fn main() {
    let sep = "=".repeat(60);

    println!("Testing CFN Parser against AWS Sample Templates\n");
    println!("{}", sep);

    let samples_dir = "./aws-cloudformation-templates-main";

    let mut succeeded = 0;
    let mut failed = 0;
    let mut errors: Vec<(String, String)> = Vec::new();
    let mut parse_times: Vec<u128> = Vec::new();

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

    let total = template_files.len();
    println!("Found {} template files\n", total);

    // Test each template
    for (i, template_path) in template_files.iter().enumerate() {
        let relative_path = template_path
            .strip_prefix(samples_dir)
            .unwrap_or(template_path)
            .display()
            .to_string();

        let start = Instant::now();
        match parse_template(template_path.to_str().unwrap()) {
            Ok(parsed) => {
                let duration = start.elapsed().as_micros();
                parse_times.push(duration);
                succeeded += 1;

                if (i + 1) % 10 == 0 {
                    println!(
                        "[{}/{}] ✓ {} ({} resources, {} relationships, {}μs)",
                        i + 1,
                        total,
                        relative_path,
                        parsed.resources.len(),
                        parsed.relationships.len(),
                        duration
                    );
                }
            }
            Err(e) => {
                failed += 1;
                errors.push((relative_path.clone(), e.to_string()));
                println!("[{}/{}] ✗ {}", i + 1, total, relative_path);
            }
        }
    }

    // Calculate statistics
    let avg_time = if !parse_times.is_empty() {
        parse_times.iter().sum::<u128>() / parse_times.len() as u128
    } else {
        0
    };

    let max_time = parse_times.iter().max().copied().unwrap_or(0);
    let min_time = parse_times.iter().min().copied().unwrap_or(0);

    // Print summary
    println!("\n{}", sep);
    println!("SUMMARY");
    println!("{}", sep);
    println!("Total templates: {}", total);
    println!("✓ Succeeded: {} ({:.1}%)", succeeded, (succeeded as f64 / total as f64) * 100.0);
    println!("✗ Failed: {} ({:.1}%)", failed, (failed as f64 / total as f64) * 100.0);
    println!("\nPerformance:");
    println!("  Average parse time: {}μs ({:.2}ms)", avg_time, avg_time as f64 / 1000.0);
    println!("  Min parse time: {}μs", min_time);
    println!("  Max parse time: {}μs ({:.2}ms)", max_time, max_time as f64 / 1000.0);

    if !errors.is_empty() {
        println!("\n{}", sep);
        println!("ERRORS ({} total)", errors.len());
        println!("{}", sep);
        for (i, (path, error)) in errors.iter().enumerate() {
            println!("\n{}. {}", i + 1, path);
            println!("   Error: {}", error);
        }
    }

    println!("\n{}", sep);
}
