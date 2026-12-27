use crossterm::event::{KeyCode, KeyEvent, KeyModifiers};
use md5::{Digest, Md5};
use sha1::Sha1;
use sha2::{Sha256, Sha512};

pub struct App {
    pub input: String,
    pub hashes: Vec<(String, String)>,
    pub selected: usize,
    pub status_message: Option<String>,
}

impl App {
    pub fn new() -> Self {
        let mut app = Self {
            input: String::new(),
            hashes: Vec::new(),
            selected: 0,
            status_message: None,
        };
        app.calculate_hashes();
        app
    }

    pub fn handle_key(&mut self, key: KeyEvent) -> bool {
        if key.modifiers.contains(KeyModifiers::CONTROL) && key.code == KeyCode::Char('c') {
            return true;
        }

        match key.code {
            KeyCode::Esc => return true,
            KeyCode::Backspace => {
                self.input.pop();
                self.calculate_hashes();
            }
            KeyCode::Char('y') if key.modifiers.contains(KeyModifiers::CONTROL) => {
                if let Some((name, hash)) = self.hashes.get(self.selected) {
                    self.status_message = Some(format!("Copied {} hash", name));
                }
            }
            KeyCode::Char('j') | KeyCode::Down => {
                if self.selected < self.hashes.len().saturating_sub(1) {
                    self.selected += 1;
                }
            }
            KeyCode::Char('k') | KeyCode::Up => {
                self.selected = self.selected.saturating_sub(1);
            }
            KeyCode::Char(c) => {
                self.input.push(c);
                self.calculate_hashes();
            }
            KeyCode::Enter => {
                self.input.push('\n');
                self.calculate_hashes();
            }
            _ => {}
        }
        false
    }

    fn calculate_hashes(&mut self) {
        self.hashes.clear();

        if self.input.is_empty() {
            return;
        }

        let input = self.input.as_bytes();
        self.hashes = vec![
            ("MD5".to_string(), hex(Md5::digest(input))),
            ("SHA-1".to_string(), hex(Sha1::digest(input))),
            ("SHA-256".to_string(), hex(Sha256::digest(input))),
            ("SHA-512".to_string(), hex(Sha512::digest(input))),
            (
                "CRC32".to_string(),
                format!("{:08x}", crc32fast::hash(input)),
            ),
        ];
    }

    pub fn status_text(&self) -> String {
        if let Some(ref msg) = self.status_message {
            return msg.clone();
        }
        "Type text to hash | j/k:select Ctrl+Y:copy Esc:quit".to_string()
    }
}

impl Default for App {
    fn default() -> Self {
        Self::new()
    }
}

fn hex(bytes: impl AsRef<[u8]>) -> String {
    bytes.as_ref().iter().map(|b| format!("{b:02x}")).collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn hashes_match_published_values() {
        let mut app = App::new();
        for c in "abc".chars() {
            app.handle_key(KeyEvent::from(KeyCode::Char(c)));
        }

        let expected = [
            ("MD5", "900150983cd24fb0d6963f7d28e17f72"),
            ("SHA-1", "a9993e364706816aba3e25717850c26c9cd0d89d"),
            (
                "SHA-256",
                "ba7816bf8f01cfea414140de5dae2223b00361a396177a9cb410ff61f20015ad",
            ),
            (
                "SHA-512",
                "ddaf35a193617abacc417349ae20413112e6fa4e89a97ea20a9eeee64b55d39a\
                 2192992a274fc1a836ba3c23a3feebbd454d4423643ce80e2a9ac94fa54ca49f",
            ),
            ("CRC32", "352441c2"),
        ];
        let actual: Vec<(&str, &str)> = app
            .hashes
            .iter()
            .map(|(name, hash)| (name.as_str(), hash.as_str()))
            .collect();
        assert_eq!(actual, expected);
    }
}
