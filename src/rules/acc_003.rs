//! ACC-003 — Only permitted profile fields; display name and email must be valid.

use crate::domain::{Outcome, Profile, ProfileError};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ProfileField {
    DisplayName,
    Email,
}

impl ProfileField {
    pub fn parse(name: &str) -> Option<Self> {
        match name.trim().to_ascii_lowercase().as_str() {
            "name" | "display_name" | "display-name" => Some(Self::DisplayName),
            "email" | "contact_email" | "contact-email" => Some(Self::Email),
            _ => None,
        }
    }

    pub fn as_str(self) -> &'static str {
        match self {
            Self::DisplayName => "display_name",
            Self::Email => "email",
        }
    }
}

pub fn apply_profile_field(
    profile: &Profile,
    field: ProfileField,
    value: &str,
) -> Result<Profile, Outcome> {
    let result = match field {
        ProfileField::DisplayName => profile.with_display_name(value),
        ProfileField::Email => profile.with_email(value),
    };
    result.map_err(map_profile_error)
}

fn map_profile_error(err: ProfileError) -> Outcome {
    Outcome::rejected(&["ACC-003"], err.to_string())
}
