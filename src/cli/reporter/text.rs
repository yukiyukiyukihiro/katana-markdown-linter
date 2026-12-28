use super::types::{CliReport, FileReport};
use std::path::Path;

pub(super) fn fixed_count_message(report: &CliReport, file: &FileReport) -> (&'static str, String) {
    if report.command == "fmt" {
        return (
            "format.formatted_count",
            format!(
                "{}: formatted {} operation{}",
                file.path,
                file.applied_fixes,
                plural(file.applied_fixes)
            ),
        );
    }
    (
        "fix.fixed_count",
        format!(
            "{}: fixed {} issue{}",
            file.path,
            file.applied_fixes,
            plural(file.applied_fixes)
        ),
    )
}

pub(in crate::cli) fn print_diff(path: &Path, before: &str, after: &str) {
    if before == after {
        return;
    }
    println!("--- {}", path.display());
    println!("+++ {}", path.display());
    println!("@@");
    println!("-{}", before);
    println!("+{}", after);
}

pub(in crate::cli) fn plural(count: usize) -> &'static str {
    if count == 1 {
        ""
    } else {
        "s"
    }
}

#[cfg(test)]
mod coverage_tests {
    use super::*;
    use crate::cli::reporter::{CliReport, CliSummary, FileReport};

    #[test]
    fn fixed_messages_and_diff_cover_singular_plural_paths() {
        let report = CliReport {
            command: "check",
            files: Vec::new(),
            errors: Vec::new(),
            summary: CliSummary::default(),
        };
        let one = FileReport {
            path: "a.md".into(),
            diagnostics: Vec::new(),
            applied_fixes: 1,
            fix_details: Vec::new(),
            changed: true,
        };
        let many = FileReport {
            applied_fixes: 2,
            ..one.clone()
        };
        assert!(fixed_count_message(&report, &one).1.contains("issue"));
        assert!(fixed_count_message(&report, &many).1.contains("issues"));
        assert_eq!(plural(1), "");
        assert_eq!(plural(2), "s");
        print_diff(Path::new("a.md"), "before", "after");
        print_diff(Path::new("a.md"), "same", "same");
    }
}
