use crossterm::event::{KeyCode, KeyEvent, KeyModifiers};
use rand::RngCore;
use std::time::{SystemTime, UNIX_EPOCH};
use uuid::{Builder, Uuid};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum UuidVersion {
    V4Random,
    V7Timestamp,
    Ulid,
    NanoId,
}

impl UuidVersion {
    pub fn name(&self) -> &'static str {
        match self {
            UuidVersion::V4Random => "UUID v4 (Random)",
            UuidVersion::V7Timestamp => "UUID v7 (Timestamp)",
            UuidVersion::Ulid => "ULID",
            UuidVersion::NanoId => "NanoID",
        }
    }

    pub fn all() -> Vec<UuidVersion> {
        vec![
            UuidVersion::V4Random,
            UuidVersion::V7Timestamp,
            UuidVersion::Ulid,
            UuidVersion::NanoId,
        ]
    }
}

#[derive(Debug, Clone)]
pub struct GeneratedId {
    pub version: UuidVersion,
    pub value: String,
    pub timestamp: Option<u64>,
}

pub struct App {
    pub version: UuidVersion,
    pub generated: Vec<GeneratedId>,
    pub selected: usize,
    pub count: usize,
    pub uppercase: bool,
    pub status_message: Option<String>,
}

impl App {
    pub fn new() -> Self {
        let mut app = Self {
            version: UuidVersion::V4Random,
            generated: Vec::new(),
            selected: 0,
            count: 1,
            uppercase: false,
            status_message: None,
        };
        app.generate();
        app
    }

    pub fn handle_key(&mut self, key: KeyEvent) -> bool {
        if key.modifiers.contains(KeyModifiers::CONTROL) && key.code == KeyCode::Char('c') {
            return true;
        }

        match key.code {
            KeyCode::Char('q') | KeyCode::Esc => return true,
            KeyCode::Char('g') | KeyCode::Enter => {
                self.generate();
            }
            KeyCode::Char('1') => self.version = UuidVersion::V4Random,
            KeyCode::Char('2') => self.version = UuidVersion::V7Timestamp,
            KeyCode::Char('3') => self.version = UuidVersion::Ulid,
            KeyCode::Char('4') => self.version = UuidVersion::NanoId,
            KeyCode::Char('u') => {
                self.uppercase = !self.uppercase;
                self.update_case();
            }
            KeyCode::Char('+') | KeyCode::Char('=') => {
                if self.count < 100 {
                    self.count += 1;
                }
            }
            KeyCode::Char('-') => {
                if self.count > 1 {
                    self.count -= 1;
                }
            }
            KeyCode::Char('c') => {
                self.generated.clear();
                self.status_message = Some("Cleared all".to_string());
            }
            KeyCode::Char('j') | KeyCode::Down => {
                if self.selected < self.generated.len().saturating_sub(1) {
                    self.selected += 1;
                }
            }
            KeyCode::Char('k') | KeyCode::Up => {
                self.selected = self.selected.saturating_sub(1);
            }
            KeyCode::Char('y') => {
                if let Some(id) = self.generated.get(self.selected) {
                    self.status_message = Some(format!("Copied: {}", id.value));
                }
            }
            _ => {}
        }
        false
    }

    fn generate(&mut self) {
        for _ in 0..self.count {
            let id = self.generate_one();
            self.generated.push(id);
        }
        self.status_message = Some(format!("Generated {} {}", self.count, self.version.name()));

        // Keep last 1000
        if self.generated.len() > 1000 {
            self.generated.drain(0..self.generated.len() - 1000);
        }
    }

    fn generate_one(&self) -> GeneratedId {
        let now = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .unwrap()
            .as_millis() as u64;

        let (value, timestamp) = match self.version {
            UuidVersion::V4Random => (generate_uuid_v4(), None),
            UuidVersion::V7Timestamp => (generate_uuid_v7(now), Some(now)),
            UuidVersion::Ulid => (generate_ulid(now), Some(now)),
            UuidVersion::NanoId => (generate_nanoid(), None),
        };

        let value = with_case(self.version, value, self.uppercase);

        GeneratedId {
            version: self.version,
            value,
            timestamp,
        }
    }

