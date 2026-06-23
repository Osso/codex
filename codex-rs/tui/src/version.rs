/// The machine-readable Codex version used for update checks and version gates.
pub const CODEX_CLI_VERSION: &str = "0.142.0";

/// The displayed Codex CLI version for this local build line.
pub const CODEX_CLI_DISPLAY_VERSION: &str = "0.142.0-osso";

#[cfg(test)]
mod tests {
    use super::CODEX_CLI_DISPLAY_VERSION;
    use super::CODEX_CLI_VERSION;

    #[test]
    fn cli_version_is_plain_semver_for_update_checks() {
        let segments = CODEX_CLI_VERSION
            .split('.')
            .map(str::parse::<u64>)
            .collect::<Result<Vec<_>, _>>();
        let segments = segments.unwrap_or_else(|_| {
            panic!("CODEX_CLI_VERSION must stay plain semver for update checks, got {CODEX_CLI_VERSION}")
        });

        assert_eq!(segments.len(), 3);
    }

    #[test]
    fn display_version_keeps_local_branding() {
        assert_eq!(
            CODEX_CLI_DISPLAY_VERSION,
            format!("{CODEX_CLI_VERSION}-osso")
        );
    }

    #[test]
    fn update_checks_use_plain_cli_version_not_display_version() {
        let updates_source = include_str!("updates.rs");

        assert!(updates_source.contains("CODEX_CLI_VERSION"));
        assert!(!updates_source.contains("CODEX_CLI_DISPLAY_VERSION"));
    }

    #[test]
    fn release_profile_keeps_fast_local_build_settings() {
        let cargo_toml = include_str!("../../Cargo.toml");
        let release_profile = cargo_toml
            .split("[profile.release]")
            .nth(1)
            .and_then(|after_header| after_header.split("\n[profile.").next())
            .expect("release profile should exist");

        assert_eq!(
            release_profile
                .lines()
                .find(|line| line.starts_with("lto = ")),
            Some("lto = false")
        );
        assert_eq!(
            release_profile
                .lines()
                .find(|line| line.starts_with("codegen-units = ")),
            Some("codegen-units = 4")
        )
    }
}
