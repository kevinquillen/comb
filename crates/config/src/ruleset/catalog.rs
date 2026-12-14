//! Typed native selections alongside physical PHP references; no PHP is loaded.
use std::{
    ffi::OsString,
    path::{Path, PathBuf},
};

/// A compiled native sniff with its canonical PHPCS identity.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub enum NativeSniff {
    /// Generic.Files.LineEndings; other native implementations remain unavailable.
    LineEndings,
}
impl NativeSniff {
    /// Return the canonical three-part identifier, independently of any PHP path.
    pub fn code(self) -> &'static str {
        match self {
            Self::LineEndings => "Generic.Files.LineEndings",
        }
    }
}

/// A selected physical extension or a compiled native implementation.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum SniffTarget {
    /// Filesystem selection only; this does not authorize executing PHP.
    PhpFile(PathBuf),
    /// A native symbol, never a pretend PHP file or filesystem path.
    Native(NativeSniff),
}

/// Lexical identity used before canonicalization; path component equality is insufficient.
#[derive(Clone, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub(crate) enum Identity {
    PhpFile(OsString),
    Native(NativeSniff),
}
impl SniffTarget {
    /// Preserve byte-exact path deduplication separately from native identities.
    pub(crate) fn identity(&self) -> Identity {
        match self {
            Self::PhpFile(p) => Identity::PhpFile(p.as_os_str().to_owned()),
            Self::Native(id) => Identity::Native(*id),
        }
    }
    /// Resolve only physical paths, retaining native symbols without filesystem probes.
    pub(crate) fn canonical(self, cwd: &Path) -> Result<Self, std::io::Error> {
        match self {
            Self::PhpFile(p) => Ok(Self::PhpFile(cwd.join(p).canonicalize()?)),
            Self::Native(_) => Ok(self),
        }
    }
    /// File-reference expansion compares raw paths; a native ID is already a code.
    pub(crate) fn is_path_reference(&self, reference: &[u8]) -> bool {
        matches!(self,Self::PhpFile(p) if p.as_os_str().as_encoded_bytes()==reference)
    }
    /// Derive property targets lazily, preserving legacy invalid-path failure timing.
    pub(crate) fn code(&self) -> Result<Vec<u8>, super::rules::Error> {
        match self {
            Self::PhpFile(p) => super::rules::sniff_code(p),
            Self::Native(id) => Ok(id.code().as_bytes().to_vec()),
        }
    }
    /// Project legacy plans only when no native catalog was supplied.
    pub(crate) fn into_file(self) -> Result<PathBuf, super::includes::Error> {
        match self {
            Self::PhpFile(p) => Ok(p),
            Self::Native(_) => Err(super::includes::Error::Unsupported(PathBuf::from(
                "native target in filesystem-only plan",
            ))),
        }
    }
}

/// Package-owned native names available alongside the existing filesystem resolver.
///
/// Only canonical exact sniff references are admitted. Whole-standard/category
/// ordering and other native implementations remain unsupported. Physical lookup
/// remains authoritative; returned PHP selections must not be executed implicitly.
#[derive(Clone, Debug)]
pub struct NativeCatalog {
    root: PathBuf,
}
impl NativeCatalog {
    /// Identify the package's bundled standards root without creating placeholder files.
    /// # Errors
    /// Rejects relative installation paths. No source or XML is read by construction.
    pub fn new(installation: &Path) -> Result<Self, super::references::Error> {
        if !installation.is_absolute() {
            return Err(super::references::Error::Unsupported(
                installation.to_path_buf(),
            ));
        }
        Ok(Self {
            root: installation.join("src/Standards"),
        })
    }
    /// Reject visiting owned standard metadata until native own-sniff order is implemented.
    pub(crate) fn owns_ruleset(&self, path: &Path) -> bool {
        path.parent().and_then(Path::parent).is_some_and(|parent| {
            parent == self.root || self.root.canonicalize().is_ok_and(|root| parent == root)
        })
    }
    /// Supply an exact compiled selection after filesystem lookup has failed.
    pub(crate) fn resolve(
        &self,
        reference: &str,
        roots: &[PathBuf],
    ) -> Result<Option<NativeSniff>, super::references::Error> {
        if !roots.contains(&self.root) {
            return Ok(None);
        }
        let standard = reference.split('.').next().unwrap_or_default();
        if reference == NativeSniff::LineEndings.code() {
            return Ok(Some(NativeSniff::LineEndings));
        }
        if standard == "Generic" || self.root.join(standard).join("ruleset.xml").is_file() {
            return Err(super::references::Error::Unsupported(PathBuf::from(
                reference,
            )));
        }
        Ok(None)
    }
}
