use crossterm::event::{KeyCode, KeyEvent, KeyModifiers};
use rand::Rng;

const LOWERCASE: &str = "abcdefghijklmnopqrstuvwxyz";
const UPPERCASE: &str = "ABCDEFGHIJKLMNOPQRSTUVWXYZ";
const DIGITS: &str = "0123456789";
const SYMBOLS: &str = "!@#$%^&*()_+-=[]{}|;:,.<>?";
const AMBIGUOUS: &str = "l1I0O";

const MEMORABLE_WORDS: &[&str] = &[
    "apple", "banana", "cherry", "dragon", "eagle", "falcon", "galaxy", "harbor", "island",
    "jungle", "koala", "lemon", "mango", "nebula", "ocean", "phoenix", "quartz", "river",
    "sunset", "tiger", "ultra", "violet", "winter", "xenon", "yellow", "zenith",
];

const PASSPHRASE_WORDS: &[&str] = &[
    "correct", "horse", "battery", "staple", "random", "coffee", "mountain", "river",
    "sunset", "ocean", "forest", "thunder", "crystal", "diamond", "silver", "golden",
    "ancient", "modern", "digital", "analog", "cosmic", "stellar", "lunar", "solar",
];
const MEMORABLE_NUMBERS: std::ops::Range<u32> = 10..999;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum PasswordType {
    Random,
    Memorable,
    Pin,
    Passphrase,
}

pub struct App {
    pub password: String,
    pub history: Vec<String>,
    pub length: usize,
    pub password_type: PasswordType,
    pub include_uppercase: bool,
    pub include_lowercase: bool,
    pub include_digits: bool,
    pub include_symbols: bool,
    pub exclude_ambiguous: bool,
    pub word_count: usize,
    pub word_separator: String,
    pub strength: PasswordStrength,
    pub status_message: Option<String>,
    pub selected_option: usize,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum PasswordStrength {
    VeryWeak,
    Weak,
    Medium,
    Strong,
    VeryStrong,
}

impl PasswordStrength {
    pub fn label(&self) -> &'static str {
        match self {
            PasswordStrength::VeryWeak => "Very Weak",
            PasswordStrength::Weak => "Weak",
            PasswordStrength::Medium => "Medium",
            PasswordStrength::Strong => "Strong",
            PasswordStrength::VeryStrong => "Very Strong",
        }
    }

    pub fn score(&self) -> usize {
        match self {
            PasswordStrength::VeryWeak => 1,
            PasswordStrength::Weak => 2,
            PasswordStrength::Medium => 3,
            PasswordStrength::Strong => 4,
            PasswordStrength::VeryStrong => 5,
        }
    }
}

impl App {
    pub fn new() -> Self {
        Self {
            password: String::new(),
            history: Vec::new(),
            length: 16,
            password_type: PasswordType::Random,
            include_uppercase: true,
            include_lowercase: true,
            include_digits: true,
            include_symbols: true,
            exclude_ambiguous: true,
            word_count: 4,
            word_separator: "-".to_string(),
            strength: PasswordStrength::VeryWeak,
            status_message: None,
            selected_option: 0,
        }
    }

    pub fn generate(&mut self) {
        self.password = match self.password_type {
            PasswordType::Random => self.generate_random(),
            PasswordType::Memorable => self.generate_memorable(),
            PasswordType::Pin => self.generate_pin(),
            PasswordType::Passphrase => self.generate_passphrase(),
        };

        self.strength = self.calculate_strength();

        if self.history.len() >= 10 {
            self.history.remove(0);
        }
        self.history.push(self.password.clone());
    }

    /// The characters that a random password can contain.
    fn charset(&self) -> Vec<char> {
        [
            (self.include_lowercase, LOWERCASE),
            (self.include_uppercase, UPPERCASE),
            (self.include_digits, DIGITS),
            (self.include_symbols, SYMBOLS),
        ]
        .iter()
        .filter(|(included, _)| *included)
        .flat_map(|(_, chars)| chars.chars())
        .filter(|c| !self.exclude_ambiguous || !AMBIGUOUS.contains(*c))
        .collect()
    }

    fn generate_random(&self) -> String {
        let charset = self.charset();
        if charset.is_empty() {
            return "Enable at least one character type".to_string();
        }

        let mut rng = rand::thread_rng();

        (0..self.length)
            .map(|_| charset[rng.gen_range(0..charset.len())])
            .collect()
    }

    fn generate_memorable(&self) -> String {
        // Generate pattern like: Word123!
        let mut rng = rand::thread_rng();
        let word = MEMORABLE_WORDS[rng.gen_range(0..MEMORABLE_WORDS.len())];
        let mut result: String = word.chars().next().unwrap().to_uppercase().collect();
        result.push_str(&word[1..]);

        let num: u32 = rng.gen_range(MEMORABLE_NUMBERS);
        result.push_str(&num.to_string());

        let symbols: Vec<char> = SYMBOLS.chars().collect();
        result.push(symbols[rng.gen_range(0..symbols.len())]);

        result
    }

    fn generate_pin(&self) -> String {
        let mut rng = rand::thread_rng();
        (0..self.length)
            .map(|_| char::from_digit(rng.gen_range(0..10), 10).unwrap())
            .collect()
    }

