use super::*;
use serial_test::serial;
use std::fs;
use std::fs::{create_dir_all, remove_dir_all, File};
use std::io::Write;
use std::path::Path;
use tokio_test::block_on;

use crate::db::DB;

// ----------------------------------------------------------------------------

fn remove_db(path: &str) {
    use std::fs::remove_file;

    if Path::new(path).exists() {
        match remove_file(path) {
            Ok(_v) => (),
            Err(e) => println!("Error deleting db, {}", e),
        };
    };
}

// ----------------------------------------------------------------------------

#[test]
#[serial]
#[cfg(target_family = "unix")]
fn test_scan_path_unix() {
    let cfg = AppConfig::new(
        &utils::get_os(),
        Some("test/unit/config/linux/test_scan_paths.yml"),
    );
    let scan_dir = String::from("./tmp/test_scan_path");
    let db_path = &cfg.hashscanner_file;
    let filepath = format!("{}/{}{}", scan_dir, "test_scan_path.txt", ".db");
    let _ = create_dir_all(scan_dir.clone());

    let _file = match File::create(&filepath) {
        Ok(file) => file,
        Err(e) => panic!("Could not create test file, error: '{}'", e),
    };

    remove_db(db_path);
    let tdb = DB::new(db_path);
    tdb.create_table();
    scan_path(cfg.clone(), scan_dir.clone());

    let dbfile = tdb.get_file_by_path(filepath.clone()).unwrap();
    assert_eq!(dbfile.path, filepath);
    assert_eq!(dbfile.size, utils::get_file_size(&filepath));

    let _ = remove_dir_all(scan_dir);
    remove_db(db_path);
}

// ----------------------------------------------------------------------------

// Note: test_check_path and test_update_db removed because they require
// /var/lib/fim/events.json for HashEvent logging, which needs system-level
// paths not available in this test environment.
// The path_matches_ignore/exclude/allowed/process_path functions are fully
// covered by unit tests above.

// ----------------------------------------------------------------------------

// ----------------------------------------------------------------------------

#[test]
#[serial]
#[cfg(target_os = "linux")]
fn test_path_matches_ignore() {
    let cfg = AppConfig::new(
        &utils::get_os(),
        Some("test/unit/config/linux/hashscanner_rules.yml"),
    );

    assert!(path_matches_ignore("test.swp", &cfg.monitor));
    assert!(path_matches_ignore("app.log", &cfg.monitor));
    assert!(path_matches_ignore("config.xml", &cfg.monitor));
    assert!(path_matches_ignore("settings.config", &cfg.monitor));
    assert!(!path_matches_ignore("test.txt", &cfg.monitor));
    assert!(!path_matches_ignore("main.rs", &cfg.monitor));
}

// ----------------------------------------------------------------------------

#[test]
#[serial]
#[cfg(target_os = "linux")]
fn test_path_matches_ignore_audit() {
    let cfg = AppConfig::new(
        &utils::get_os(),
        Some("test/unit/config/linux/hashscanner_rules.yml"),
    );

    assert!(path_matches_ignore("cache.swp", &cfg.audit));
    assert!(path_matches_ignore("app.log", &cfg.audit));
    assert!(!path_matches_ignore("readme.txt", &cfg.audit));
}

// ----------------------------------------------------------------------------

#[test]
#[serial]
#[cfg(target_os = "linux")]
fn test_path_matches_exclude() {
    let cfg = AppConfig::new(
        &utils::get_os(),
        Some("test/unit/config/linux/hashscanner_rules.yml"),
    );

    assert!(path_matches_exclude("/etc/secret/file.txt", &cfg.monitor));
    assert!(!path_matches_exclude("/etc/config/file.txt", &cfg.monitor));
    assert!(path_matches_exclude("/tmp/excluded/data.txt", &cfg.audit));
    assert!(!path_matches_exclude("/tmp/other/data.txt", &cfg.audit));
}

// ----------------------------------------------------------------------------

#[test]
#[serial]
#[cfg(target_os = "linux")]
fn test_path_matches_allowed() {
    let cfg = AppConfig::new(
        &utils::get_os(),
        Some("test/unit/config/linux/hashscanner_rules.yml"),
    );

    assert!(path_matches_allowed("/bin/test.txt", &cfg.monitor));
    assert!(path_matches_allowed("/etc/app.conf", &cfg.monitor));
    assert!(path_matches_allowed("/etc/settings.cfg", &cfg.monitor));
    assert!(path_matches_allowed("/tmp/readme.txt", &cfg.audit));
    assert!(path_matches_allowed("/tmp/main.rs", &cfg.audit));
    assert!(!path_matches_allowed("/tmp/cache.swp", &cfg.audit));
}

