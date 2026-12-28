use katana_markdown_linter::cli::{
    Cli, CliArgsParser, CliWorkflow, Command, ConfigCommand, OutputFormat,
};
use std::fs;
use std::path::PathBuf;

#[test]
fn parser_covers_value_and_flag_variants() {
    let cli = CliArgsParser::parse_args(
        [
            "check",
            "--config",
            "cfg.json",
            "--file",
            "a.md",
            "--format",
            "json",
            "--locale",
            "ja",
            "--include",
            "x",
            "--exclude",
            "y",
            "--fix",
            "--stdin",
            "--no-ignore",
            "--include-ignored",
            "--include-reserved",
            "--force-exclude",
            "--statistics",
            "--quiet",
            "--verbose",
            "--diff",
            "--unsafe",
            "--yes",
            "--ignore-config-errors",
            "input.md",
        ]
        .into_iter()
        .map(str::to_owned)
        .collect(),
    );
    assert_eq!(cli.command, Command::Check);
    assert_eq!(cli.format, OutputFormat::Json);
    assert_eq!(cli.inputs, ["a.md", "input.md"]);
    assert_eq!(cli.config, Some(PathBuf::from("cfg.json")));
    assert_eq!(cli.locale.as_deref(), Some("ja"));
    assert!(!cli.respect_gitignore && cli.include_ignored && cli.include_reserved);
    assert!(cli.check_fix && cli.stdin && cli.unsafe_fixes && cli.yes);
}

#[test]
fn parser_covers_commands_and_fallbacks() {
    for (word, expected) in [
        ("fix", Command::Fix),
        ("fmt", Command::Fmt),
        ("lsp", Command::Lsp),
        ("version", Command::Version),
        ("-V", Command::Version),
        ("init", Command::InitConfig),
        ("init-config", Command::InitConfig),
        ("config", Command::Config(ConfigCommand::Get)),
        ("config file", Command::Config(ConfigCommand::File)),
        ("config schema", Command::Config(ConfigCommand::Schema)),
        ("rule MD001", Command::Rule(Some("MD001".into()))),
    ] {
        let args = word.split_whitespace().map(str::to_owned).collect();
        assert_eq!(CliArgsParser::parse_args(args).command, expected);
    }
    assert!(matches!(
        CliArgsParser::parse_args(Vec::new()).command,
        Command::Help(None)
    ));
    assert!(matches!(
        CliArgsParser::parse_args(vec!["--help".into()]).command,
        Command::Help(_)
    ));
    assert!(matches!(
        CliArgsParser::parse_args(vec!["--version".into()]).command,
        Command::Version
    ));
    let cli = CliArgsParser::parse_args(
        ["--format", "text", "--locale"]
            .into_iter()
            .map(str::to_owned)
            .collect(),
    );
    assert_eq!(cli.locale, None);
}

#[test]
fn workflow_help_topics_return_success() {
    for topic in [
        "check", "config", "fix", "fmt", "init", "lsp", "rule", "version",
    ] {
        let cli =
            CliArgsParser::parse_args(["help", topic].into_iter().map(str::to_owned).collect());
        assert_eq!(CliWorkflow::run(cli).expect("help should run"), 0);
    }
}

#[test]
fn workflow_config_commands_return_success() {
    let dir = tempfile::tempdir().expect("temporary directory");
    let dir = dir.path();
    let config = dir.join("settings.json");
    fs::write(&config, "{\"default\":false}\n").expect("config");
    for format in [OutputFormat::Text, OutputFormat::Json] {
        for command in [
            ConfigCommand::File,
            ConfigCommand::Schema,
            ConfigCommand::Get,
        ] {
            assert_eq!(
                CliWorkflow::run(Cli {
                    command: Command::Config(command),
                    config: Some(config.clone()),
                    format,
                    ..Cli::default()
                })
                .expect("config command should run"),
                0
            );
        }
    }
}

#[test]
fn workflow_rule_outputs_are_strict() {
    let rules = CliWorkflow::run(Cli {
        command: Command::Rule(None),
        ..Cli::default()
    });
    assert_eq!(rules.expect("rules"), 0);
    assert_eq!(
        CliWorkflow::run(Cli {
            command: Command::Rule(None),
            format: OutputFormat::Json,
            ..Cli::default()
        })
        .expect("json rules"),
        0
    );
    assert_eq!(
        CliWorkflow::run(Cli {
            command: Command::Rule(Some("MD001".into())),
            format: OutputFormat::Json,
            ..Cli::default()
        })
        .expect("json rule"),
        0
    );
    let unknown = CliWorkflow::run(Cli {
        command: Command::Rule(Some("NOPE".into())),
        ..Cli::default()
    });
    assert!(unknown
        .expect_err("unknown rule must fail")
        .contains("unknown rule"));
}

#[test]
fn workflow_file_version_and_init_edges_are_strict() {
    let dir = tempfile::tempdir().expect("temporary directory");
    let dir = dir.path();
    let missing = CliWorkflow::run(Cli {
        command: Command::Check,
        inputs: vec![dir.join("missing.md").display().to_string()],
        ..Cli::default()
    });
    assert_eq!(missing.expect("missing file should be reported"), 2);
    assert_eq!(
        CliWorkflow::run(Cli {
            command: Command::Version,
            ..Cli::default()
        })
        .expect("version"),
        0
    );
    let init = dir.join("new.json");
    CliWorkflow::run(Cli {
        command: Command::InitConfig,
        config: Some(init.clone()),
        ..Cli::default()
    })
    .expect("init");
    assert!(init.is_file());
    assert!(!fs::read_to_string(&init)
        .expect("config should be readable")
        .is_empty());
}
