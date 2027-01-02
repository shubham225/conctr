//! Values shared by every domain service.

/// Who created and last changed a record. Times are Unix seconds.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Audit {
    pub created_by: Option<String>,
    pub created_on: i64,
    pub modified_by: Option<String>,
    pub modified_on: i64,
}

/// Failures a domain service or its repository can report.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ServiceError {
    Invalid(&'static str),
    NotFound,
    Conflict(&'static str),
    Unavailable,
}

impl std::fmt::Display for ServiceError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str(match self {
            Self::Invalid(message) | Self::Conflict(message) => message,
            Self::NotFound => "Record not found.",
            Self::Unavailable => "Storage is unavailable.",
        })
    }
}

impl std::error::Error for ServiceError {}

pub(crate) fn valid_name(value: &str) -> Result<String, ServiceError> {
    let value = value.trim();
    if value.is_empty() || value.chars().count() > 100 || value.contains('\0') {
        return Err(ServiceError::Invalid("Enter a name of 1–100 characters."));
    }
    Ok(value.into())
}

pub(crate) fn valid_description(value: &str) -> Result<String, ServiceError> {
    let value = value.trim();
    if value.chars().count() > 500 || value.contains('\0') {
        return Err(ServiceError::Invalid(
            "Enter a description of at most 500 characters.",
        ));
    }
    Ok(value.into())
}