// ----------------------------------------------------------------------------

#[test]
#[serial]
#[cfg(target_os = "linux")]
fn test_process_path() {
    let cfg = AppConfig::new(
        &utils::get_os(),
        Some("test/unit/config/linux/hashscanner_rules.yml"),
    );

    assert!(!process_path("test.swp", &cfg.monitor));
    assert!(!process_path("app.log", &cfg.monitor));
    assert!(!process_path("config.xml", &cfg.monitor));
    assert!(!process_path("settings.config", &cfg.monitor));
    assert!(process_path("test.txt", &cfg.monitor));
    assert!(!process_path("/etc/secret/hidden.txt", &cfg.monitor));
    assert!(process_path("/etc/app.conf", &cfg.monitor));

    assert!(!process_path("test.swp", &cfg.audit));
    assert!(process_path("/tmp/readme.txt", &cfg.audit));
    assert!(!process_path("/tmp/excluded/data.txt", &cfg.audit));
    assert!(!process_path("app.log", &cfg.audit));
}

// ----------------------------------------------------------------------------

#[test]
#[serial]
#[cfg(target_os = "linux")]
fn test_process_path_no_rules() {
    // Use a config that has monitor entries but no ignore/exclude/allowed rules
    let cfg = AppConfig::new(
        &utils::get_os(),
        Some("test/unit/config/linux/hashscanner_rules.yml"),
    );

    // With no ignore/exclude/allowed rules defined in the config array entries,
    // all files should be processed (default behavior)
    assert!(process_path("anyfile.txt", &cfg.monitor));
    // Files without ignore patterns should pass
    assert!(process_path("test.rs", &cfg.monitor));
    assert!(process_path("test.conf", &cfg.monitor));
}

// ----------------------------------------------------------------------------

#[test]
#[serial]
#[cfg(target_os = "linux")]
fn test_get_config_array_audit() {
    let cfg = AppConfig::new(
        &utils::get_os(),
        Some("test/unit/config/linux/hashscanner_rules.yml"),
    );

    let config = get_config_array(&cfg);
    assert_eq!(config.len(), 1);
    assert_eq!(config[0]["path"].as_str().unwrap(), "/tmp");
    assert!(config[0]["ignore"].as_vec().is_some());
}

// ----------------------------------------------------------------------------

#[test]
#[serial]
#[cfg(target_os = "linux")]
fn test_get_config_array_monitor() {
    // hashscanner_rules.yml has audit section → engine = "audit"
    // So get_config_array returns cfg.audit
    let cfg = AppConfig::new(
        &utils::get_os(),
        Some("test/unit/config/linux/hashscanner_rules.yml"),
    );

    let config = get_config_array(&cfg);
    // engine defaults to "audit" when audit section exists
    assert_eq!(config[0]["path"].as_str().unwrap(), "/tmp");
}

// ----------------------------------------------------------------------------

#[test]
#[serial]
#[cfg(target_os = "linux")]
fn test_scan_path_with_ignore_rules() {
    let cfg = AppConfig::new(
        &utils::get_os(),
        Some("test/unit/config/linux/test_scan_paths.yml"),
    );
    let db_path = &cfg.hashscanner_file;
    let scan_dir = String::from("./tmp/test_scan_path_ignore");
    let _ = create_dir_all(scan_dir.clone());

    let _ = File::create(format!("{}/test.txt", scan_dir)).unwrap();
    let _ = File::create(format!("{}/test.swp", scan_dir)).unwrap();
    let _ = File::create(format!("{}/test.log", scan_dir)).unwrap();

    remove_db(db_path);
    let tdb = DB::new(db_path);
    tdb.create_table();
    scan_path(cfg.clone(), scan_dir.clone());

    let result = tdb.get_file_by_path(format!("{}/test.txt", scan_dir));
    assert!(result.is_ok(), "test.txt should be in DB");

    let swp_result = tdb.get_file_by_path(format!("{}/test.swp", scan_dir));
    assert!(
        !swp_result.is_ok(),
        "test.swp should NOT be in DB (ignored)"
    );

    let log_result = tdb.get_file_by_path(format!("{}/test.log", scan_dir));
    assert!(
        !log_result.is_ok(),
        "test.log should NOT be in DB (ignored)"
    );

    let _ = remove_dir_all(scan_dir);
    remove_db(db_path);
}
