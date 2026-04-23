use std::time::{Duration, SystemTime, UNIX_EPOCH};

use anyhow::{Result, bail};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum TickSpeed {
    Slow,
    Normal,
    Fast,
}

impl TickSpeed {
    pub fn duration(self) -> Duration {
        match self {
            Self::Slow => Duration::from_millis(220),
            Self::Normal => Duration::from_millis(120),
            Self::Fast => Duration::from_millis(60),
        }
    }
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Config {
    pub seed: u64,
    pub no_save: bool,
    pub smoke_test: bool,
    pub speed: TickSpeed,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum CliCommand {
    Run(Config),
    Help,
}

pub fn parse_env() -> Result<CliCommand> {
    parse_args(std::env::args().skip(1))
}

pub fn parse_args<I, S>(args: I) -> Result<CliCommand>
where
    I: IntoIterator<Item = S>,
    S: Into<String>,
{
    let mut seed = default_seed();
    let mut no_save = false;
    let mut smoke_test = false;
    let mut speed = TickSpeed::Normal;
    let mut args = args.into_iter().map(Into::into).peekable();

    while let Some(arg) = args.next() {
        match arg.as_str() {
            "-h" | "--help" => return Ok(CliCommand::Help),
            "--no-save" => no_save = true,
            "--smoke-test" => smoke_test = true,
            "--seed" => {
                let value = args
                    .next()
                    .ok_or_else(|| anyhow::anyhow!("--seed requires a number"))?;
                seed = parse_seed(&value)?;
            }
            "--speed" => {
                let value = args
                    .next()
                    .ok_or_else(|| anyhow::anyhow!("--speed requires slow, normal, or fast"))?;
                speed = parse_speed(&value)?;
            }
            _ if arg.starts_with("--seed=") => {
                seed = parse_seed(arg.trim_start_matches("--seed="))?;
            }
            _ if arg.starts_with("--speed=") => {
                speed = parse_speed(arg.trim_start_matches("--speed="))?;
            }
            _ => bail!("unknown argument: {arg}\n\n{}", usage()),
        }
    }

    Ok(CliCommand::Run(Config {
        seed,
        no_save,
        smoke_test,
        speed,
    }))
}

pub fn usage() -> &'static str {
    "tidepool - an ambient terminal aquarium\n\n\
Usage: tidepool [--seed <u64>] [--speed <slow|normal|fast>] [--no-save] [--smoke-test]\n\n\
Controls: q quit, ? help, f feed, p plant, b bubbles, n fish, c theme, space pause, s save"
}

fn parse_seed(value: &str) -> Result<u64> {
    value
        .parse()
        .map_err(|_| anyhow::anyhow!("invalid seed '{value}', expected an unsigned integer"))
}

fn parse_speed(value: &str) -> Result<TickSpeed> {
    match value {
        "slow" => Ok(TickSpeed::Slow),
        "normal" => Ok(TickSpeed::Normal),
        "fast" => Ok(TickSpeed::Fast),
        _ => bail!("invalid speed '{value}', expected slow, normal, or fast"),
    }
}

fn default_seed() -> u64 {
    let nanos = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .unwrap_or_default()
        .as_nanos();
    (nanos ^ (nanos >> 64)) as u64
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parses_flags() {
        let command = parse_args(["--seed=42", "--speed", "fast", "--no-save"]).unwrap();
        assert_eq!(
            command,
            CliCommand::Run(Config {
                seed: 42,
                no_save: true,
                smoke_test: false,
                speed: TickSpeed::Fast,
            })
        );
    }

    #[test]
    fn parses_help() {
        assert_eq!(parse_args(["--help"]).unwrap(), CliCommand::Help);
    }
}
