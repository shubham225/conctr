use crate::ConfigError;
use config::{Value, ValueKind};
use std::ffi::OsString;

pub(super) fn resolve(
    value: &mut Value,
    lookup: &impl Fn(&str) -> Option<OsString>,
) -> Result<(), ConfigError> {
    let from_file = value.origin().is_some();
    match &mut value.kind {
        // Override values have no file origin and are always literal.
        ValueKind::String(_) if !from_file => {}
        ValueKind::String(text) => *text = interpolate(text, lookup)?,
        ValueKind::Table(table) => {
            for value in table.values_mut() {
                resolve(value, lookup)?;
            }
        }
        ValueKind::Array(items) => {
            for value in items {
                resolve(value, lookup)?;
            }
        }
        _ => {}
    }
    Ok(())
}

fn interpolate(
    mut remaining: &str,
    lookup: &impl Fn(&str) -> Option<OsString>,
) -> Result<String, ConfigError> {
    let mut result = String::new();
    while let Some((prefix, placeholder)) = remaining.split_once("${") {
        let (expression, suffix) = placeholder
            .split_once('}')
            .ok_or(ConfigError::Placeholder)?;
        let (name, fallback) = match expression.split_once(':') {
            Some((name, fallback)) => (name, Some(fallback)),
            None => (expression, None),
        };
        if !valid_name(name) {
            return Err(ConfigError::Placeholder);
        }
        result.push_str(prefix);
        match lookup(name) {
            Some(value) => result.push_str(
                value
                    .to_str()
                    .ok_or_else(|| ConfigError::Encoding(name.into()))?,
            ),
            None => {
                result.push_str(fallback.ok_or_else(|| ConfigError::MissingVariable(name.into()))?)
            }
        }
        remaining = suffix;
    }
    result.push_str(remaining);
    Ok(result)
}

pub(super) fn valid_name(name: &str) -> bool {
    let mut bytes = name.bytes();
    bytes
        .next()
        .is_some_and(|byte| byte.is_ascii_alphabetic() || byte == b'_')
        && bytes.all(|byte| byte.is_ascii_alphanumeric() || byte == b'_')
}

#[cfg(test)]
mod tests {
    use super::*;
    use config::{FileFormat, Format};
    use serde::Deserialize;

    #[test]
    fn interpolates_before_typed_deserialization_without_reparsing_values() {
        #[derive(Deserialize)]
        struct Settings {
            count: u32,
            switches: Vec<bool>,
            label: String,
        }

        let input = r#"
count = "${COUNT:42}"
switches = ["${ENABLED}", "${DISABLED:false}"]
label = "prefix:${LABEL}"
"#;
        let mut root: Value = FileFormat::Toml
            .parse(Some(&"test".into()), input)
            .unwrap()
            .into();
        resolve(&mut root, &|name| match name {
            "ENABLED" => Some("true".into()),
            "LABEL" => Some("value\"\n[other]\n${LITERAL}".into()),
            _ => None,
        })
        .unwrap();
        let settings: Settings = root.try_deserialize().unwrap();
        assert_eq!(settings.count, 42);
        assert_eq!(settings.switches, [true, false]);
        assert_eq!(settings.label, "prefix:value\"\n[other]\n${LITERAL}");
    }

    #[test]
    fn handles_empty_fallback_and_rejects_malformed_placeholders() {
        assert_eq!(interpolate("${EMPTY:}", &|_| None).unwrap(), "");
        assert_eq!(
            interpolate("${EMPTY:fallback}", &|_| Some("".into())).unwrap(),
            ""
        );
        for invalid in ["${NO_CLOSING_BRACE", "${BAD NAME}", "${}"] {
            assert!(matches!(
                interpolate(invalid, &|_| None),
                Err(ConfigError::Placeholder)
            ));
        }
    }
}
