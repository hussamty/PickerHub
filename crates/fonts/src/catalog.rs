//! What is known, rather than guessed, about font files: the reviewed open catalog, by digest.
//! A family name, an installation or a file's own words never decide a license here.
use serde::{Deserialize, Serialize};
use sha2::{Digest, Sha256};
use std::collections::{BTreeMap, HashMap};

pub fn sha256(data: &[u8]) -> String {
    Sha256::digest(data)
        .iter()
        .map(|b| format!("{b:02x}"))
        .collect()
}

#[derive(Clone, Debug, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Asset {
    pub file: String,
    pub sha256: String,
    pub bytes: u64,
    /// The exact version at its official distribution.
    pub download: String,
}
#[derive(Clone, Debug, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Family {
    pub id: String,
    pub family: String,
    #[serde(default)]
    pub designer: String,
    #[serde(default)]
    pub copyright: String,
    /// The CSS generic family to fall back on; empty when a pack does not say.
    #[serde(default)]
    pub generic: String,
    /// SPDX identifier.
    pub license: String,
    pub license_file: String,
    pub license_sha256: String,
    pub page: String,
    /// Families drawn with the same letters, by script.
    #[serde(default)]
    pub kin: BTreeMap<String, Vec<String>>,
    pub files: Vec<Asset>,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub enum Status {
    VerifiedOpen,
    Commercial,
    Restricted,
    Unknown,
}
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub enum Action {
    SaveWithLicense,
    OfficialDownload,
    SourcePage,
}

/// A reviewed statement about one exact file that is not open.
#[derive(Clone, Debug, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct Ruling {
    pub id: String,
    pub sha256: String,
    /// `commercial` or `restricted`; anything else is ignored.
    pub status: Status,
    pub identifier: String,
    /// The publisher's own page, if one was verified.
    pub page: Option<String>,
}

#[derive(Clone, Debug, Default, Serialize, Deserialize)]
struct Listed {
    #[serde(default)]
    revision: String,
    families: Vec<Family>,
    #[serde(default)]
    rulings: Vec<Ruling>,
}

/// What the app may say and offer about one file.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct License {
    pub status: Status,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub identifier: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub copyright: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub evidence_id: Option<String>,
    pub actions: Vec<Action>,
}
impl License {
    pub fn unknown() -> Self {
        Self {
            status: Status::Unknown,
            identifier: None,
            copyright: None,
            evidence_id: None,
            actions: Vec::new(),
        }
    }
}

/// Hosts a reviewed link may point to. Everything else is refused, whoever listed it.
const HOSTS: [&str; 2] = ["fonts.google.com", "raw.githubusercontent.com"];
pub fn safe_link(url: &str, hosts: &[&str]) -> bool {
    let Some(rest) = url.strip_prefix("https://") else {
        return false;
    };
    let host = rest.split(['/', '?', '#']).next().unwrap_or("");
    hosts.contains(&host)
        && url.is_ascii()
        && !url
            .contains(|c: char| c.is_whitespace() || c.is_control() || "\"'<>\\^`{|}".contains(c))
}

