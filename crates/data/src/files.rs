//! The files of a project, each named by its SHA-256 (DATA-LAYER.md, 1.6 and 3.4).

use std::fs::{self, File, OpenOptions};
use std::io::{BufReader, Read, Write};
use std::path::{Path, PathBuf};

use serde_json::{Map, Value, json};

use crate::error::{Error, Result};
use crate::hash::{Hash, hash_all};

/// The folder in a project that holds the files.
pub(crate) const FOLDER: &str = "files";
const INCOMING: &str = "incoming-";

/// What the store needs to know of a file. These are the fields `sha256`, `size`, `name` and
/// `outside` of a record of the kind `file`; the other fields belong to DL2.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct FileFacts {
    /// The hash of its content.
    pub sha256: Hash,
    /// Its size in bytes.
    pub size: u64,
    /// Its name without folders.
    pub name: String,
    /// For a file over the limit of the project, which stays where it is: its last known place.
    pub outside: Option<String>,
}

impl FileFacts {
    /// The fields for the body of a `file` record. The caller may add others.
    #[must_use]
    pub fn fields(&self) -> Map<String, Value> {
        let mut fields = Map::new();
        fields.insert("name".into(), json!(self.name));
        fields.insert("sha256".into(), json!(self.sha256.to_string()));
        fields.insert("size".into(), json!(self.size));
        if let Some(place) = &self.outside {
            fields.insert("outside".into(), json!(place));
        }
        fields
    }

    pub(crate) fn read(body: &Value) -> Result<Self> {
        let field = |name: &'static str| {
            body.get(name).filter(|value| !value.is_null()).ok_or(Error::MissingField { field: name.into() })
        };
        let sha256 =
            field("sha256")?.as_str().and_then(|text| Hash::parse(text).ok()).ok_or(Error::WrongField {
                field: "sha256".into(),
                expected: "64 lower case hexadecimal digits",
            })?;
        let size = field("size")?
            .as_u64()
            .ok_or(Error::WrongField { field: "size".into(), expected: "a count of bytes" })?;
        let name =
            field("name")?.as_str().filter(|name| !name.is_empty() && !name.contains(['/', '\\'])).ok_or(
                Error::WrongField { field: "name".into(), expected: "the name of a file without folders" },
            )?;
        let outside = match body.get("outside") {
            None | Some(Value::Null) => None,
            Some(Value::String(place)) => Some(place.clone()),
            Some(_) => {
                return Err(Error::WrongField { field: "outside".into(), expected: "a place as text" });
            }
        };
        Ok(Self { sha256, size, name: name.to_owned(), outside })
    }
}

/// How a file is found.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum Found {
    Unchanged,
    Changed,
    Missing,
}

/// The folder `files`.
#[derive(Debug, Clone)]
pub(crate) struct Files {
    folder: PathBuf,
}

fn name_of(path: &Path) -> String {
    path.file_name().map(|name| name.to_string_lossy().into_owned()).unwrap_or_default()
}

fn open(path: &Path) -> Result<File> {
    File::open(path).map_err(|error| match error.kind() {
        std::io::ErrorKind::NotFound => Error::MissingFile { file: name_of(path) },
        _ => Error::disk("read a file")(error),
    })
}

fn look(path: &Path, sha256: &Hash, size: u64) -> Result<Found> {
    let mut file = match open(path) {
        Ok(file) => file,
        Err(Error::MissingFile { .. }) => return Ok(Found::Missing),
        Err(other) => return Err(other),
    };
    let same_size = file.metadata().map_err(Error::disk("read a file"))?.len() == size;
    let same =
        same_size && hash_all(&mut file, |_| Ok(())).map_err(Error::disk("read a file"))? == (*sha256, size);
    Ok(if same { Found::Unchanged } else { Found::Changed })
}

impl Files {
    pub(crate) fn of_project(project: &Path) -> Self {
        Self { folder: project.join(FOLDER) }
    }

    /// Where a file with this hash lies: `files/3f/3f9a…`.
    pub(crate) fn path(&self, sha256: &Hash) -> PathBuf {
        let name = sha256.to_string();
        self.folder.join(name.get(..2).unwrap_or_default()).join(&name)
    }

    pub(crate) fn holds(&self, facts: &FileFacts) -> bool {
        fs::metadata(self.path(&facts.sha256)).is_ok_and(|data| data.is_file() && data.len() == facts.size)
    }

    /// Compares the content with the hash.
    pub(crate) fn look(&self, facts: &FileFacts) -> Result<Found> {
        match &facts.outside {
            None => look(&self.path(&facts.sha256), &facts.sha256, facts.size),
            Some(place) => look(Path::new(place), &facts.sha256, facts.size),
        }
    }

    /// Copies a file in by its hash. A file over the limit is only read.
    pub(crate) fn add(&self, source: &Path, limit: u64) -> Result<FileFacts> {
        let mut file = open(source)?;
        let size = file.metadata().map_err(Error::disk("read a file"))?.len();
        let name = name_of(source);
        if size > limit {
            let place = std::path::absolute(source).map_err(Error::disk("find the file"))?;
            let place = place.to_str().ok_or(Error::WrongField {
                field: "outside".into(),
                expected: "a place whose name is valid Unicode",
            })?;
            let (sha256, size) = hash_all(&mut file, |_| Ok(())).map_err(Error::disk("read a file"))?;
            return Ok(FileFacts { sha256, size, name, outside: Some(place.to_owned()) });
        }
        let (sha256, size) = self.take(&mut file, None)?;
        Ok(FileFacts { sha256, size, name, outside: None })
    }

