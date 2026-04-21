use assert_cmd::Command;
use filetime::FileTime;
use predicates::prelude::*;
use std::fs;
use tempfile::tempdir;

#[test]
fn test_help() {
    let mut cmd = Command::cargo_bin("dep_clean").unwrap();
    cmd.arg("--help");
    cmd.assert()
        .success()
        .stdout(predicate::str::contains("Usage: dep_clean"));
}

#[test]
fn test_basic_cleanup() {
    let dir = tempdir().unwrap();
    let root = dir.path();

    // Create a dummy node_modules and target
    let node_modules = root.join("node_modules");
    fs::create_dir(&node_modules).unwrap();
    let package_json = node_modules.join("package.json");
    fs::write(&package_json, "{}").unwrap();

    let target = root.join("target");
    fs::create_dir(&target).unwrap();
    let debug = target.join("debug");
    fs::create_dir(&debug).unwrap();
    let binary = debug.join("app.exe");
    fs::write(&binary, "bin").unwrap();

    // Create a config that targets these
    let config_path = root.join("config.toml");
    fs::write(
        &config_path,
        r#"
        delete_paths = ["node_modules/**", "target/**"]
    "#,
    )
    .unwrap();

    let mut cmd = Command::cargo_bin("dep_clean").unwrap();
    cmd.arg("--path").arg(root).arg("--config").arg(&config_path);
    cmd.assert().success();

    // Verify files are deleted
    assert!(!package_json.exists());
    assert!(!binary.exists());
}

#[test]
fn test_ignore_rules() {
    let dir = tempdir().unwrap();
    let root = dir.path();

    let target = root.join("target");
    fs::create_dir_all(&target).unwrap();
    let release = target.join("release");
    fs::create_dir_all(&release).unwrap();
    let binary = release.join("important.exe");
    fs::write(&binary, "bin").unwrap();
    let temp_file = target.join("temp.txt");
    fs::write(&temp_file, "temp").unwrap();

    // Create .depcleanignore
    let ignore_file = root.join(".depcleanignore");
    fs::write(&ignore_file, "target/release/*.exe").unwrap();

    let config_path = root.join("config.toml");
    fs::write(
        &config_path,
        r#"
        delete_paths = ["target/**"]
    "#,
    )
    .unwrap();

    let mut cmd = Command::cargo_bin("dep_clean").unwrap();
    cmd.arg("--path").arg(root).arg("--config").arg(&config_path);
    cmd.assert().success();

    // Binary should be preserved because of ignore
    assert!(binary.exists());
    // Temp file should be deleted
    assert!(!temp_file.exists());
}

#[test]
fn test_max_depth() {
    let dir = tempdir().unwrap();
    let root = dir.path();

    // Level 1
    let l1 = root.join("l1");
    fs::create_dir(&l1).unwrap();
    let f1 = l1.join("f1.tmp");
    fs::write(&f1, "f1").unwrap();

    // Level 2
    let l2 = l1.join("l2");
    fs::create_dir(&l2).unwrap();
    let f2 = l2.join("f2.tmp");
    fs::write(&f2, "f2").unwrap();

    let config_path = root.join("config.toml");
    fs::write(
        &config_path,
        r#"
        max_depth = 1
        delete_paths = ["**/*.tmp"]
    "#,
    )
    .unwrap();

    let mut cmd = Command::cargo_bin("dep_clean").unwrap();
    cmd.arg("--path").arg(root).arg("--config").arg(&config_path);
    cmd.assert().success();

    // f1 should be preserved (depth 2)
    assert!(f1.exists());
    // f2 should be preserved (depth 3)
    assert!(f2.exists());

    // Run again with depth 2
    let mut cmd2 = Command::cargo_bin("dep_clean").unwrap();
    fs::write(
        &config_path,
        r#"
        max_depth = 2
        delete_paths = ["**/*.tmp"]
    "#,
    )
    .unwrap();
    cmd2.arg("--path").arg(root).arg("--config").arg(&config_path);
    cmd2.assert().success();

    // f1 should be deleted (depth 2)
    assert!(!f1.exists());
    // f2 should be preserved (depth 3)
    assert!(f2.exists());
}

#[test]
fn test_min_age() {
    let dir = tempdir().unwrap();
    let root = dir.path();

    let old_file = root.join("old.tmp");
    fs::write(&old_file, "old").unwrap();
    let new_file = root.join("new.tmp");
    fs::write(&new_file, "new").unwrap();

    // Set old_file to 2 days ago
    let two_days_ago = std::time::SystemTime::now() - std::time::Duration::from_secs(2 * 24 * 3600);
    filetime::set_file_mtime(&old_file, FileTime::from_system_time(two_days_ago)).unwrap();

    let config_path = root.join("config.toml");
    fs::write(
        &config_path,
        r#"
        min_age = "1d"
        delete_paths = ["*.tmp"]
    "#,
    )
    .unwrap();

    let mut cmd = Command::cargo_bin("dep_clean").unwrap();
    cmd.arg("--path").arg(root).arg("--config").arg(&config_path);
    cmd.assert().success();

    // old_file should be deleted
    assert!(!old_file.exists());
    // new_file should be preserved
    assert!(new_file.exists());
}

