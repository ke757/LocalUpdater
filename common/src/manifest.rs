use serde::{Deserialize, Serialize};

// ---------------------------------------------------------------------------
// FileAction
// ---------------------------------------------------------------------------

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum FileAction {
    Cp,
    Rm,
}

impl Default for FileAction {
    fn default() -> Self {
        Self::Cp
    }
}

// ---------------------------------------------------------------------------
// Server-side manifest (with action field)
// ---------------------------------------------------------------------------

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ServerManifest {
    pub version: String,
    pub files: Vec<ServerFileEntry>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ServerFileEntry {
    pub path: String,
    pub hash: String,
    #[serde(default)]
    pub action: Option<FileAction>,
}

impl ServerFileEntry {
    /// Returns the effective action -- defaults to `Cp` when `None`.
    pub fn effective_action(&self) -> FileAction {
        self.action.clone().unwrap_or_default()
    }
}

// ---------------------------------------------------------------------------
// Local manifest (no action field)
// ---------------------------------------------------------------------------

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct LocalManifest {
    pub version: String,
    pub files: Vec<LocalFileEntry>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct LocalFileEntry {
    pub path: String,
    pub hash: String,
}

// ---------------------------------------------------------------------------
// ServerManifest -> LocalManifest conversion
// ---------------------------------------------------------------------------

impl From<ServerManifest> for LocalManifest {
    fn from(server: ServerManifest) -> Self {
        let files = server
            .files
            .into_iter()
            .filter(|e| e.effective_action() != FileAction::Rm)
            .map(|e| LocalFileEntry {
                path: e.path,
                hash: e.hash,
            })
            .collect();

        LocalManifest {
            version: server.version,
            files,
        }
    }
}

// ---------------------------------------------------------------------------
// Version comparison
// ---------------------------------------------------------------------------

/// Determine whether an update should be performed.
///
/// Returns `true` when:
/// - The major versions differ, **or**
/// - `local_version < server_version`
///
/// Returns `false` when versions are equal or `local > server` with same major.
pub fn should_update(local_version: &str, server_version: &str) -> Result<bool, semver::Error> {
    let local: semver::Version = local_version.parse()?;
    let server: semver::Version = server_version.parse()?;

    if local.major != server.major {
        return Ok(true);
    }
    Ok(local < server)
}

// ---------------------------------------------------------------------------
// Tests
// ---------------------------------------------------------------------------

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn same_version_no_update() {
        assert!(!should_update("1.0.0", "1.0.0").unwrap());
    }

    #[test]
    fn minor_bump_triggers_update() {
        assert!(should_update("1.0.0", "1.1.0").unwrap());
    }

    #[test]
    fn patch_bump_triggers_update() {
        assert!(should_update("1.0.0", "1.0.1").unwrap());
    }

    #[test]
    fn major_change_triggers_update() {
        assert!(should_update("1.5.0", "2.0.0").unwrap());
    }

    #[test]
    fn major_downgrade_triggers_update() {
        assert!(should_update("2.0.0", "1.0.0").unwrap());
    }

    #[test]
    fn higher_local_same_major_no_update() {
        assert!(!should_update("1.3.0", "1.2.0").unwrap());
    }

    #[test]
    fn invalid_version_returns_error() {
        assert!(should_update("not_a_version", "1.0.0").is_err());
    }

    #[test]
    fn server_manifest_deserialize() {
        let json = r#"{
            "version": "2.5.1",
            "files": [
                { "path": "app.exe", "hash": "aaa", "action": "cp" },
                { "path": "config/config.toml", "hash": "bbb" },
                { "path": "plugins/old.dll", "hash": "ccc", "action": "rm" }
            ]
        }"#;

        let m: ServerManifest = serde_json::from_str(json).unwrap();
        assert_eq!(m.version, "2.5.1");
        assert_eq!(m.files.len(), 3);

        assert_eq!(m.files[0].effective_action(), FileAction::Cp);
        assert_eq!(m.files[1].action, None);
        assert_eq!(m.files[1].effective_action(), FileAction::Cp);
        assert_eq!(m.files[2].effective_action(), FileAction::Rm);
    }

    #[test]
    fn server_manifest_roundtrip() {
        let m = ServerManifest {
            version: "1.0.0".into(),
            files: vec![
                ServerFileEntry {
                    path: "a.txt".into(),
                    hash: "h1".into(),
                    action: Some(FileAction::Cp),
                },
                ServerFileEntry {
                    path: "b.txt".into(),
                    hash: "h2".into(),
                    action: Some(FileAction::Rm),
                },
            ],
        };

        let json = serde_json::to_string(&m).unwrap();
        let m2: ServerManifest = serde_json::from_str(&json).unwrap();
        assert_eq!(m2.version, "1.0.0");
        assert_eq!(m2.files.len(), 2);
    }

    #[test]
    fn server_to_local_excludes_rm() {
        let server = ServerManifest {
            version: "3.0.0".into(),
            files: vec![
                ServerFileEntry {
                    path: "keep.exe".into(),
                    hash: "h1".into(),
                    action: Some(FileAction::Cp),
                },
                ServerFileEntry {
                    path: "remove.dll".into(),
                    hash: "h2".into(),
                    action: Some(FileAction::Rm),
                },
                ServerFileEntry {
                    path: "also_keep.txt".into(),
                    hash: "h3".into(),
                    action: None,
                },
            ],
        };

        let local: LocalManifest = server.into();
        assert_eq!(local.version, "3.0.0");
        assert_eq!(local.files.len(), 2);
        assert_eq!(local.files[0].path, "keep.exe");
        assert_eq!(local.files[1].path, "also_keep.txt");
    }

    #[test]
    fn local_manifest_has_no_action_field() {
        let local = LocalManifest {
            version: "1.0.0".into(),
            files: vec![LocalFileEntry {
                path: "app.exe".into(),
                hash: "abc".into(),
            }],
        };
        let json = serde_json::to_string_pretty(&local).unwrap();
        assert!(!json.contains("action"));
    }
}