/// The reviewed catalog, looked up by a file's SHA-256.
#[derive(Default)]
pub struct Trusted {
    pub revision: String,
    pub families: Vec<Family>,
    rulings: Vec<Ruling>,
    files: HashMap<String, (usize, usize)>,
}
impl Trusted {
    pub fn parse(data: &[u8]) -> Option<Trusted> {
        let listed: Listed = serde_json::from_slice(data).ok()?;
        let mut files = HashMap::new();
        for (f, family) in listed.families.iter().enumerate() {
            if !safe_link(&family.page, &HOSTS) || family.license.is_empty() {
                return None;
            }
            for (a, asset) in family.files.iter().enumerate() {
                if !safe_link(&asset.download, &HOSTS) || asset.sha256.len() != 64 {
                    return None;
                }
                files.insert(asset.sha256.clone(), (f, a));
            }
        }
        Some(Trusted {
            revision: listed.revision,
            families: listed.families,
            rulings: listed.rulings,
            files,
        })
    }
    pub fn find(&self, digest: &str) -> Option<(&Family, &Asset)> {
        let (f, a) = *self.files.get(digest)?;
        Some((&self.families[f], &self.families[f].files[a]))
    }
    pub fn ruling(&self, digest: &str) -> Option<&Ruling> {
        self.rulings.iter().find(|r| {
            r.sha256 == digest && matches!(r.status, Status::Commercial | Status::Restricted)
        })
    }
    pub fn license(&self, digest: &str) -> License {
        if let Some((family, _)) = self.find(digest) {
            return License {
                status: Status::VerifiedOpen,
                identifier: Some(family.license.clone()),
                copyright: Some(family.copyright.clone()).filter(|c| !c.is_empty()),
                evidence_id: Some(format!("google-fonts:{}:{}", family.id, &digest[..12])),
                actions: vec![
                    Action::SaveWithLicense,
                    Action::OfficialDownload,
                    Action::SourcePage,
                ],
            };
        }
        if let Some(ruling) = self.ruling(digest) {
            return License {
                status: ruling.status,
                identifier: Some(ruling.identifier.clone()),
                copyright: None,
                evidence_id: Some(ruling.id.clone()),
                actions: match &ruling.page {
                    Some(page) if page.starts_with("https://") => vec![Action::SourcePage],
                    _ => Vec::new(),
                },
            };
        }
        License::unknown()
    }
    /// The address an action opens, worked out from the catalog and never from the caller.
    pub fn link(&self, digest: &str, action: Action) -> Option<String> {
        if !self.license(digest).actions.contains(&action) {
            return None;
        }
        match (self.find(digest), action) {
            (Some((_, asset)), Action::OfficialDownload) => Some(asset.download.clone()),
            (Some((family, _)), Action::SourcePage) => Some(family.page.clone()),
            (None, Action::SourcePage) => self.ruling(digest)?.page.clone(),
            _ => None,
        }
    }
    pub fn kin(&self, digest: &str, script: &str) -> &[String] {
        self.find(digest)
            .and_then(|(f, _)| f.kin.get(script))
            .map_or(&[], Vec::as_slice)
    }
}

/// Text used to group the faces of one family, whatever file they came from.
pub fn key(family: &str) -> String {
    family
        .chars()
        .filter(|c| c.is_alphanumeric())
        .flat_map(char::to_lowercase)
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    fn listed(license: &str) -> Vec<u8> {
        let digest = "a".repeat(64);
        let paid = "b".repeat(64);
        format!(
            r#"{{"revision":"r","families":[{{"id":"one","family":"One","copyright":"c","license":"{license}",
            "licenseFile":"licenses/one.txt","licenseSha256":"x","page":"https://fonts.google.com/specimen/One",
            "files":[{{"file":"files/One.ttf","sha256":"{digest}","bytes":4,"download":"https://raw.githubusercontent.com/google/fonts/r/One.ttf"}}]}}],
            "rulings":[{{"id":"paid-1","sha256":"{paid}","status":"commercial","identifier":"Publisher EULA","page":"https://publisher.example/one"}}]}}"#
        )
        .into_bytes()
    }
    #[test]
    fn only_a_digest_earns_a_license() {
        let trusted = Trusted::parse(&listed("OFL-1.1")).unwrap();
        let open = trusted.license(&"a".repeat(64));
        assert_eq!(open.status, Status::VerifiedOpen);
        assert!(open.actions.contains(&Action::SaveWithLicense));
        // The same name in another file proves nothing.
        assert_eq!(trusted.license(&"c".repeat(64)), License::unknown());
        assert!(trusted.link(&"c".repeat(64), Action::SourcePage).is_none());
    }
    #[test]
    fn a_paid_face_is_never_offered_as_a_file() {
        let trusted = Trusted::parse(&listed("OFL-1.1")).unwrap();
        let paid = "b".repeat(64);
        let license = trusted.license(&paid);
        assert_eq!(license.status, Status::Commercial);
        assert_eq!(license.actions, [Action::SourcePage]);
        assert_eq!(trusted.link(&paid, Action::OfficialDownload), None);
        assert_eq!(
            trusted.link(&paid, Action::SourcePage).as_deref(),
            Some("https://publisher.example/one")
        );
    }
    #[test]
    fn links_are_https_and_official() {
        for bad in [
            "http://fonts.google.com/x",
            "https://fonts.google.com.evil.example/x",
            "https://fonts.google.com@evil.example/",
            "javascript:alert(1)",
            "https://fonts.google.com/ x",
        ] {
            assert!(!safe_link(bad, &HOSTS), "{bad}");
        }
        assert!(safe_link("https://fonts.google.com/specimen/Cairo", &HOSTS));
    }
}
