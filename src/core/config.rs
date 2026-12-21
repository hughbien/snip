use serde::Deserialize;

#[derive(Debug, Clone, Default, PartialEq, Eq, Deserialize)]
#[serde(default)]
pub struct Config {
    pub preview: Preview,
}

#[derive(Debug, Clone, Default, PartialEq, Eq, Deserialize)]
#[serde(default)]
pub struct Preview {
    pub command: Option<String>,
    pub size: Option<String>,
}

pub fn parse(source: &str) -> Result<Config, String> {
    toml::from_str(source).map_err(|error| format!("invalid config.toml: {error}"))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parses_preview_settings() {
        let config = parse(
            r#"
            [preview]
            command = "bat --style=numbers {}"
            size = "right:50%"
            "#,
        )
        .unwrap();
        assert_eq!(
            config.preview,
            Preview {
                command: Some("bat --style=numbers {}".to_owned()),
                size: Some("right:50%".to_owned()),
            }
        );
    }

    #[test]
    fn missing_preview_settings_default_to_none() {
        assert_eq!(parse("").unwrap(), Config::default());
        assert_eq!(
            parse("[preview]\nsize = \"right:50%\"\n").unwrap(),
            Config {
                preview: Preview {
                    command: None,
                    size: Some("right:50%".to_owned()),
                },
            }
        );
    }

    #[test]
    fn rejects_invalid_config() {
        let error = parse("[preview\n").unwrap_err();
        assert!(error.starts_with("invalid config.toml:"));
    }
}