    fn generate_passphrase(&self) -> String {
        let mut rng = rand::thread_rng();
        let selected: Vec<&str> = (0..self.word_count)
            .map(|_| PASSPHRASE_WORDS[rng.gen_range(0..PASSPHRASE_WORDS.len())])
            .collect();

        selected.join(&self.word_separator)
    }

    /// How many bits of randomness went into the password.
    ///
    /// This depends on the number of possible passwords, not on how the result looks: a phrase
    /// of four words from a list of 24 is long, but there are only 24^4 of them.
    fn entropy_bits(&self) -> f64 {
        let bits = |choices: usize| (choices.max(1) as f64).log2();
        match self.password_type {
            PasswordType::Random => self.length as f64 * bits(self.charset().len()),
            PasswordType::Pin => self.length as f64 * bits(10),
            PasswordType::Memorable => {
                bits(MEMORABLE_WORDS.len()) + bits(MEMORABLE_NUMBERS.len()) + bits(SYMBOLS.len())
            }
            PasswordType::Passphrase => self.word_count as f64 * bits(PASSPHRASE_WORDS.len()),
        }
    }

    fn calculate_strength(&self) -> PasswordStrength {
        match self.entropy_bits() {
            bits if bits < 28.0 => PasswordStrength::VeryWeak,
            bits if bits < 45.0 => PasswordStrength::Weak,
            bits if bits < 60.0 => PasswordStrength::Medium,
            bits if bits < 80.0 => PasswordStrength::Strong,
            _ => PasswordStrength::VeryStrong,
        }
    }

    pub fn handle_key(&mut self, key: KeyEvent) -> bool {
        if key.modifiers.contains(KeyModifiers::CONTROL) && key.code == KeyCode::Char('c') {
            return true;
        }

        match key.code {
            KeyCode::Char('q') => return true,
            KeyCode::Char('g') | KeyCode::Enter => {
                self.generate();
            }
            KeyCode::Char('c') => {
                self.status_message = Some("Copying is not available yet".to_string());
            }
            KeyCode::Char('t') => {
                self.cycle_type();
            }
            KeyCode::Char('+') | KeyCode::Char('=') => {
                if self.length < 64 {
                    self.length += 1;
                    self.generate();
                }
            }
            KeyCode::Char('-') => {
                if self.length > 4 {
                    self.length -= 1;
                    self.generate();
                }
            }
            KeyCode::Char('u') => {
                self.include_uppercase = !self.include_uppercase;
                self.generate();
            }
            KeyCode::Char('l') => {
                self.include_lowercase = !self.include_lowercase;
                self.generate();
            }
            KeyCode::Char('d') => {
                self.include_digits = !self.include_digits;
                self.generate();
            }
            KeyCode::Char('s') => {
                self.include_symbols = !self.include_symbols;
                self.generate();
            }
            KeyCode::Char('a') => {
                self.exclude_ambiguous = !self.exclude_ambiguous;
                self.generate();
            }
            KeyCode::Char('j') | KeyCode::Down => {
                if self.selected_option < 6 {
                    self.selected_option += 1;
                }
            }
            KeyCode::Char('k') | KeyCode::Up => {
                self.selected_option = self.selected_option.saturating_sub(1);
            }
            _ => {}
        }
        false
    }

    fn cycle_type(&mut self) {
        self.password_type = match self.password_type {
            PasswordType::Random => PasswordType::Memorable,
            PasswordType::Memorable => PasswordType::Pin,
            PasswordType::Pin => PasswordType::Passphrase,
            PasswordType::Passphrase => PasswordType::Random,
        };
        self.generate();
    }

    pub fn status_text(&self) -> String {
        if let Some(ref msg) = self.status_message {
            return msg.clone();
        }

        "g:generate c:copy t:type +/-:length u/l/d/s:toggle options".to_string()
    }
}

impl Default for App {
    fn default() -> Self {
        Self::new()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn strength(password_type: PasswordType, length: usize) -> PasswordStrength {
        let mut app = App::new();
        app.password_type = password_type;
        app.length = length;
        app.generate();
        app.strength
    }

    #[test]
    fn strength_reflects_the_number_of_possible_passwords() {
        use PasswordStrength::*;
        assert_eq!(strength(PasswordType::Random, 16), VeryStrong);
        assert_eq!(strength(PasswordType::Random, 8), Medium);
        assert_eq!(strength(PasswordType::Pin, 4), VeryWeak);
        assert_eq!(strength(PasswordType::Memorable, 16), VeryWeak);
        assert_eq!(strength(PasswordType::Passphrase, 16), VeryWeak);
    }

    #[test]
    fn random_passwords_use_the_enabled_characters_only() {
        let mut app = App::new();
        app.include_symbols = false;
        app.include_uppercase = false;
        app.length = 64;
        app.generate();
        assert_eq!(app.password.len(), 64);
        assert!(app
            .password
            .chars()
            .all(|c| (c.is_ascii_lowercase() || c.is_ascii_digit()) && !AMBIGUOUS.contains(c)));
    }
}
