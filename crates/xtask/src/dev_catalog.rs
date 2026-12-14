//! Explicit development-only XML metadata installation, independent of PHP.
use crate::{Error, Result};
use sha2::{Digest, Sha256};
use std::{
    collections::BTreeSet,
    fs,
    io::Write,
    path::{Path, PathBuf},
};

/// Exact pinned XML copies; these are metadata, not a native sniff registry.
const STANDARDS: &[(&str, &[u8])] = &[
    (
        "Generic",
        include_bytes!("../../cli/data/standards/Generic/ruleset.xml"),
    ),
    (
        "PEAR",
        include_bytes!("../../cli/data/standards/PEAR/ruleset.xml"),
    ),
    (
        "PSR1",
        include_bytes!("../../cli/data/standards/PSR1/ruleset.xml"),
    ),
    (
        "PSR12",
        include_bytes!("../../cli/data/standards/PSR12/ruleset.xml"),
    ),
    (
        "PSR2",
        include_bytes!("../../cli/data/standards/PSR2/ruleset.xml"),
    ),
    (
        "Squiz",
        include_bytes!("../../cli/data/standards/Squiz/ruleset.xml"),
    ),
    (
        "Zend",
        include_bytes!("../../cli/data/standards/Zend/ruleset.xml"),
    ),
];
const MANIFEST: &[u8] = include_bytes!("../../cli/data/standards/catalog.json");
const LICENSE: &[u8] = include_bytes!("../../cli/data/standards/PHPCS-LICENSE.txt");

/// Obtain unchanged bundled XML for a reviewed name, without filesystem or PHP I/O.
pub(super) fn xml(name: &str) -> Option<&'static [u8]> {
    STANDARDS
        .iter()
        .find_map(|(candidate, bytes)| (*candidate == name).then_some(*bytes))
}

/// Validate retained metadata against the workspace pin before touching output.
///
/// # Errors
/// Rejects unreadable lock data, a different upstream/license identity or data drift.
pub(super) fn validate(root: &Path) -> Result<()> {
    let manifest: serde_json::Value = serde_json::from_slice(MANIFEST)?;
    let lock: serde_json::Value =
        serde_json::from_slice(&fs::read(root.join("upstream.lock.json"))?)?;
    let entries = manifest["standards"]
        .as_array()
        .ok_or_else(|| Error::Invalid("invalid bundled standard manifest".into()))?;
    if manifest["schema_version"] != 1
        || manifest["upstream_commit"] != lock["upstream"]["commit"]
        || manifest["license_sha256"] != format!("{:x}", Sha256::digest(LICENSE))
        || manifest["license_sha256"] != lock["upstream"]["license_sha256"]
        || entries.len() != STANDARDS.len()
    {
        return Err(Error::Invalid(
            "bundled standard pin or license differs".into(),
        ));
    }
    for (entry, (name, bytes)) in entries.iter().zip(STANDARDS) {
        if entry["name"] != *name
            || entry["path"] != format!("{name}/ruleset.xml")
            || entry["sha256"] != format!("{:x}", Sha256::digest(bytes))
        {
            return Err(Error::Invalid(
                "bundled standard source digest differs".into(),
            ));
        }
    }
    Ok(())
}

/// List only generated files under the existing native installation convention.
fn files(installation: &Path) -> Vec<(PathBuf, &'static [u8])> {
    let directory = installation.join("src/Standards");
    let mut files = STANDARDS
        .iter()
        .map(|(name, bytes)| (directory.join(name).join("ruleset.xml"), *bytes))
        .collect::<Vec<_>>();
    files.push((directory.join("catalog.json"), MANIFEST));
    files.push((directory.join("PHPCS-LICENSE.txt"), LICENSE));
    files
}

/// Reject symlinks and non-directories without following a generated parent path.
fn directory_exists(path: &Path) -> Result<bool> {
    match fs::symlink_metadata(path) {
        Ok(metadata) if metadata.is_dir() => Ok(true),
        Ok(_) => Err(Error::Invalid(format!(
            "development catalog directory conflicts: {}",
            path.display()
        ))),
        Err(error) if error.kind() == std::io::ErrorKind::NotFound => Ok(false),
        Err(error) => Err(error.into()),
    }
}

