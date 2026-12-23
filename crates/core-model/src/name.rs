use std::fmt;

/// A name of a scope, a token, or a credential: 1 to 64 letters, digits, `.`, `_`, or `-`. A
/// scope's name stands before the `/` of a device identifier, so it holds no `/`. Only
/// [`Name::new`] makes one, so a name of this type keeps the rule.
#[derive(Clone, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct Name(String);

impl Name {
    /// The name `text`, or [`InvalidName`] where it breaks the rule.
    ///
    /// # Errors
    ///
    /// Refuses a text that is empty, longer than 64 characters, or holds a character other than a
    /// letter, a digit, `.`, `_`, or `-`.
    pub fn new(text: &str) -> Result<Self, InvalidName> {
        if is_valid_name(text) {
            Ok(Self(text.to_owned()))
        } else {
            Err(InvalidName)
        }
    }

    /// The name as text.
    #[must_use]
    pub fn as_str(&self) -> &str {
        &self.0
    }
}

fn is_valid_name(text: &str) -> bool {
    (1..=64).contains(&text.len())
        && text
            .bytes()
            .all(|b| b.is_ascii_alphanumeric() || matches!(b, b'.' | b'_' | b'-'))
}

impl fmt::Display for Name {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(&self.0)
    }
}

impl AsRef<str> for Name {
    fn as_ref(&self) -> &str {
        &self.0
    }
}

impl PartialEq<str> for Name {
    fn eq(&self, other: &str) -> bool {
        self.0 == other
    }
}

impl PartialEq<&str> for Name {
    fn eq(&self, other: &&str) -> bool {
        self.0 == *other
    }
}

impl PartialEq<String> for Name {
    fn eq(&self, other: &String) -> bool {
        &self.0 == other
    }
}

impl From<Name> for String {
    fn from(name: Name) -> Self {
        name.0
    }
}

/// Why a text is no [`Name`]. Its `Display` is the rule, after the words that say whose name it
/// is: "a scope's name {rule}".
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct InvalidName;

impl fmt::Display for InvalidName {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("must be 1 to 64 letters, digits, '.', '_', or '-'")
    }
}

impl std::error::Error for InvalidName {}

#[cfg(test)]
mod tests {
    use super::*;

    // Verifies: API-rest-on-axum-with-tokens
    #[test]
    fn a_name_is_letters_digits_and_three_marks() {
        let longest = "a".repeat(64);
        for text in ["ci-reader_1.x", "lab", longest.as_str()] {
            assert_eq!(Name::new(text).unwrap(), text);
        }
        let too_long = "a".repeat(65);
        for text in ["", "a b", "a/b", "\u{1}", "ä", too_long.as_str()] {
            assert_eq!(Name::new(text), Err(InvalidName), "{text:?}");
        }
    }
}