    /// Writes the bytes under a temporary name, flushes them, and renames the file to its hash. With
    /// `expected`, bytes of another hash are thrown away with [`Error::ChangedFile`].
    pub(crate) fn take(&self, from: &mut impl Read, expected: Option<&Hash>) -> Result<(Hash, u64)> {
        let refused = Error::disk("write a file into the project");
        fs::create_dir_all(&self.folder).map_err(&refused)?;
        let (temporary, mut file) = self.temporary()?;
        let result = hash_all(from, |part| file.write_all(part))
            .and_then(|found| file.sync_all().map(|()| found))
            .map_err(&refused);
        drop(file);
        let result = result.and_then(|(sha256, size)| {
            if expected.is_some_and(|expected| *expected != sha256) {
                return Err(Error::ChangedFile { file: sha256.to_string() });
            }
            self.settle(&temporary, &sha256, size).map(|()| (sha256, size))
        });
        if temporary.exists() {
            // Only what this call wrote. If it stays, the check of the project names it.
            let _ = fs::remove_file(&temporary);
        }
        result
    }

    fn temporary(&self) -> Result<(PathBuf, File)> {
        let mut count = 0_u32;
        loop {
            let path = self.folder.join(format!("{INCOMING}{}-{count}", std::process::id()));
            match OpenOptions::new().write(true).create_new(true).open(&path) {
                Ok(file) => return Ok((path, file)),
                Err(error) if error.kind() == std::io::ErrorKind::AlreadyExists && count < 10_000 => {
                    count += 1
                }
                Err(error) => return Err(Error::disk("write a file into the project")(error)),
            }
        }
    }

    fn settle(&self, temporary: &Path, sha256: &Hash, size: u64) -> Result<()> {
        let refused = Error::disk("write a file into the project");
        let path = self.path(sha256);
        let there = |path: &Path| match look(path, sha256, size)? {
            Found::Unchanged => Ok(true),
            Found::Missing => Ok(false),
            Found::Changed => Err(Error::ChangedFile { file: sha256.to_string() }),
        };
        if there(&path)? {
            return Ok(());
        }
        let folder = path.parent().unwrap_or(&self.folder);
        fs::create_dir_all(folder).map_err(&refused)?;
        let mut rights = fs::metadata(temporary).map_err(&refused)?.permissions();
        rights.set_readonly(true);
        fs::set_permissions(temporary, rights).map_err(&refused)?;
        if let Err(error) = fs::rename(temporary, &path) {
            // Another writer may have brought the same file in the meantime.
            return if there(&path)? { Ok(()) } else { Err(refused(error)) };
        }
        flush_folder(folder)
    }

    /// Removes a file that no record names.
    pub(crate) fn remove(&self, sha256: &Hash) -> Result<()> {
        let refused = Error::disk("take a file back out of the project");
        let path = self.path(sha256);
        let mut rights = match fs::metadata(&path) {
            Ok(data) => data.permissions(),
            Err(error) if error.kind() == std::io::ErrorKind::NotFound => return Ok(()),
            Err(error) => return Err(refused(error)),
        };
        // Windows does not remove a file that is marked read-only.
        #[cfg(windows)]
        {
            #[allow(clippy::permissions_set_readonly_false, reason = "Windows has no such rights")]
            rights.set_readonly(false);
            fs::set_permissions(&path, rights).map_err(&refused)?;
        }
        #[cfg(not(windows))]
        let _ = &mut rights;
        fs::remove_file(&path).map_err(&refused)?;
        // The folder of the first two digits, when nothing else is in it.
        let _ = path.parent().map(fs::remove_dir);
        Ok(())
    }

    /// Puts a damaged file aside, so that the right one can take its place. Nothing is deleted.
    pub(crate) fn put_aside(&self, sha256: &Hash) -> Result<()> {
        let path = self.path(sha256);
        let aside = (1_u32..)
            .map(|count| path.with_file_name(format!("{sha256}.damaged-{count}")))
            .find(|path| !path.exists());
        match aside {
            Some(aside) => fs::rename(&path, aside).map_err(Error::disk("put a damaged file aside")),
            None => Ok(()),
        }
    }

    /// The names of all files that lie here, without their folders.
    pub(crate) fn names(&self) -> Result<Vec<String>> {
        let refused = Error::disk("list the files of the project");
        let mut names = Vec::new();
        let mut folders = vec![self.folder.clone()];
        while let Some(folder) = folders.pop() {
            let entries = match fs::read_dir(&folder) {
                Err(error) if error.kind() == std::io::ErrorKind::NotFound => continue,
                entries => entries.map_err(&refused)?,
            };
            for entry in entries {
                let entry = entry.map_err(&refused)?;
                if entry.file_type().map_err(&refused)?.is_dir() {
                    folders.push(entry.path());
                } else {
                    names.push(name_of(&entry.path()));
                }
            }
        }
        names.sort();
        Ok(names)
    }

    pub(crate) fn reader(&self, sha256: &Hash) -> Result<BufReader<File>> {
        open(&self.path(sha256)).map(BufReader::new)
    }
}

/// On Windows the file system writes the change of a folder down before the next flush of the
/// database ends; elsewhere the folder itself has to be flushed.
#[cfg(windows)]
pub(crate) fn flush_folder(_: &Path) -> Result<()> {
    Ok(())
}

#[cfg(not(windows))]
pub(crate) fn flush_folder(folder: &Path) -> Result<()> {
    File::open(folder).and_then(|folder| folder.sync_all()).map_err(Error::disk("flush a folder"))
}