#[test]
fn test_default_config_initialization() {
    let dir = tempdir().unwrap();
    let home = dir.path().join("fake_home");
    fs::create_dir(&home).unwrap();

    let mut cmd = Command::cargo_bin("dep_clean").unwrap();
    // Use our special override variable
    cmd.env("DEPCLEAN_HOME", &home);
    
    // We need to provide a path to run on, otherwise it might run on the current dir
    let target_dir = dir.path().join("target_dir");
    fs::create_dir(&target_dir).unwrap();
    
    cmd.arg("--path").arg(&target_dir);
    cmd.assert().success();

    // Verify config was created
    let config_file = home.join(".config").join("depclean").join("depclean.toml");
    let ignore_file = home.join(".config").join("depclean").join("ignore");
    
    assert!(config_file.exists());
    assert!(ignore_file.exists());
    
    let content = fs::read_to_string(&config_file).unwrap();
    assert!(content.contains("delete_paths"));
}

#[test]
fn test_default_ignore_rules() {
    let dir = tempdir().unwrap();
    let home = dir.path().join("fake_home");
    fs::create_dir_all(&home).unwrap();

    // Pre-create the global ignore file with .git
    let config_dir = home.join(".config").join("depclean");
    fs::create_dir_all(&config_dir).unwrap();
    let ignore_file = config_dir.join("ignore");
    fs::write(&ignore_file, ".git").unwrap();

    let target_dir = dir.path().join("target_dir");
    fs::create_dir(&target_dir).unwrap();
    let git_dir = target_dir.join(".git");
    fs::create_dir(&git_dir).unwrap();
    let git_content = git_dir.join("config");
    fs::write(&git_content, "git config").unwrap();

    let mut cmd = Command::cargo_bin("dep_clean").unwrap();
    cmd.env("DEPCLEAN_HOME", &home);
    cmd.arg("--path").arg(&target_dir);
    // Use a config that deletes .git (if not ignored)
    let config_path = dir.path().join("local_config.toml");
    fs::write(&config_path, r#"delete_paths = [".git/**"]"#).unwrap();
    cmd.arg("--config").arg(&config_path);
    
    cmd.assert().success();

    // .git/config should still exist because .git is ignored in the global ignore file
    assert!(git_content.exists());
}

#[test]
fn test_age_units() {
    let dir = tempdir().unwrap();
    let root = dir.path();

    let file_h = root.join("hour.tmp");
    fs::write(&file_h, "h").unwrap();
    let file_m = root.join("min.tmp");
    fs::write(&file_m, "m").unwrap();
    let file_s = root.join("sec.tmp");
    fs::write(&file_s, "s").unwrap();

    let now = std::time::SystemTime::now();
    
    // 2 hours ago
    filetime::set_file_mtime(&file_h, FileTime::from_system_time(now - std::time::Duration::from_secs(2 * 3600))).unwrap();
    // 2 minutes ago
    filetime::set_file_mtime(&file_m, FileTime::from_system_time(now - std::time::Duration::from_secs(120))).unwrap();
    // 2 seconds ago
    filetime::set_file_mtime(&file_s, FileTime::from_system_time(now - std::time::Duration::from_secs(2))).unwrap();

    let config_path = root.join("config.toml");
    fs::write(
        &config_path,
        r#"
        min_age = "1h"
        delete_paths = ["hour.tmp"]
    "#,
    )
    .unwrap();

    // Test Hour
    let mut cmd = Command::cargo_bin("dep_clean").unwrap();
    cmd.arg("--path").arg(root).arg("--config").arg(&config_path);
    cmd.assert().success();
    assert!(!file_h.exists());

    // Test Minute
    fs::write(&config_path, r#"min_age = "1m"
delete_paths = ["min.tmp"]"#).unwrap();
    let mut cmd = Command::cargo_bin("dep_clean").unwrap();
    cmd.arg("--path").arg(root).arg("--config").arg(&config_path);
    cmd.assert().success();
    assert!(!file_m.exists());

    // Test Second
    fs::write(&config_path, r#"min_age = "1s"
delete_paths = ["sec.tmp"]"#).unwrap();
    let mut cmd = Command::cargo_bin("dep_clean").unwrap();
    cmd.arg("--path").arg(root).arg("--config").arg(&config_path);
    cmd.assert().success();
    assert!(!file_s.exists());
}

#[test]
fn test_symlinks() {
    let dir = tempdir().unwrap();
    let root = dir.path();

    let target_file = root.join("target.txt");
    fs::write(&target_file, "original").unwrap();

    let link_file = root.join("link.txt");
    
    #[cfg(unix)]
    if let Err(_) = std::os::unix::fs::symlink(&target_file, &link_file) {
        return; // Skip if can't create symlink
    }
    #[cfg(windows)]
    if let Err(_) = std::os::windows::fs::symlink_file(&target_file, &link_file) {
        return; // Skip if can't create symlink (likely permission)
    }

    let config_path = root.join("config.toml");
    fs::write(
        &config_path,
        r#"
        delete_paths = ["link.txt"]
    "#,
    )
    .unwrap();

    let mut cmd = Command::cargo_bin("dep_clean").unwrap();
    cmd.arg("--path").arg(root).arg("--config").arg(&config_path);
    cmd.assert().success();

    // Link should be deleted
    assert!(!link_file.exists());
    // Target should STILL EXIST
    assert!(target_file.exists());
}

#[test]
fn test_git_preservation() {
    let dir = tempdir().unwrap();
    let root = dir.path();
    let home = dir.path().join("fake_home");
    fs::create_dir_all(&home).unwrap();

    // Ensure global ignore has .git
    let config_dir = home.join(".config").join("depclean");
    fs::create_dir_all(&config_dir).unwrap();
    fs::write(config_dir.join("ignore"), ".git").unwrap();

    // Create a populated .git
    let git_dir = root.join(".git");
    fs::create_dir(&git_dir).unwrap();
    fs::write(git_dir.join("HEAD"), "ref: refs/heads/main").unwrap();
    fs::write(git_dir.join("config"), "[core]\nrepositoryformatversion = 0").unwrap();
    let objects_dir = git_dir.join("objects");
    fs::create_dir(&objects_dir).unwrap();
    fs::write(objects_dir.join("some_blob"), "data").unwrap();

    // Create a file that SHOULD be deleted
    let trash_file = root.join("trash.tmp");
    fs::write(&trash_file, "delete me").unwrap();

    let config_path = root.join("config.toml");
    fs::write(
        &config_path,
        r#"
        delete_paths = ["**/*"]
    "#,
    )
    .unwrap();

    let mut cmd = Command::cargo_bin("dep_clean").unwrap();
    cmd.env("DEPCLEAN_HOME", &home);
    cmd.arg("--path").arg(root).arg("--config").arg(&config_path);
    cmd.assert().success();

    // .git should be preserved
    assert!(git_dir.join("HEAD").exists());
    assert!(git_dir.join("config").exists());
    assert!(objects_dir.join("some_blob").exists());
    
    // Trash file should be deleted
    assert!(!trash_file.exists());
}

#[test]
fn test_invalid_config() {
    let dir = tempdir().unwrap();
    let config_path = dir.path().join("bad_config.toml");
    fs::write(&config_path, "not toml at all").unwrap();

    let mut cmd = Command::cargo_bin("dep_clean").unwrap();
    cmd.arg("--config").arg(&config_path);
    // Should fail because of .expect("Failed to load config")
    cmd.assert().failure();
}

#[test]
fn test_malformed_age() {
    let dir = tempdir().unwrap();
    let root = dir.path();
    let file = root.join("test.tmp");
    fs::write(&file, "data").unwrap();

    let config_path = dir.path().join("config.toml");
    fs::write(
        &config_path,
        r#"
        min_age = "invalid"
        delete_paths = ["*.tmp"]
    "#,
    )
    .unwrap();

    let mut cmd = Command::cargo_bin("dep_clean").unwrap();
    cmd.arg("--path").arg(root).arg("--config").arg(&config_path);
    // Malformed age should be ignored or cause a skip, but not a panic in main
    // Currently parse_duration returns None which main handles by continuing
    cmd.assert().success();
    
    // File should STILL EXIST because "invalid" couldn't be parsed
    assert!(file.exists());
}

#[test]
fn test_explicit_ignore_file_arg() {
    let dir = tempdir().unwrap();
    let root = dir.path();

    let trash = root.join("trash.tmp");
    fs::write(&trash, "trash").unwrap();
    let secret = root.join("secret.tmp");
    fs::write(&secret, "secret").unwrap();

    // Create a custom ignore file
    let ignore_path = root.join("custom.ignore");
    fs::write(&ignore_path, "secret.tmp").unwrap();

    let config_path = root.join("config.toml");
    fs::write(&config_path, r#"delete_paths = ["*.tmp"]"#).unwrap();

    let mut cmd = Command::cargo_bin("dep_clean").unwrap();
    cmd.arg("--path")
        .arg(root)
        .arg("--config")
        .arg(&config_path)
        .arg("--ignore-file")
        .arg(&ignore_path);
    cmd.assert().success();

    // Trash should be deleted
    assert!(!trash.exists());
    // Secret should be preserved
    assert!(secret.exists());
}

#[test]
fn test_permission_denied() {
    let dir = tempdir().unwrap();
    let root = dir.path();
    let file = root.join("protected.tmp");
    fs::write(&file, "cannot touch this").unwrap();

    // Set read-only
    let mut perms = fs::metadata(&file).unwrap().permissions();
    perms.set_readonly(true);
    fs::set_permissions(&file, perms).unwrap();

    let config_path = root.join("config.toml");
    fs::write(&config_path, r#"delete_paths = ["*.tmp"]"#).unwrap();

    let mut cmd = Command::cargo_bin("dep_clean").unwrap();
    cmd.arg("--path").arg(root).arg("--config").arg(&config_path);

    // Should succeed (not panic), but print a failure message
    // Note: On some CI environments as root, this might actually succeed in deleting.
    // But on local dev it should show the failure message if it fails.
    let output = cmd.output().unwrap();
    let stdout = String::from_utf8_lossy(&output.stdout);
    
    if !file.exists() {
        // If it was deleted (e.g. running as admin), that's fine too for this test
    } else {
        assert!(stdout.contains("Failed to delete file"));
    }

    // Reset permissions so tempdir can cleanup
    if file.exists() {
        let mut perms = fs::metadata(&file).unwrap().permissions();
        perms.set_readonly(false);
        let _ = fs::set_permissions(&file, perms);
    }
}

#[test]
fn test_nonexistent_config() {
    let dir = tempdir().unwrap();
    let config_path = dir.path().join("missing.toml");

    let mut cmd = Command::cargo_bin("dep_clean").unwrap();
    cmd.arg("--config").arg(&config_path);
    // Should fail because of .expect("Failed to load config")
    cmd.assert().failure();
}

#[test]
fn test_invalid_glob_config() {
    let dir = tempdir().unwrap();
    let root = dir.path();
    let config_path = root.join("config.toml");
    // Invalid glob (unclosed bracket)
    fs::write(&config_path, r#"delete_paths = ["*["]"#).unwrap();

    let mut cmd = Command::cargo_bin("dep_clean").unwrap();
    cmd.arg("--path").arg(root).arg("--config").arg(&config_path);
    // Should panic at .expect("Invalid glob pattern")
    cmd.assert().failure();
}

#[test]
fn test_directory_preservation() {
    let dir = tempdir().unwrap();
    let root = dir.path();

    let target_dir = root.join("target");
    fs::create_dir(&target_dir).unwrap();
    let file = target_dir.join("data.tmp");
    fs::write(&file, "data").unwrap();

    let config_path = root.join("config.toml");
    fs::write(&config_path, r#"delete_paths = ["target/**"]"#).unwrap();

    let mut cmd = Command::cargo_bin("dep_clean").unwrap();
    cmd.arg("--path").arg(root).arg("--config").arg(&config_path);
    cmd.assert().success();

    // File should be gone
    assert!(!file.exists());
    // BUT the directory should still exist (current behavior)
    assert!(target_dir.exists());
}

#[test]
fn test_complex_duration_parsing() {
    let dir = tempdir().unwrap();
    let root = dir.path();

    let f1 = root.join("f1.tmp");
    fs::write(&f1, "1").unwrap();
    let f2 = root.join("f2.tmp");
    fs::write(&f2, "2").unwrap();

    let config_path = root.join("config.toml");
    
    // Test: no unit (should be ignored)
    fs::write(&config_path, r#"min_age = "10"
delete_paths = ["f1.tmp"]"#).unwrap();
    let mut cmd = Command::cargo_bin("dep_clean").unwrap();
    cmd.arg("--path").arg(root).arg("--config").arg(&config_path);
    cmd.assert().success();
    assert!(f1.exists());

    // Test: only unit (should be ignored)
    fs::write(&config_path, r#"min_age = "d"
delete_paths = ["f2.tmp"]"#).unwrap();
    let mut cmd = Command::cargo_bin("dep_clean").unwrap();
    cmd.arg("--path").arg(root).arg("--config").arg(&config_path);
    cmd.assert().success();
    assert!(f2.exists());

    // Test: zero age (should delete immediately)
    fs::write(&config_path, r#"min_age = "0s"
delete_paths = ["f1.tmp"]"#).unwrap();
    let mut cmd = Command::cargo_bin("dep_clean").unwrap();
    cmd.arg("--path").arg(root).arg("--config").arg(&config_path);
    cmd.assert().success();
    assert!(!f1.exists());
}