/// Materialize reviewed metadata; verify every existing path before writing.
/// Existing equal files are retained. Conflicts and symlinks fail without overwrite;
/// unrelated files, including literal config, remain untouched. An I/O failure may
/// leave a partial generated layout that a later call can finish. Check never writes.
///
/// # Errors
/// Rejects conflicting bytes, symlink/non-directory parents and I/O failures.
pub(super) fn materialize(installation: &Path, check: bool) -> Result<()> {
    let files = files(installation);
    let directories = files
        .iter()
        .flat_map(|(path, _)| path.parent().into_iter().flat_map(Path::ancestors))
        .filter(|path| path.starts_with(installation))
        .collect::<BTreeSet<_>>();
    let mut missing = Vec::new();
    for directory in directories {
        if !directory_exists(directory)? {
            if check {
                return Err(Error::Invalid(format!(
                    "development catalog directory missing: {}",
                    directory.display()
                )));
            }
            missing.push(directory);
        }
    }
    let mut pending = Vec::new();
    for (path, bytes) in &files {
        match fs::symlink_metadata(path) {
            Ok(metadata)
                if metadata.is_file()
                    && metadata.len() == bytes.len() as u64
                    && fs::read(path)? == *bytes => {}
            Ok(_) => {
                return Err(Error::Invalid(format!(
                    "development catalog file conflicts: {}",
                    path.display()
                )));
            }
            Err(error) if error.kind() == std::io::ErrorKind::NotFound && !check => {
                pending.push((path, bytes))
            }
            Err(error) => return Err(error.into()),
        }
    }
    for directory in missing {
        fs::create_dir(directory)?;
    }
    for (path, bytes) in pending {
        fs::OpenOptions::new()
            .write(true)
            .create_new(true)
            .open(path)?
            .write_all(bytes)?;
    }
    Ok(())
}

