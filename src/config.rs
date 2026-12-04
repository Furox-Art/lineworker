//! The configuration file (TOML), given with `--config FILE`. Without one every repository
//! gets the defaults.
//!
//! ```toml
//! [[repository]]
//! name = "acme/deploy"
//! # Direct pushes to the default branch that are not bypass merges: accounts, commit author
//! # names or e-mail addresses, and patterns of the whole subject (`*` is any text).
//! direct_push_authors = ["fluxcdbot"]
//! direct_push_subjects = ["chore(*): update image to *"]
//! ```

use serde::Deserialize;

use crate::decide::Config;
use crate::mainline::DirectPushRules;

#[derive(Clone, Debug, Default, Deserialize, PartialEq, Eq)]
#[serde(deny_unknown_fields)]
pub struct File {
    #[serde(default, rename = "repository")]
    pub repositories: Vec<Repository>,
}

/// What one repository changes from the defaults.
#[derive(Clone, Debug, Deserialize, PartialEq, Eq)]
#[serde(deny_unknown_fields)]
pub struct Repository {
    /// `owner/name`, compared without case.
    pub name: String,
    #[serde(default)]
    pub direct_push_authors: Vec<String>,
    #[serde(default)]
    pub direct_push_subjects: Vec<String>,
}

impl File {
    pub fn parse(text: &str) -> Result<File, String> {
        toml::from_str(text).map_err(|e| format!("the configuration: {e}"))
    }

    /// The configuration of one repository: the defaults with what the file says about it.
    pub fn for_repository(&self, repo: &str) -> Config {
        let mut config = Config::default();
        if let Some(r) = self
            .repositories
            .iter()
            .find(|r| r.name.eq_ignore_ascii_case(repo))
        {
            config.direct_pushes = DirectPushRules {
                authors: r.direct_push_authors.clone(),
                subjects: r.direct_push_subjects.clone(),
            };
        }
        config
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_repository_gets_its_own_direct_push_rules() {
        let file = File::parse(
            r#"
            [[repository]]
            name = "Acme/Deploy"
            direct_push_authors = ["fluxcdbot"]
            direct_push_subjects = ["chore(*): update image to *"]

            [[repository]]
            name = "acme/shop"
            "#,
        )
        .unwrap();
        let deploy = file.for_repository("acme/deploy");
        assert_eq!(deploy.direct_pushes.authors, vec!["fluxcdbot".to_string()]);
        assert_eq!(
            deploy.direct_pushes.subjects,
            vec!["chore(*): update image to *".to_string()]
        );
        assert_eq!(
            file.for_repository("acme/shop").direct_pushes,
            DirectPushRules::default()
        );
        assert_eq!(file.for_repository("other/repo"), Config::default());
        assert_eq!(File::parse("").unwrap(), File::default());
    }

    #[test]
    fn a_misspelt_key_is_an_error_not_a_silent_default() {
        let err = File::parse("[[repository]]\nname = \"a/b\"\ndirect_push_author = [\"x\"]\n")
            .unwrap_err();
        assert!(err.contains("direct_push_author"), "{err}");
        assert!(File::parse("[[repository]]\n").is_err());
    }
}
