//! The application never scans directories or opens model files at runtime.
use crate::{package::*, *};
use std::sync::LazyLock;

#[derive(Serialize)]
pub struct Entry {
    #[serde(flatten)]
    pub descriptor: Descriptor,
    pub live: Option<Profile>,
    #[serde(skip)]
    pub(crate) modules: &'static [&'static str],
    /// The reviewed 192-pixel portrait, embedded with the sources.
    #[serde(skip)]
    pub preview: &'static [u8],
}

impl Entry {
    fn new(
        descriptor: &str,
        profile: Option<&str>,
        modules: &'static [&'static str],
        preview: &'static [u8],
    ) -> Self {
        Self {
            descriptor: serde_json::from_str(descriptor).expect("build checked descriptor"),
            live: profile.map(|s| serde_json::from_str(s).expect("build checked profile")),
            modules,
            preview,
        }
    }

    /// Every term must match some display field, ignoring case.
    pub fn matches<S: AsRef<str>>(&self, terms: &[S]) -> bool {
        let d = &self.descriptor;
        let fields: Vec<String> = [&d.id, &d.name, &d.role, &d.description]
            .into_iter()
            .chain(&d.collection)
            .chain(&d.era)
            .chain(&d.tags)
            .chain(&d.styles)
            .chain(d.controls.keys())
            .map(|s| s.to_lowercase())
            .collect();
        terms.iter().all(|term| {
            let term = term.as_ref().to_lowercase();
            fields.iter().any(|f| f.contains(&term))
        })
    }
}

macro_rules! resource {
    ($path:literal) => {
        include_str!(concat!(env!("CARGO_MANIFEST_DIR"), "/", $path))
    };
}
macro_rules! image {
    ($path:literal) => {
        include_bytes!(concat!(env!("CARGO_MANIFEST_DIR"), "/", $path))
    };
}

// CAST is the explicitly curated public gallery, independent of picker order.
include!(concat!(env!("OUT_DIR"), "/index.rs"));

pub fn catalog() -> &'static [Entry] {
    &INDEX
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize)]
pub struct Actor(&'static str);

impl Default for Actor {
    fn default() -> Self {
        Self::Companion
    }
}
impl<'de> Deserialize<'de> for Actor {
    fn deserialize<D: serde::Deserializer<'de>>(
        deserializer: D,
    ) -> std::result::Result<Self, D::Error> {
        Self::parse(&String::deserialize(deserializer)?).map_err(serde::de::Error::custom)
    }
}

impl Actor {
    // Source compatibility for v1 clients. Registration is entirely data-driven.
    #[allow(non_upper_case_globals)]
    pub const Companion: Self = Self("companion");
    #[allow(non_upper_case_globals)]
    pub const Concierge: Self = Self("concierge");
    #[allow(non_upper_case_globals)]
    pub const Machine: Self = Self("machine");
    #[allow(non_upper_case_globals)]
    pub const Krampus: Self = Self("krampus");

    pub fn id(self) -> &'static str {
        self.0
    }

    pub fn parse(id: &str) -> Result<Self> {
        catalog()
            .iter()
            .find(|e| e.descriptor.id == id)
            .map(|e| Self(&e.descriptor.id))
            .ok_or_else(|| anyhow::anyhow!("unknown actor {id}"))
    }

    pub fn entry(self) -> &'static Entry {
        catalog()
            .iter()
            .find(|e| e.descriptor.id == self.id())
            .expect("approved actor")
    }

    pub fn require_asset(self, asset: u8) -> Result<()> {
        ensure!(
            asset == self.entry().descriptor.asset,
            "missing asset {} revision {asset}",
            self.id()
        );
        Ok(())
    }

    pub fn profile(self) -> Result<&'static Profile> {
        self.entry()
            .live
            .as_ref()
            .ok_or_else(|| anyhow::anyhow!("{} is illustration-only", self.id()))
    }
}
