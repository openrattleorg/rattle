//! The local component registry and its fixture.

use std::fs;
use std::io;
use std::path::{Path, PathBuf};

use crate::registry::{install, list};

const CARD: &str = include_str!("fixtures/registry/card.rt");

/// A fresh empty folder under the system's temporary folder.
fn folder(name: &str) -> PathBuf {
    let dir = std::env::temp_dir().join(format!("ui-registry-{}-{name}", std::process::id()));
    let _ = fs::remove_dir_all(&dir);
    fs::create_dir_all(&dir).unwrap();
    dir
}

fn fixture(registry: &Path) {
    fs::create_dir_all(registry).unwrap();
    fs::write(registry.join("card.rt"), CARD).unwrap();
}

/// Makes a folder link without requiring Windows' symbolic-link privilege.
#[cfg(panic = "unwind")]
fn make_folder_link(target: &Path, link: &Path) {
    #[cfg(unix)]
    std::os::unix::fs::symlink(target, link).unwrap();
    #[cfg(windows)]
    {
        let made = std::process::Command::new("cmd")
            .arg("/C")
            .arg("mklink")
            .arg("/J")
            .arg(link)
            .arg(target)
            .output()
            .unwrap();
        assert!(
            made.status.success(),
            "mklink /J failed: {}{}",
            String::from_utf8_lossy(&made.stdout),
            String::from_utf8_lossy(&made.stderr)
        );
    }
}

#[test]
fn a_local_registry_installs_a_fixture_without_overwriting() {
    let work = folder("install");
    let registry = work.join("registry");
    let project = work.join("project");
    fixture(&registry);
    fs::create_dir(&project).unwrap();

    assert_eq!(list(&registry).unwrap(), vec!["card".to_string()]);
    let destination = install(&registry, "card", &project).unwrap();
    assert_eq!(destination, project.join("components/card.rt"));
    assert_eq!(fs::read_to_string(&destination).unwrap(), CARD);

    let error = install(&registry, "card", &project).unwrap_err();
    assert_eq!(error.kind(), io::ErrorKind::AlreadyExists);
    assert_eq!(fs::read_to_string(&destination).unwrap(), CARD);
    fs::remove_dir_all(&work).unwrap();
}

#[test]
fn a_local_registry_lists_only_components_and_rejects_bad_names() {
    let work = folder("list");
    let registry = work.join("registry");
    let project = work.join("project");
    fixture(&registry);
    fs::write(registry.join("zeta.rt"), CARD).unwrap();
    fs::write(registry.join("alpha.rt"), CARD).unwrap();
    fs::write(registry.join("notes.txt"), "not a component").unwrap();
    fs::create_dir(registry.join("directory.rt")).unwrap();
    fs::create_dir(&project).unwrap();

    assert_eq!(list(&registry).unwrap(), vec!["alpha".to_string(), "card".to_string(), "zeta".to_string()]);
    for bad in ["", ".", "..", "../card", "card/other", "card\\other", "C:", "C:foo"] {
        let error = install(&registry, bad, &project).unwrap_err();
        assert_eq!(error.kind(), io::ErrorKind::InvalidInput, "{bad:?}");
    }
    assert!(install(&registry, "missing", &project).is_err());
    assert!(!project.join("components").exists(), "a refused install wrote something");
    fs::remove_dir_all(&work).unwrap();
}

#[test]
#[cfg(panic = "unwind")]
fn a_source_link_outside_the_registry_is_refused() {
    let work = folder("source-link");
    let registry = work.join("registry");
    let project = work.join("project");
    let outside = work.join("outside");
    fs::create_dir_all(&registry).unwrap();
    fs::create_dir(&project).unwrap();
    fs::create_dir(&outside).unwrap();
    fs::write(outside.join("card.rt"), CARD).unwrap();
    #[cfg(unix)]
    std::os::unix::fs::symlink(outside.join("card.rt"), registry.join("card.rt")).unwrap();
    #[cfg(windows)]
    make_folder_link(&outside, &registry.join("card.rt"));

    let error = install(&registry, "card", &project).unwrap_err();
    assert_eq!(error.kind(), io::ErrorKind::PermissionDenied);
    assert!(error.to_string().contains("outside"), "{error}");
    assert!(!project.join("components").exists());
    let _ = fs::remove_dir_all(&work);
}

#[test]
#[cfg(panic = "unwind")]
fn a_components_link_outside_the_project_is_refused() {
    let work = folder("components-link");
    let registry = work.join("registry");
    let project = work.join("project");
    let outside = work.join("outside");
    fixture(&registry);
    fs::create_dir(&project).unwrap();
    fs::create_dir(&outside).unwrap();
    make_folder_link(&outside, &project.join("components"));

    let error = install(&registry, "card", &project).unwrap_err();
    assert_eq!(error.kind(), io::ErrorKind::PermissionDenied);
    assert!(error.to_string().contains("outside"), "{error}");
    assert!(!outside.join("card.rt").exists());
    let _ = fs::remove_dir_all(&work);
}

#[test]
#[cfg(panic = "unwind")]
fn a_destination_link_outside_the_project_is_refused() {
    let work = folder("destination-link");
    let registry = work.join("registry");
    let project = work.join("project");
    let outside = work.join("outside");
    fixture(&registry);
    let components = project.join("components");
    fs::create_dir_all(&components).unwrap();
    fs::create_dir(&outside).unwrap();
    make_folder_link(&outside, &components.join("card.rt"));

    let error = install(&registry, "card", &project).unwrap_err();
    assert_eq!(error.kind(), io::ErrorKind::PermissionDenied);
    assert!(error.to_string().contains("outside"), "{error}");
    assert!(!outside.join("card.rt").exists());
    let _ = fs::remove_dir_all(&work);
}