/// Populate or verify XML metadata for the default Cargo debug/release layout.
/// This explicit development command uses retained bytes and never reads the
/// ignored oracle checkout, executes PHP or provides native sniff implementations.
/// Custom target/installation layouts and release packaging are separate work.
///
/// # Errors
/// Rejects pin/data drift, missing check-mode files, conflicting paths, symlinks
/// and filesystem failures. Existing differing files are never overwritten.
pub(super) fn run(root: &Path, check: bool) -> Result<()> {
    validate(root)?;
    materialize(&root.join("target"), check)?;
    println!(
        "Seven bundled XML standards {} at target/src/Standards; whole bundled standard execution remains unavailable.",
        if check { "verified" } else { "prepared" }
    );
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Verification is read-only; generation is repeatable and preserves config.
    #[test]
    fn catalog_installation_is_explicit_repeatable_and_preserves_user_files() {
        let temp = tempfile::tempdir().unwrap();
        let installation = temp.path().join("target");
        assert!(materialize(&installation, true).is_err());
        assert!(!installation.exists());
        materialize(&installation, false).unwrap();
        let config = installation.join("CodeSniffer.conf");
        fs::write(&config, b"USER DATA").unwrap();
        materialize(&installation, true).unwrap();
        materialize(&installation, false).unwrap();
        assert_eq!(fs::read(config).unwrap(), b"USER DATA");
        assert!(
            installation
                .join("src/Standards/PSR12/ruleset.xml")
                .is_file()
        );
        assert!(!installation.join("src/Standards/PSR12/Sniffs").exists());
    }

    /// Conflicting generated bytes reject before any other missing file is written.
    #[test]
    fn changed_catalog_files_are_never_overwritten() {
        let temp = tempfile::tempdir().unwrap();
        materialize(temp.path(), false).unwrap();
        let changed = temp.path().join("src/Standards/PSR12/ruleset.xml");
        let missing = temp.path().join("src/Standards/PEAR/ruleset.xml");
        fs::write(&changed, b"USER XML").unwrap();
        fs::remove_file(&missing).unwrap();
        assert!(materialize(temp.path(), false).is_err());
        assert!(!missing.exists());
        assert_eq!(fs::read(changed).unwrap(), b"USER XML");
    }

    /// Real retained XML supports named/default discovery without claiming rule execution.
    #[test]
    fn retained_catalog_resolves_names_defaults_and_explicit_projects() {
        use comb_config::{discovery::Source, persistent::Data, ruleset::standards, startup};
        let temp = tempfile::tempdir().unwrap();
        materialize(temp.path(), false).unwrap();
        let installation = temp.path().canonicalize().unwrap();
        let cwd = installation.join("project");
        fs::create_dir(&cwd).unwrap();
        let roots = standards::installed_paths(&installation, None).unwrap();
        for (name, bytes) in STANDARDS {
            let path = standards::locate(std::ffi::OsStr::new(name), &roots)
                .unwrap()
                .unwrap();
            assert_eq!(fs::read(&path).unwrap(), *bytes);
            assert_eq!(
                path,
                installation
                    .join("src/Standards")
                    .join(name)
                    .join("ruleset.xml")
            );
        }
        let default = startup::initialize(&[], &cwd, &installation, &Data::default()).unwrap();
        assert_eq!(default.source, Source::Default);
        assert_eq!(default.settings.standards, [b"PSR12".to_vec()]);
        let selected = startup::initialize(
            &[b"--standard=psr12".to_vec()],
            &cwd,
            &installation,
            &Data::default(),
        )
        .unwrap();
        assert_eq!(selected.source, Source::CommandLine);
        assert_eq!(selected.settings.standards, [b"PSR12".to_vec()]);
        let project = cwd.join("phpcs.xml.dist");
        fs::write(&project, b"<ruleset/>").unwrap();
        let selected = startup::initialize(&[], &cwd, &installation, &Data::default()).unwrap();
        assert_eq!(selected.source, Source::Project);
        assert_eq!(
            selected.settings.standards,
            [project.as_os_str().as_encoded_bytes().to_vec()]
        );
    }

    /// Retained catalog roots compose with actual third-party/default/project XML.
    #[test]
    fn prepared_catalog_loads_external_defaults_and_project_precedence() {
        use comb_config::{
            discovery::Source,
            persistent::Data,
            ruleset::{Mode, standards},
            startup,
        };
        let temp = tempfile::tempdir().unwrap();
        materialize(temp.path(), false).unwrap();
        let installation = temp.path().canonicalize().unwrap();
        let cwd = installation.join("project space");
        fs::create_dir(&cwd).unwrap();
        let builtin = startup::initialize(&[], &cwd, &installation, &Data::default()).unwrap();
        assert_eq!(builtin.source, Source::Default);
        let roots = standards::installed_paths(&installation, None).unwrap();
        let default =
            std::ffi::OsStr::new(std::str::from_utf8(&builtin.settings.standards[0]).unwrap());
        assert_eq!(
            standards::locate(default, &roots).unwrap().unwrap(),
            installation.join("src/Standards/PSR12/ruleset.xml")
        );

        let external = installation.join("inputs/styles/ProjectStyle/ruleset.xml");
        fs::create_dir_all(external.parent().unwrap()).unwrap();
        let external_xml =
            b"<ruleset name='External Style'><arg name='parallel' value='2'/></ruleset>";
        fs::write(&external, external_xml).unwrap();
        let mut data = Data::default();
        data.set(b"installed_paths", Some(b"./inputs/styles"))
            .unwrap();
        data.set(b"default_standard", Some(b"ProjectStyle"))
            .unwrap();
        let restored = startup::initialize(&[], &cwd, &installation, &data).unwrap();
        assert_eq!(restored.source, Source::Default);
        let loaded = startup::load(&restored, Mode::Check, &installation, &cwd).unwrap();
        assert_eq!(
            loaded.selected.paths.as_slice(),
            std::slice::from_ref(&external)
        );
        assert_eq!(loaded.selected.name, b"External Style");
        assert_eq!(loaded.settings.parallel, 2);

        let project = cwd.join("phpcs.xml");
        let project_xml = b"<ruleset name='Project XML'><arg name='parallel' value='3'/></ruleset>";
        fs::write(&project, project_xml).unwrap();
        let discovered = startup::initialize(&[], &cwd, &installation, &data).unwrap();
        assert_eq!(discovered.source, Source::Project);
        let loaded = startup::load(&discovered, Mode::Check, &installation, &cwd).unwrap();
        assert_eq!(
            loaded.selected.paths.as_slice(),
            std::slice::from_ref(&project)
        );
        assert_eq!(loaded.selected.name, b"Project XML");
        assert_eq!(loaded.settings.parallel, 3);

        let explicit = startup::initialize(
            &[b"--standard=projectstyle".to_vec()],
            &cwd,
            &installation,
            &data,
        )
        .unwrap();
        assert_eq!(explicit.source, Source::CommandLine);
        let loaded = startup::load(&explicit, Mode::Fix, &installation, &cwd).unwrap();
        assert_eq!(
            loaded.selected.paths.as_slice(),
            std::slice::from_ref(&external)
        );
        assert_eq!(loaded.settings.parallel, 2);
        assert_eq!(fs::read(external).unwrap(), external_xml);
        assert_eq!(fs::read(project).unwrap(), project_xml);
        assert_eq!(
            data.get(b"installed_paths"),
            Some(b"./inputs/styles".as_slice())
        );
    }

    /// A regular file in a directory position must fail without generating siblings.
    #[test]
    fn directory_conflicts_preserve_existing_bytes() {
        let temp = tempfile::tempdir().unwrap();
        fs::write(temp.path().join("src"), b"USER FILE").unwrap();
        assert!(materialize(temp.path(), false).is_err());
        assert_eq!(fs::read(temp.path().join("src")).unwrap(), b"USER FILE");
    }

    /// Generated directories and files cannot redirect output through symlinks.
    #[cfg(unix)]
    #[test]
    fn symlinked_output_paths_are_rejected_without_touching_targets() {
        use std::os::unix::fs::symlink;
        let temp = tempfile::tempdir().unwrap();
        let outside = tempfile::tempdir().unwrap();
        symlink(outside.path(), temp.path().join("src")).unwrap();
        assert!(materialize(temp.path(), false).is_err());
        assert_eq!(fs::read_dir(outside.path()).unwrap().count(), 0);
        fs::remove_file(temp.path().join("src")).unwrap();
        materialize(temp.path(), false).unwrap();
        let path = temp.path().join("src/Standards/PSR12/ruleset.xml");
        fs::remove_file(&path).unwrap();
        let target = outside.path().join("user.xml");
        fs::write(&target, xml("PSR12").unwrap()).unwrap();
        symlink(&target, path).unwrap();
        assert!(materialize(temp.path(), false).is_err());
        assert!(materialize(temp.path(), true).is_err());
        assert_eq!(fs::read(target).unwrap(), xml("PSR12").unwrap());
    }
}
