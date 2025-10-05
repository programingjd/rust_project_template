use clap::{Arg, ArgAction, Command};
use heck::{ToKebabCase, ToShoutySnakeCase, ToSnakeCase};
use std::collections::BTreeMap;
use std::env;
use std::fs::File;
use std::io::Read;
use std::str::FromStr;
use std::sync::LazyLock;
use strum::IntoEnumIterator;

#[derive(
    Copy,
    Clone,
    PartialEq,
    Eq,
    PartialOrd,
    Ord,
    Hash,
    strum::Display,
    strum::EnumString,
    strum::IntoStaticStr,
    strum::EnumIter,
)]
#[strum(serialize_all = "snake_case")]
pub enum ConfigurationKey {
    #[strum(ascii_case_insensitive)]
    LogLevel,

    #[cfg(test)]
    TestA,
    #[cfg(test)]
    TestB,
    #[cfg(test)]
    TestC,
    #[cfg(test)]
    TestD,
}

impl ConfigurationKey {
    pub fn value(&self) -> Option<&'static str> {
        CONFIG.get(self).copied()
    }
}

static CONFIG: LazyLock<BTreeMap<ConfigurationKey, &'static str>> = LazyLock::new(|| {
    let name = env!("CARGO_PKG_NAME");
    let version = env!("CARGO_PKG_VERSION");
    let mut command = Command::new(name).version(version);
    for key in ConfigurationKey::iter() {
        let arg: &str = key.into();
        let arg = arg.to_kebab_case();
        command = command.arg(Arg::new(&arg).long(&arg).action(ArgAction::Set));
    }
    command = command.disable_version_flag(true).arg(
        Arg::new("version")
            .short('v')
            .short_alias('V')
            .long("version")
            .help("Print version")
            .action(ArgAction::Version),
    );
    #[cfg(test)]
    let matches = command.get_matches_from(vec!["template", "--test-a", "arg_a"]);
    #[cfg(not(test))]
    let matches = command.get_matches();
    let mut map: BTreeMap<ConfigurationKey, &'static str> = BTreeMap::new();
    for key in ConfigurationKey::iter() {
        let arg: &str = key.into();
        let arg = arg.to_kebab_case();
        if let Ok(Some(value)) = matches.try_get_one::<String>(&arg) {
            info(format!("{key} loaded from program arguments"));
            map.insert(key, value.to_string().leak());
        }
    }
    for key in ConfigurationKey::iter() {
        if !map.contains_key(&key)
            && let Ok(value) = env::var(Into::<&str>::into(key).to_shouty_snake_case())
        {
            info(format!("{key} loaded from environment variables"));
            map.insert(key, value.leak());
        }
    }
    if let Ok(content) = File::open("./.env").and_then(|ref mut it| {
        let mut content = String::new();
        it.read_to_string(&mut content).map(|_| content)
    }) {
        content
            .split('\n')
            .filter(|&line| !line.trim_start().starts_with('#'))
            .for_each(|line| {
                let mut parts = line.split('=');
                if let Some(key) = parts.next()
                    && let Some(value) = parts.next()
                {
                    if let Ok(key) = ConfigurationKey::from_str(&key.to_snake_case())
                        && !map.contains_key(&key)
                    {
                        info(format!("{key} loaded from environment file"));
                        map.insert(key, value.trim().to_string().leak());
                    }
                }
            })
    }
    map
});

fn info(message: String) {
    // Tracing can't be used; the subscriber has not been initialized yet.
    println!("{message}");
}

#[cfg(test)]
mod tests {
    use super::*;
    use test_tracing::test;

    static INIT: LazyLock<()> = LazyLock::new(|| {
        unsafe { env::set_var("TEST_A", "env_a") };
        unsafe { env::set_var("TEST_B", "env_b") };
        unsafe { env::remove_var("TEST_C") };
        unsafe { env::remove_var("TEST_D") };
    });

    #[test]
    fn test_config_from_program_args() {
        *INIT;
        assert_eq!(ConfigurationKey::TestA.value(), Some("arg_a"));
    }

    #[test]
    fn test_config_from_env() {
        *INIT;
        assert_eq!(ConfigurationKey::TestB.value(), Some("env_b"));
    }

    #[test]
    fn test_config_from_dot_env() {
        *INIT;
        assert_eq!(ConfigurationKey::TestC.value(), Some("dotenv_c"));
    }

    #[test]
    fn test_config_unset() {
        *INIT;
        assert_eq!(ConfigurationKey::TestD.value(), None);
    }
}
