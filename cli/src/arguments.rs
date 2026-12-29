//! Splits the command line into words and options.

use std::error::Error;
use std::fmt;

/// The command line makes no sense, so the usage helps.
#[derive(Debug)]
pub struct UsageError(pub String);

impl fmt::Display for UsageError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(&self.0)
    }
}

impl Error for UsageError {}

/// Options with a value, such as `--variant Light`.
const WITH_VALUE: [&str; 10] = [
    "--airfoils",
    "--forced-transition-lower",
    "--forced-transition-upper",
    "--format",
    "--language",
    "--mode",
    "--ncrit",
    "--reynolds",
    "--sheeting-mm",
    "--variant",
];
const FLAGS: [&str; 2] = ["--json", "--overwrite"];

#[derive(Debug, Default)]
pub struct Arguments {
    pub words: Vec<String>,
    values: Vec<(String, String)>,
    flags: Vec<String>,
}

impl Arguments {
    /// Everything after `--` is a word, also if it starts with a dash.
    pub fn parse(arguments: impl IntoIterator<Item = String>) -> Result<Self, UsageError> {
        let mut result = Self::default();
        let mut arguments = arguments.into_iter();
        while let Some(argument) = arguments.next() {
            if argument == "--" {
                result.words.extend(arguments.by_ref());
            } else if WITH_VALUE.contains(&&*argument) {
                let value = arguments.next();
                let value = value.ok_or_else(|| UsageError(format!("{argument} needs a value")))?;
                result.values.push((argument, value));
            } else if FLAGS.contains(&&*argument) {
                result.flags.push(argument);
            } else if argument.starts_with("--") {
                return Err(UsageError(format!("Unknown option {argument}")));
            } else {
                result.words.push(argument);
            }
        }
        Ok(result)
    }

    /// Fails if the command does not know one of the given options.
    pub fn allow(&self, options: &[&str]) -> Result<(), UsageError> {
        let given = self.values.iter().map(|(name, _)| name).chain(&self.flags);
        for name in given {
            if !options.contains(&&**name) {
                return Err(UsageError(format!("This command has no option {name}")));
            }
        }
        Ok(())
    }

    pub fn has(&self, flag: &str) -> bool {
        self.flags.iter().any(|f| f == flag)
    }

    /// The last one counts.
    pub fn value(&self, option: &str) -> Option<&str> {
        self.values(option).last()
    }

    pub fn values(&self, option: &str) -> impl Iterator<Item = &str> {
        let values = self.values.iter().filter(move |(name, _)| name == option);
        values.map(|(_, value)| value.as_str())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn parse(line: &str) -> Result<Arguments, UsageError> {
        Arguments::parse(line.split(' ').map(str::to_owned))
    }

    #[test]
    fn options_can_stand_anywhere() {
        let arguments = parse("--json models --variant A check a.liftoff --variant B").unwrap();
        assert_eq!(arguments.words, ["models", "check", "a.liftoff"]);
        assert_eq!(arguments.value("--variant"), Some("B"));
        assert!(arguments.has("--json") && !arguments.has("--overwrite"));
        assert_eq!(parse("a -- --json").unwrap().words, ["a", "--json"]);
    }

    #[test]
    fn wrong_options_are_errors() {
        assert!(parse("--jsn").is_err());
        assert!(parse("--variant").is_err());
        assert!(parse("--json").unwrap().allow(&["--mode"]).is_err());
    }
}
