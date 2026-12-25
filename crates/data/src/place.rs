//! Where a project may lie (DATA-LAYER.md, 3.4, questions 7 and 8).
//!
//! Every function here looks at names, marks and attributes. None opens a connection.

use std::path::{Component, Path, PathBuf, Prefix};

use crate::error::{Error, Result};

/// Folder names of services that keep a folder in step, in lower case.
const CLOUD_FOLDERS: [&str; 14] = [
    "google drive",
    "googledrive",
    "my drive",
    "iclouddrive",
    "icloud drive",
    "mobile documents",
    "box",
    "box sync",
    "nextcloud",
    "owncloud",
    "pclouddrive",
    "mega",
    "proton drive",
    "synologydrive",
];

/// The same, for services that add a name behind a space: "OneDrive - Company", "Dropbox (Company)".
const CLOUD_FOLDERS_WITH_NAME: [&str; 2] = ["onedrive", "dropbox"];

/// Entries by which a service marks its own folder.
const CLOUD_MARKS: [&str; 5] =
    [".dropbox", ".dropbox.cache", ".owncloudsync.log", ".nextcloudsync.log", ".tmp.driveupload"];

fn on_network(path: &Path) -> bool {
    match path.components().next() {
        Some(Component::Prefix(prefix)) => {
            matches!(prefix.kind(), Prefix::UNC(..) | Prefix::VerbatimUNC(..) | Prefix::DeviceNS(..))
        }
        _ => false,
    }
}

/// Whether the longest mount point above `path` in the text of `/proc/mounts` is a network drive.
fn on_network_mount(path: &Path, mounts: &str) -> bool {
    const NETWORK: [&str; 9] = ["nfs", "nfs4", "cifs", "smb3", "smbfs", "9p", "afs", "ceph", "fuse.sshfs"];
    mounts
        .lines()
        .filter_map(|line| {
            let mut fields = line.split(' ');
            let point = fields.nth(1)?.replace("\\040", " ");
            Some((point, fields.next()?))
        })
        .filter(|(point, _)| path.starts_with(point))
        .max_by_key(|(point, _)| point.len())
        .is_some_and(|(_, system)| NETWORK.contains(&system))
}

fn cloud_name(path: &Path) -> bool {
    path.components().any(|part| {
        let Component::Normal(name) = part else { return false };
        let name = name.to_string_lossy().to_lowercase();
        CLOUD_FOLDERS.contains(&name.as_str())
            || CLOUD_FOLDERS_WITH_NAME.iter().any(|cloud| {
                name.strip_prefix(cloud).is_some_and(|rest| rest.is_empty() || rest.starts_with(' '))
            })
    })
}

/// Windows marks what a cloud service holds: kept here, freed, or fetched when read.
#[cfg(windows)]
fn cloud_attribute(folder: &Path) -> bool {
    use std::os::windows::fs::MetadataExt as _;
    const PINNED: u32 = 0x0008_0000;
    const UNPINNED: u32 = 0x0010_0000;
    const RECALL_ON_OPEN: u32 = 0x0004_0000;
    const RECALL_ON_DATA_ACCESS: u32 = 0x0040_0000;
    std::fs::symlink_metadata(folder).is_ok_and(|data| {
        data.file_attributes() & (PINNED | UNPINNED | RECALL_ON_OPEN | RECALL_ON_DATA_ACCESS) != 0
    })
}

#[cfg(not(windows))]
fn cloud_attribute(_: &Path) -> bool {
    false
}

/// The place of a folder that exists or will be made: its nearest existing folder, with links and
/// drive letters resolved, and the rest. A drive letter that stands for a network drive becomes
/// its network name here.
fn resolved(folder: &Path) -> Result<PathBuf> {
    let full = std::path::absolute(folder).map_err(Error::disk("find the folder"))?;
    for existing in full.ancestors() {
        if let Ok(place) = existing.canonicalize() {
            return Ok(match full.strip_prefix(existing) {
                Ok(rest) if !rest.as_os_str().is_empty() => place.join(rest),
                _ => place,
            });
        }
    }
    Err(Error::Disk { what: "find the folder", reason: "the drive is not there".into() })
}

/// Refuses network drives. The database shares memory between processes, which a network drive
/// cannot give.
pub(crate) fn refuse_network(folder: &Path) -> Result<PathBuf> {
    let refused = || Error::PlaceNotAllowed { reason: "it is on a network drive".into() };
    // First by name alone, so that a network name is not even asked for.
    if on_network(folder) {
        return Err(refused());
    }
    let place = resolved(folder)?;
    let mounts = if cfg!(target_os = "linux") {
        std::fs::read_to_string("/proc/mounts").unwrap_or_default()
    } else {
        String::new()
    };
    if on_network(&place) || on_network_mount(&place, &mounts) { Err(refused()) } else { Ok(place) }
}

/// Refuses folders that a cloud service keeps in step, unless `allowed`.
pub(crate) fn refuse_cloud(place: &Path, allowed: bool) -> Result<()> {
    let marked = |folder: &Path| {
        cloud_attribute(folder) || CLOUD_MARKS.iter().any(|mark| folder.join(mark).symlink_metadata().is_ok())
    };
    if !allowed && (cloud_name(place) || place.ancestors().any(marked)) {
        return Err(Error::PlaceNotAllowed { reason: "a cloud service keeps this folder in step".into() });
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn cloud_folders_by_name() {
        for cloud in
            ["a/OneDrive/Lot-7", "a/OneDrive - Example Company/x", "Dropbox (Example)/x", "My Drive/x"]
        {
            assert!(cloud_name(Path::new(cloud)), "{cloud}");
        }
        for own in ["a/Lot-7", "a/Box Canyon Road", "a/megalith", "a/dropboxes", "a/my drives"] {
            assert!(!cloud_name(Path::new(own)), "{own}");
        }
    }

    #[cfg(windows)]
    #[test]
    fn network_names() {
        for far in [r"\\server\share\Lot-7", r"\\?\UNC\server\share\Lot-7", "//server/share/x", r"\\.\pipe\x"]
        {
            assert!(on_network(Path::new(far)), "{far}");
            assert_eq!(refuse_network(Path::new(far)).unwrap_err().name(), "place-not-allowed");
        }
        assert!(!on_network(Path::new(r"\\?\C:\Lot-7")));
        assert!(!on_network(Path::new(r"C:\Lot-7")));
    }

    #[test]
    fn network_mounts() {
        let mounts = "/dev/sda1 / ext4 rw 0 0\nhost:/x /srv/my\\040jobs nfs4 rw 0 0\n/dev/sdb1 /srv/my\\040jobs/here ext4 rw 0 0\n";
        assert!(on_network_mount(Path::new("/srv/my jobs/Lot-7"), mounts));
        assert!(!on_network_mount(Path::new("/srv/my jobs/here/Lot-7"), mounts));
        assert!(!on_network_mount(Path::new("/home/x"), mounts));
        assert!(!on_network_mount(Path::new("/home/x"), ""));
    }

    #[test]
    fn a_marked_folder_is_refused_until_somebody_says_yes() {
        let folder = std::env::temp_dir().join(format!("landsurvey-place-{}", std::process::id()));
        std::fs::create_dir_all(folder.join(".dropbox.cache")).unwrap();
        let place = refuse_network(&folder.join("new/Lot-7")).unwrap();
        assert_eq!(refuse_cloud(&place, false).unwrap_err().name(), "place-not-allowed");
        assert!(refuse_cloud(&place, true).is_ok());
        std::fs::remove_dir_all(&folder).unwrap();
    }
}
