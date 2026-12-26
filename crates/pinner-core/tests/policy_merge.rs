use pinner_core::policy::Policy;
use pinner_ecosystem::EcosystemKind;
use std::fs;
use tempfile::tempdir;

#[test]
fn defaults_enable_all_ecosystems() {
    let p = Policy::default_policy();
    assert!(p.is_enabled(EcosystemKind::Mise));
    assert!(p.is_enabled(EcosystemKind::Actions));
}

#[test]
fn toml_can_disable_node() {
    let dir = tempdir().unwrap();
    let path = dir.path().join("pinner.toml");
    fs::write(&path, "[ecosystems]\nnode = false\n").unwrap();
    let p = Policy::load(Some(&path)).unwrap();
    assert!(!p.is_enabled(EcosystemKind::Node));
    assert!(p.is_enabled(EcosystemKind::Mise));
}

#[test]
fn ignore_globs_skip_node_modules() {
    let p = Policy::default_policy();
    assert!(p.is_ignored(std::path::Path::new("app/node_modules/pkg/package.json")));
}

#[test]
fn ignore_globs_skip_tests_fixtures() {
    let p = Policy::default_policy();
    assert!(p.is_ignored(std::path::Path::new(
        "tests/fixtures/mise-floating/.mise.toml"
    )));
    assert!(p.is_ignored(std::path::Path::new(
        "crates/foo/tests/fixtures/sample/Cargo.toml"
    )));
    assert!(!p.is_ignored(std::path::Path::new("tests/integration/smoke.toml")));
}

#[test]
fn defaults_enable_terraform_but_not_helm_or_k8s() {
    let p = Policy::default_policy();
    assert!(p.is_enabled(EcosystemKind::Terraform));
    assert!(!p.is_enabled(EcosystemKind::Helm));
    assert!(!p.is_enabled(EcosystemKind::K8s));
}

#[test]
fn toml_can_enable_helm_and_k8s() {
    let dir = tempdir().unwrap();
    let path = dir.path().join("pinner.toml");
    fs::write(&path, "[ecosystems]\nhelm = true\nk8s = true\n").unwrap();
    let p = Policy::load(Some(&path)).unwrap();
    assert!(p.is_enabled(EcosystemKind::Helm));
    assert!(p.is_enabled(EcosystemKind::K8s));
    assert!(p.is_enabled(EcosystemKind::Terraform));
}

#[test]
fn defaults_enable_languages_but_not_gitlab_or_azure() {
    let p = Policy::default_policy();
    assert!(p.is_enabled(EcosystemKind::Cargo));
    assert!(p.is_enabled(EcosystemKind::Go));
    assert!(p.is_enabled(EcosystemKind::Ruby));
    assert!(!p.is_enabled(EcosystemKind::Gitlab));
    assert!(!p.is_enabled(EcosystemKind::Azure));
}

#[test]
fn toml_can_enable_gitlab_and_azure() {
    let dir = tempdir().unwrap();
    let path = dir.path().join("pinner.toml");
    fs::write(&path, "[ecosystems]\ngitlab = true\nazure = true\n").unwrap();
    let p = Policy::load(Some(&path)).unwrap();
    assert!(p.is_enabled(EcosystemKind::Gitlab));
    assert!(p.is_enabled(EcosystemKind::Azure));
}

#[test]
fn toml_can_set_offline_default() {
    let dir = tempdir().unwrap();
    let path = dir.path().join("pinner.toml");
    fs::write(&path, "offline = true\n").unwrap();
    let p = Policy::load(Some(&path)).unwrap();
    assert!(p.offline_default);

    let path2 = dir.path().join("pinner2.toml");
    fs::write(&path2, "offline = false\n").unwrap();
    let p2 = Policy::load(Some(&path2)).unwrap();
    assert!(!p2.offline_default);
}

#[test]
fn allow_floating_parses_from_toml() {
    let dir = tempdir().unwrap();
    let path = dir.path().join("pinner.toml");
    fs::write(
        &path,
        r#"
[[allow_floating]]
ecosystem = "node"
name = "legacy-pkg"

[[allow_floating]]
ecosystem = "docker"
name = "nginx"
path_glob = "infra/**"
"#,
    )
    .unwrap();
    let p = Policy::load(Some(&path)).unwrap();
    assert_eq!(p.allow_floating.len(), 2);
    assert_eq!(p.allow_floating[0].ecosystem, EcosystemKind::Node);
    assert_eq!(p.allow_floating[0].name, "legacy-pkg");
    assert!(p.allow_floating[0].path_glob.is_none());
    assert_eq!(p.allow_floating[1].ecosystem, EcosystemKind::Docker);
    assert_eq!(p.allow_floating[1].path_glob.as_deref(), Some("infra/**"));
}

#[test]
fn allow_floating_rejects_unknown_ecosystem() {
    let dir = tempdir().unwrap();
    let path = dir.path().join("pinner.toml");
    fs::write(
        &path,
        r#"
[[allow_floating]]
ecosystem = "npm"
name = "whatever"
"#,
    )
    .unwrap();
    let err = Policy::load(Some(&path)).unwrap_err();
    assert!(
        err.to_string().contains("npm") || err.to_string().contains("unknown"),
        "unexpected error: {err}"
    );
}

#[test]
fn allow_floating_absent_keeps_defaults_empty() {
    let p = Policy::default_policy();
    assert!(p.allow_floating.is_empty());
}

#[test]
fn invalid_ignore_glob_errors() {
    let dir = tempdir().unwrap();
    let path = dir.path().join("pinner.toml");
    fs::write(&path, "ignore = [\"**/broken[/**\"]\n").unwrap();
    let err = Policy::load(Some(&path)).unwrap_err();
    assert!(
        matches!(err, pinner_core::CoreError::Glob(_)),
        "expected glob error, got: {err}"
    );
}