    fn update_case(&mut self) {
        for id in &mut self.generated {
            id.value = with_case(id.version, std::mem::take(&mut id.value), self.uppercase);
        }
    }

    pub fn status_text(&self) -> String {
        if let Some(ref msg) = self.status_message {
            return msg.clone();
        }
        format!(
            "1-4:type g:generate +/-:count({}) u:case y:copy c:clear q:quit",
            self.count
        )
    }
}

impl Default for App {
    fn default() -> Self {
        Self::new()
    }
}

/// Upper and lower case letters are different characters in a NanoID, so it is never changed.
fn with_case(version: UuidVersion, value: String, uppercase: bool) -> String {
    match version {
        UuidVersion::NanoId => value,
        _ if uppercase => value.to_uppercase(),
        UuidVersion::Ulid => value,
        _ => value.to_lowercase(),
    }
}

fn random_bytes<const N: usize>() -> [u8; N] {
    let mut bytes = [0; N];
    rand::thread_rng().fill_bytes(&mut bytes);
    bytes
}

fn generate_uuid_v4() -> String {
    Uuid::new_v4().to_string()
}

fn generate_uuid_v7(timestamp_ms: u64) -> String {
    Builder::from_unix_timestamp_millis(timestamp_ms, &random_bytes())
        .into_uuid()
        .to_string()
}

fn generate_ulid(timestamp_ms: u64) -> String {
    const ALPHABET: &[u8] = b"0123456789ABCDEFGHJKMNPQRSTVWXYZ";

    let mut result = String::with_capacity(26);

    // Encode timestamp (first 10 characters)
    let mut ts = timestamp_ms;
    let mut ts_chars = vec![0u8; 10];
    for i in (0..10).rev() {
        ts_chars[i] = ALPHABET[(ts & 0x1F) as usize];
        ts >>= 5;
    }
    for c in ts_chars {
        result.push(c as char);
    }

    // Encode random (last 16 characters)
    let random: [u8; 16] = random_bytes();
    for byte in random {
        result.push(ALPHABET[(byte & 0x1F) as usize] as char);
    }

    result
}

fn generate_nanoid() -> String {
    const ALPHABET: &[u8] = b"0123456789ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz_-";

    let bytes: [u8; 21] = random_bytes();
    bytes
        .iter()
        .map(|b| ALPHABET[(b & 0x3F) as usize] as char)
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    fn app(version: UuidVersion) -> App {
        let mut app = App::new();
        app.generated.clear();
        app.version = version;
        app.count = 100;
        app.generate();
        app
    }

    #[test]
    fn uuids_are_valid() {
        for (version, number) in [(UuidVersion::V4Random, 4), (UuidVersion::V7Timestamp, 7)] {
            for id in app(version).generated {
                let uuid = Uuid::parse_str(&id.value).expect(&id.value);
                assert_eq!(id.value.len(), 36);
                assert_eq!(uuid.get_version_num(), number);
                assert_eq!(uuid.get_variant(), uuid::Variant::RFC4122);
            }
        }
    }

    #[test]
    fn ulids_and_nanoids_have_their_full_length() {
        for (version, length) in [(UuidVersion::Ulid, 26), (UuidVersion::NanoId, 21)] {
            for id in app(version).generated {
                assert_eq!(id.value.len(), length);
            }
        }
    }

    #[test]
    fn changing_case_keeps_nanoids_intact() {
        let mut app = app(UuidVersion::NanoId);
        let before: Vec<String> = app.generated.iter().map(|id| id.value.clone()).collect();
        for _ in 0..2 {
            app.handle_key(KeyEvent::from(KeyCode::Char('u')));
        }
        let after: Vec<String> = app.generated.iter().map(|id| id.value.clone()).collect();
        assert_eq!(before, after);
    }
}
