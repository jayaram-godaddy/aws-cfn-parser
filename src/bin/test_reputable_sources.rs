use aws_cfn_parser::parser::parse_template;
use std::collections::HashMap;
use std::fs;
use std::path::PathBuf;
use std::time::Instant;
use walkdir::WalkDir;

#[derive(Default)]
struct SourceStats {
    total: usize,
    succeeded: usize,
    failed: usize,
    errors: Vec<(String, String)>,
    parse_times: Vec<u128>,
}

fn main() {
    let sep = "=".repeat(80);
    println!("Testing CloudFormation Parser Against Reputable Sources\n");
    println!("{}", sep);

    let sources_dir = "./reputable-cfn-templates";

    if !std::path::Path::new(sources_dir).exists() {
        eprintln!("Error: {} not found", sources_dir);
        eprintln!("Run ./download_reputable_templates.sh first");
        return;
    }

    // Map of source name -> stats
    let mut source_stats: HashMap<String, SourceStats> = HashMap::new();

    // Find all source directories
    let source_dirs: Vec<PathBuf> = fs::read_dir(sources_dir)
        .unwrap()
        .filter_map(|e| e.ok())
        .filter(|e| e.path().is_dir())
        .map(|e| e.path())
        .collect();

    println!("Found {} source repositories\n", source_dirs.len());

    let overall_start = Instant::now();

    for source_dir in &source_dirs {
        let source_name = source_dir.file_name().unwrap().to_str().unwrap().to_string();
        println!("Testing: {}", source_name);
        println!("{}", "-".repeat(80));

        let stats = source_stats.entry(source_name.clone()).or_default();

        // Find all template files
        let template_files: Vec<PathBuf> = WalkDir::new(source_dir)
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

        stats.total = template_files.len();
        println!("  Found {} YAML/JSON files", stats.total);

        // Test each template
        for template_path in template_files {
            let relative_path = template_path
                .strip_prefix(source_dir)
                .unwrap_or(&template_path)
                .display()
                .to_string();

            let start = Instant::now();
            match parse_template(template_path.to_str().unwrap()) {
                Ok(_) => {
                    let duration = start.elapsed().as_micros();
                    stats.parse_times.push(duration);
                    stats.succeeded += 1;
                }
                Err(e) => {
                    stats.failed += 1;
                    stats.errors.push((relative_path, e.to_string()));
                }
            }
        }

        let success_rate = if stats.total > 0 {
            (stats.succeeded as f64 / stats.total as f64) * 100.0
        } else {
            0.0
        };

        println!("  ✓ Succeeded: {} ({:.1}%)", stats.succeeded, success_rate);
        println!("  ✗ Failed: {} ({:.1}%)", stats.failed, 100.0 - success_rate);

        if !stats.parse_times.is_empty() {
            let avg_time = stats.parse_times.iter().sum::<u128>() / stats.parse_times.len() as u128;
            println!("  ⚡ Avg parse time: {}μs", avg_time);
        }

        println!();
    }

    let overall_duration = overall_start.elapsed();

    // Calculate overall statistics
    let total_templates: usize = source_stats.values().map(|s| s.total).sum();
    let total_succeeded: usize = source_stats.values().map(|s| s.succeeded).sum();
    let total_failed: usize = source_stats.values().map(|s| s.failed).sum();

    let all_parse_times: Vec<u128> = source_stats
        .values()
        .flat_map(|s| s.parse_times.iter())
        .copied()
        .collect();

    let avg_time = if !all_parse_times.is_empty() {
        all_parse_times.iter().sum::<u128>() / all_parse_times.len() as u128
    } else {
        0
    };

    let max_time = all_parse_times.iter().max().copied().unwrap_or(0);
    let min_time = all_parse_times.iter().min().copied().unwrap_or(0);

    // Print overall summary
    println!("{}", sep);
    println!("OVERALL SUMMARY");
    println!("{}", sep);
    println!("Total templates tested: {}", total_templates);
    println!("✓ Succeeded: {} ({:.1}%)",
        total_succeeded,
        (total_succeeded as f64 / total_templates as f64) * 100.0
    );
    println!("✗ Failed: {} ({:.1}%)",
        total_failed,
        (total_failed as f64 / total_templates as f64) * 100.0
    );

    println!("\nPerformance:");
    println!("  Average parse time: {}μs ({:.2}ms)", avg_time, avg_time as f64 / 1000.0);
    println!("  Min parse time: {}μs", min_time);
    println!("  Max parse time: {}μs ({:.2}ms)", max_time, max_time as f64 / 1000.0);
    println!("  Total test time: {:.2}s", overall_duration.as_secs_f64());

    // Print per-source breakdown
    println!("\n{}", sep);
    println!("PER-SOURCE BREAKDOWN");
    println!("{}", sep);

    let mut sources: Vec<_> = source_stats.iter().collect();
    sources.sort_by_key(|(name, _)| *name);

    for (source_name, stats) in sources {
        let success_rate = if stats.total > 0 {
            (stats.succeeded as f64 / stats.total as f64) * 100.0
        } else {
            0.0
        };

        println!("\n{}", source_name);
        println!("  Total: {}", stats.total);
        println!("  Success rate: {:.1}%", success_rate);
        println!("  ✓ Succeeded: {}", stats.succeeded);
        println!("  ✗ Failed: {}", stats.failed);

        // Show top 5 errors for this source
        if !stats.errors.is_empty() {
            let error_counts = count_error_types(&stats.errors);
            println!("  Top error types:");
            for (i, (error_type, count)) in error_counts.iter().take(5).enumerate() {
                println!("    {}. {} ({})", i + 1, error_type, count);
            }
        }
    }

    // Print error analysis
    let all_errors: Vec<(String, String)> = source_stats
        .values()
        .flat_map(|s| s.errors.iter())
        .map(|(p, e)| (p.clone(), e.clone()))
        .collect();

    if !all_errors.is_empty() {
        println!("\n{}", sep);
        println!("ERROR ANALYSIS");
        println!("{}", sep);

        let error_counts = count_error_types(&all_errors);
        println!("\nTop error types across all sources:");
        for (i, (error_type, count)) in error_counts.iter().take(10).enumerate() {
            let percentage = (*count as f64 / total_failed as f64) * 100.0;
            println!("  {}. {} ({} occurrences, {:.1}%)", i + 1, error_type, count, percentage);
        }
    }

    println!("\n{}", sep);
}

fn count_error_types(errors: &[(String, String)]) -> Vec<(String, usize)> {
    let mut error_map: HashMap<String, usize> = HashMap::new();

    for (_, error) in errors {
        // Extract error type (first sentence or key phrase)
        let error_type = if error.contains("Rain module") {
            "Rain module template".to_string()
        } else if error.contains("CodeBuild spec") {
            "CodeBuild buildspec".to_string()
        } else if error.contains("K8s manifest") {
            "Kubernetes manifest".to_string()
        } else if error.contains("GitHub workflow") {
            "GitHub workflow".to_string()
        } else if error.contains("Resources section") {
            "Missing Resources section".to_string()
        } else if error.contains("not a CloudFormation template") {
            "Not a CloudFormation template".to_string()
        } else {
            // Extract first 60 chars of error
            error.chars().take(60).collect::<String>() + "..."
        };

        *error_map.entry(error_type).or_insert(0) += 1;
    }

    let mut error_counts: Vec<_> = error_map.into_iter().collect();
    error_counts.sort_by(|a, b| b.1.cmp(&a.1));
    error_counts
}
