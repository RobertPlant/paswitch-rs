use anyhow::{anyhow, Context, Result};
use std::io::ErrorKind;
use std::process::{Command, Output};

const PACTL: &str = "pactl";

// pactl translates its labels ("Sink #" is "Ziel #" in German), the parser needs English
fn build_pactl(args: &[&str]) -> Command {
    let mut command = Command::new(PACTL);
    command.env("LC_ALL", "C").args(args);

    command
}

pub fn run_pactl(args: &[&str]) -> Result<String> {
    let output = match build_pactl(args).output() {
        Ok(output) => output,
        Err(err) if err.kind() == ErrorKind::NotFound => {
            return Err(anyhow!(
                "You need to install `{}` and add it to your path",
                PACTL
            ))
        }
        Err(err) => {
            return Err(err)
                .with_context(|| format!("Failed to execute `{} {}`", PACTL, args.join(" ")))
        }
    };

    parse_pactl_output(args, output)
}

fn parse_pactl_output(args: &[&str], output: Output) -> Result<String> {
    if !output.status.success() {
        return Err(anyhow!(
            "`{} {}` failed: {}",
            PACTL,
            args.join(" "),
            String::from_utf8_lossy(&output.stderr).trim()
        ));
    }

    Ok(String::from_utf8(output.stdout)?)
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::ffi::OsStr;
    use std::os::unix::process::ExitStatusExt;
    use std::process::ExitStatus;

    #[test]
    fn test_build_pactl_asks_for_english_labels() {
        assert_eq!(
            build_pactl(&["list"]).get_envs().collect::<Vec<_>>(),
            vec![(OsStr::new("LC_ALL"), Some(OsStr::new("C")))]
        )
    }

    #[test]
    fn test_parse_pactl_output_fails_on_a_non_zero_exit() {
        let output = Output {
            status: ExitStatus::from_raw(256),
            stdout: Vec::new(),
            stderr: b"Connection refused".to_vec(),
        };

        assert_eq!(
            parse_pactl_output(&["list"], output)
                .unwrap_err()
                .to_string(),
            format!("`{} list` failed: Connection refused", PACTL)
        )
    }
}
