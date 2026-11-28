use std::collections::BTreeSet;
use std::fs::{self, OpenOptions};
use std::io::{self, Read, Write};
use std::path::{Path, PathBuf};

use serde::{Deserialize, Serialize};

pub(super) const MAX_CONFIG_BYTES: u64 = 65_536;
pub(super) const MAX_MAPPINGS: usize = 128;

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub(super) struct UserConfig {
    #[serde(default = "default_version")]
    pub version: u32,
    #[serde(default)]
    pub mappings: Vec<Mapping>,
    #[serde(default)]
    pub history: HistoryConfig,
    #[serde(default)]
    pub formatter: DisplayNameConfig,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub(super) struct Mapping {
    pub channel: u8,
    pub cc: u8,
    pub module: String,
    pub parameter: String,
    pub value: Conversion,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub(super) enum Conversion {
    Float {
        min: f32,
        max: f32,
    },
    Int {
        min: i64,
        max: i64,
    },
    Bool {
        #[serde(default = "default_threshold")]
        threshold: u8,
    },
    Choice {
        values: Vec<ChoiceValue>,
    },
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub(super) enum ChoiceValue {
    Float(f32),
    Bool(bool),
    Int(i64),
    String(String),
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(default, deny_unknown_fields)]
pub(super) struct HistoryConfig {
    pub capacity: usize,
    pub file: Option<PathBuf>,
}

impl Default for HistoryConfig {
    fn default() -> Self {
        Self {
            capacity: 1000,
            file: None,
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(default, deny_unknown_fields)]
pub(super) struct DisplayNameConfig {
    pub acronyms: std::collections::BTreeMap<String, String>,
    pub separators: Vec<char>,
}

impl Default for DisplayNameConfig {
    fn default() -> Self {
        Self {
            acronyms: Default::default(),
            separators: vec!['_', '-'],
        }
    }
}

fn default_version() -> u32 {
    1
}
fn default_threshold() -> u8 {
    64
}

impl Default for UserConfig {
    fn default() -> Self {
        Self {
            version: 1,
            mappings: Vec::new(),
            history: HistoryConfig::default(),
            formatter: DisplayNameConfig::default(),
        }
    }
}

impl UserConfig {
    pub fn load(path: &Path) -> Result<Self, Box<dyn std::error::Error>> {
        let mut bytes = Vec::new();
        std::fs::File::open(path)?
            .take(MAX_CONFIG_BYTES + 1)
            .read_to_end(&mut bytes)?;
        if bytes.len() as u64 > MAX_CONFIG_BYTES {
            return Err(format!("configuration exceeds {MAX_CONFIG_BYTES} bytes").into());
        }
        let text = String::from_utf8(bytes)?;
        let mut config: Self = ron::from_str(&text)?;
        config.validate()?;
        if let Some(history) = config.history.file.take() {
            config.history.file = Some(if history.is_absolute() {
                history
            } else {
                std::env::current_dir()?.join(
                    path.parent()
                        .unwrap_or_else(|| Path::new("."))
                        .join(history),
                )
            });
        }
        Ok(config)
    }

    pub fn validate(&self) -> Result<(), Box<dyn std::error::Error>> {
        if self.version != 1 {
            return Err(format!("unsupported config version {}", self.version).into());
        }
        if self.mappings.len() > MAX_MAPPINGS {
            return Err(format!("at most {MAX_MAPPINGS} mappings are allowed").into());
        }
        if !(1..=1000).contains(&self.history.capacity) {
            return Err("history capacity must be in 1..=1000".into());
        }
        let mut selectors = BTreeSet::new();
        for mapping in &self.mappings {
            if !(1..=16).contains(&mapping.channel) || mapping.cc > 127 {
                return Err("mapping channel must be 1..=16 and CC must be 0..=127".into());
            }
            if mapping.module.is_empty()
                || mapping.module.len() > 256
                || mapping.module.chars().any(char::is_whitespace)
                || mapping.parameter.is_empty()
                || mapping.parameter.len() > 256
                || mapping.parameter.chars().any(char::is_whitespace)
            {
                return Err("mapping module/parameter names must be nonempty whitespace-free tokens of at most 256 UTF-8 bytes".into());
            }
            if !selectors.insert((mapping.channel, mapping.cc)) {
                return Err("duplicate channel/CC selector".into());
            }
            match &mapping.value {
                Conversion::Float { min, max } if !min.is_finite() || !max.is_finite() || min > max => return Err("Float endpoints must be finite f32 values and min <= max".into()),
                Conversion::Int { min, max } if min > max => return Err("Int endpoints must satisfy min <= max".into()),
                Conversion::Bool { threshold } if !(1..=127).contains(threshold) => return Err("Bool threshold must be 1..=127".into()),
                Conversion::Choice { values } if values.is_empty() || values.len() > 128 => return Err("Choice requires 1..=128 values".into()),
                Conversion::Choice { values } if values.windows(2).any(|pair| std::mem::discriminant(&pair[0]) != std::mem::discriminant(&pair[1])) => return Err("Choice values must have one homogeneous type".into()),
                Conversion::Choice { values } if values.iter().any(|value| matches!(value, ChoiceValue::Float(v) if !v.is_finite()) || matches!(value, ChoiceValue::String(v) if v.len() > 256 || v.chars().any(char::is_control))) => return Err("Choice floats must be finite and strings must be <=256 bytes without control characters".into()),
                _ => {}
            }
        }
        if self.formatter.acronyms.len() > 128 {
            return Err("at most 128 formatter overrides are allowed".into());
        }
        for (key, value) in &self.formatter.acronyms {
            if key.is_empty()
                || key.len() > 32
                || !key
                    .bytes()
                    .all(|b| b.is_ascii_lowercase() || b.is_ascii_digit())
                || value.trim() != value
                || value.is_empty()
                || value.len() > 64
                || value.chars().any(char::is_control)
            {
                return Err("formatter overrides require lowercase ASCII keys (1..=32) and trimmed nonempty values (<=64 bytes, no controls)".into());
            }
        }
        if self.formatter.separators.is_empty()
            || self.formatter.separators.len() > 8
            || self
                .formatter
                .separators
                .iter()
                .any(|c| !c.is_ascii_punctuation())
            || self
                .formatter
                .separators
                .iter()
                .collect::<BTreeSet<_>>()
                .len()
                != self.formatter.separators.len()
        {
            return Err(
                "formatter separators must be 1..=8 unique ASCII punctuation characters".into(),
            );
        }
        if let Some(file) = &self.history.file {
            let value = file.to_str().ok_or("history path must be valid UTF-8")?;
            if value.is_empty() || value.len() > 4096 {
                return Err("history path must contain 1..=4096 UTF-8 bytes".into());
            }
        }
        Ok(())
    }

    pub fn write_atomic(&self, path: &Path) -> Result<(), Box<dyn std::error::Error>> {
        self.validate()?;
        let text = ron::ser::to_string_pretty(self, ron::ser::PrettyConfig::new())?;
        if text.len() as u64 > MAX_CONFIG_BYTES {
            return Err("serialized configuration exceeds 65536 bytes".into());
        }
        let parent = path.parent().unwrap_or_else(|| Path::new("."));
        let name = path
            .file_name()
            .ok_or("configuration path has no filename")?
            .to_string_lossy();
        let mut last_error = None;
        for attempt in 0..8 {
            let temp = parent.join(format!(".{name}.{}.{}.tmp", std::process::id(), attempt));
            match OpenOptions::new().write(true).create_new(true).open(&temp) {
                Ok(mut file) => {
                    let result = (|| -> io::Result<()> {
                        file.write_all(text.as_bytes())?;
                        file.flush()?;
                        file.sync_all()?;
                        fs::rename(&temp, path)?;
                        if let Ok(dir) = OpenOptions::new().read(true).open(parent) {
                            let _ = dir.sync_all();
                        }
                        Ok(())
                    })();
                    if let Err(error) = result {
                        let _ = fs::remove_file(&temp);
                        return Err(error.into());
                    }
                    return Ok(());
                }
                Err(error) if error.kind() == io::ErrorKind::AlreadyExists => {
                    last_error = Some(error)
                }
                Err(error) => return Err(error.into()),
            }
        }
        Err(last_error
            .unwrap_or_else(|| io::Error::other("could not allocate atomic config temporary"))
            .into())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn validates_config_bounds_and_selector_uniqueness() {
        let mut config = UserConfig::default();
        config.mappings.push(Mapping {
            channel: 1,
            cc: 0,
            module: "tm_main".into(),
            parameter: "inversion_probability".into(),
            value: Conversion::Float { min: 0.0, max: 1.0 },
        });
        assert!(config.validate().is_ok());
        config.mappings.push(config.mappings[0].clone());
        assert!(config.validate().is_err());
    }

    #[test]
    fn atomic_write_round_trips_and_preserves_old_file_when_parent_missing() {
        let root = std::env::temp_dir().join(format!("rack-live-config-{}", std::process::id()));
        let _ = fs::remove_dir_all(&root);
        fs::create_dir(&root).unwrap();
        let path = root.join("user.ron");
        let config = UserConfig::default();
        config.write_atomic(&path).unwrap();
        assert!(UserConfig::load(&path).is_ok());
        let before = fs::read(&path).unwrap();
        assert!(
            config
                .write_atomic(&root.join("missing/config.ron"))
                .is_err()
        );
        assert_eq!(fs::read(&path).unwrap(), before);
        let blocked = root.join("blocked");
        fs::create_dir(&blocked).unwrap();
        fs::write(blocked.join("marker"), b"preserve").unwrap();
        assert!(config.write_atomic(&blocked).is_err());
        assert_eq!(fs::read(blocked.join("marker")).unwrap(), b"preserve");
        fs::remove_dir_all(root).unwrap();
    }

    #[test]
    fn atomic_temp_allocation_failure_preserves_existing_destination_bytes() {
        let root =
            std::env::temp_dir().join(format!("rack-live-config-collision-{}", std::process::id()));
        let _ = fs::remove_dir_all(&root);
        fs::create_dir(&root).unwrap();
        let path = root.join("existing.ron");
        let original = b"existing destination bytes stay intact\n";
        fs::write(&path, original).unwrap();
        let mut blockers = Vec::new();
        for attempt in 0..8 {
            let blocker = root.join(format!(
                ".existing.ron.{}.{}.tmp",
                std::process::id(),
                attempt
            ));
            fs::write(&blocker, format!("temporary collision {attempt}\n")).unwrap();
            blockers.push((
                blocker,
                format!("temporary collision {attempt}\n").into_bytes(),
            ));
        }

        assert!(UserConfig::default().write_atomic(&path).is_err());
        assert_eq!(fs::read(&path).unwrap(), original);
        for (blocker, bytes) in &blockers {
            assert_eq!(fs::read(blocker).unwrap(), *bytes);
        }
        for (blocker, _) in blockers {
            fs::remove_file(blocker).unwrap();
        }
        fs::remove_dir_all(root).unwrap();
    }

    #[test]
    fn config_defaults_unknown_fields_versions_and_relative_history_are_explicit() {
        let root =
            std::env::temp_dir().join(format!("rack-live-config-load-{}", std::process::id()));
        let _ = fs::remove_dir_all(&root);
        fs::create_dir(&root).unwrap();
        let path = root.join("user.ron");
        fs::write(&path, "(history:(capacity:3,file:Some(\"history.txt\")),formatter:(acronyms:{},separators:['_','-']))").unwrap();
        let config = UserConfig::load(&path).unwrap();
        assert_eq!(config.version, 1);
        assert_eq!(config.history.capacity, 3);
        assert_eq!(config.history.file.unwrap(), root.join("history.txt"));
        fs::write(&path, "(version:2)").unwrap();
        assert!(UserConfig::load(&path).is_err());
        fs::write(&path, "(version:1,unknown:true)").unwrap();
        assert!(UserConfig::load(&path).is_err());
        fs::write(&path, "(mappings:[(channel:1,cc:0,module:\"tm_main\",parameter:\"p\",value:Float(min:0.0,max:1e100))])").unwrap();
        assert!(UserConfig::load(&path).is_err());
        fs::remove_dir_all(root).unwrap();
    }

    #[test]
    fn shipped_controller_example_is_valid_and_contains_the_documented_selectors() {
        let path = Path::new(env!("CARGO_MANIFEST_DIR")).join("resources/rack-live-controller.ron");
        let config = UserConfig::load(&path).unwrap();
        assert_eq!(config.mappings.len(), 2);
        assert!(
            config.mappings.iter().any(|mapping| mapping.channel == 1
                && mapping.cc == 0
                && mapping.module == "tm_main")
        );
        assert_eq!(config.history.capacity, 1000);
        assert_eq!(config.formatter.separators, vec!['_', '-']);
    }
}
