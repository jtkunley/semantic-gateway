//! Customer profile — display name and contact email only (D-07, ACC-003).

use std::fmt;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Profile {
    display_name: String,
    email: String,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ProfileError {
    BlankDisplayName,
    BlankEmail,
    InvalidEmail(String),
}

impl fmt::Display for ProfileError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            ProfileError::BlankDisplayName => f.write_str("display name must be nonblank"),
            ProfileError::BlankEmail => f.write_str("contact email must be nonblank"),
            ProfileError::InvalidEmail(value) => {
                write!(f, "contact email is not valid in-scenario: {value}")
            }
        }
    }
}

impl std::error::Error for ProfileError {}

impl Profile {
    pub fn try_new(
        display_name: impl Into<String>,
        email: impl Into<String>,
    ) -> Result<Self, ProfileError> {
        let display_name = display_name.into();
        let email = email.into();
        validate_display_name(&display_name)?;
        validate_email(&email)?;
        Ok(Self {
            display_name,
            email,
        })
    }

    pub fn display_name(&self) -> &str {
        &self.display_name
    }

    pub fn email(&self) -> &str {
        &self.email
    }

    pub fn with_display_name(&self, display_name: impl Into<String>) -> Result<Self, ProfileError> {
        Self::try_new(display_name, self.email.clone())
    }

    pub fn with_email(&self, email: impl Into<String>) -> Result<Self, ProfileError> {
        Self::try_new(self.display_name.clone(), email)
    }
}

fn validate_display_name(value: &str) -> Result<(), ProfileError> {
    if value.trim().is_empty() {
        Err(ProfileError::BlankDisplayName)
    } else {
        Ok(())
    }
}

/// Fictional-scenario email check: nonblank, one `@`, local and domain non-empty.
fn validate_email(value: &str) -> Result<(), ProfileError> {
    let trimmed = value.trim();
    if trimmed.is_empty() {
        return Err(ProfileError::BlankEmail);
    }
    let Some((local, domain)) = trimmed.split_once('@') else {
        return Err(ProfileError::InvalidEmail(trimmed.to_string()));
    };
    if local.is_empty() || domain.is_empty() || domain.contains('@') || !domain.contains('.') {
        return Err(ProfileError::InvalidEmail(trimmed.to_string()));
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn accepts_valid_profile() {
        let p = Profile::try_new("Alex", "alex@example.test").unwrap();
        assert_eq!(p.display_name(), "Alex");
        assert_eq!(p.email(), "alex@example.test");
    }

    #[test]
    fn rejects_blank_and_bad_email() {
        assert!(matches!(
            Profile::try_new("  ", "a@b.test"),
            Err(ProfileError::BlankDisplayName)
        ));
        assert!(matches!(
            Profile::try_new("Alex", "not-an-email"),
            Err(ProfileError::InvalidEmail(_))
        ));
    }
}
