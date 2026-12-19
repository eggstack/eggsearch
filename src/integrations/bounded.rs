use std::process::{Command, Stdio};
use std::time::Duration;

use anyhow::{bail, Context, Result};

use crate::core::sanitize::{bound_text, strip_control_chars};
use crate::process::BoundedCommandResult;

pub const NATIVE_TIMEOUT: Duration = Duration::from_secs(30);
pub const PROBE_TIMEOUT: Duration = Duration::from_secs(5);
pub const READBACK_TIMEOUT: Duration = Duration::from_secs(5);
pub const MAX_OUTPUT_BYTES: usize = 64 * 1024;
pub const PROBE_OUTPUT_BYTES: usize = 16 * 1024;
pub const MAX_STDIN_BYTES: usize = 1024;

pub fn run_process(
    program: &str,
    args: &[String],
    output_cap: usize,
) -> Result<BoundedCommandResult> {
    run_process_with_timeout(program, args, output_cap, NATIVE_TIMEOUT)
}

fn run_process_with_timeout(
    program: &str,
    args: &[String],
    output_cap: usize,
    timeout: Duration,
) -> Result<BoundedCommandResult> {
    let mut command = Command::new(program);
    command.args(args);
    command.stdin(Stdio::null());
    bounded_result(crate::process::run_bounded_command(
        &mut command,
        timeout,
        output_cap,
        output_cap,
    ))
}

pub fn run_process_with_input(
    program: &str,
    args: &[String],
    input: &[u8],
    output_cap: usize,
) -> Result<BoundedCommandResult> {
    run_process_with_input_timeout(program, args, input, output_cap, NATIVE_TIMEOUT)
}

fn run_process_with_input_timeout(
    program: &str,
    args: &[String],
    input: &[u8],
    output_cap: usize,
    timeout: Duration,
) -> Result<BoundedCommandResult> {
    if input.len() > MAX_STDIN_BYTES {
        bail!("stdin acknowledgement exceeds the {MAX_STDIN_BYTES}-byte bound");
    }
    let mut command = Command::new(program);
    command.args(args);
    bounded_result(crate::process::run_bounded_command_with_input(
        &mut command,
        input,
        timeout,
        output_cap,
        output_cap,
    ))
}

pub fn probe_help(program: &str, args: &[&str]) -> Option<String> {
    let mut command = Command::new(program);
    command.args(args);
    command.stdin(Stdio::null());
    let result = crate::process::run_bounded_command(
        &mut command,
        PROBE_TIMEOUT,
        PROBE_OUTPUT_BYTES,
        PROBE_OUTPUT_BYTES,
    );
    if result.status.is_none()
        || !result.status.is_some_and(|status| status.success())
        || result.timed_out
        || result.stdout_truncated
        || result.stderr_truncated
    {
        return None;
    }
    let stdout = String::from_utf8_lossy(&result.stdout);
    let stderr = String::from_utf8_lossy(&result.stderr);
    Some(format!("{stdout}\n{stderr}"))
}

pub fn run_readback(program: &str, args: &[String]) -> Result<BoundedCommandResult> {
    let mut command = Command::new(program);
    command.args(args);
    command.stdin(Stdio::null());
    let result = crate::process::run_bounded_command(
        &mut command,
        READBACK_TIMEOUT,
        PROBE_OUTPUT_BYTES,
        PROBE_OUTPUT_BYTES,
    );
    if result.status.is_none()
        || result.timed_out
        || result.stdout_truncated
        || result.stderr_truncated
        || result.termination == crate::process::CommandTermination::ReaderPanicked
    {
        bail!(
            "readback command did not complete cleanly: {:?}",
            result.termination
        );
    }
    Ok(result)
}

pub fn run_command(program: &str, argv: &[String]) -> Result<()> {
    let (_, args) = argv.split_first().context("empty command")?;
    let output = run_process(program, args, MAX_OUTPUT_BYTES)?;
    if output.status.is_some_and(|status| status.success())
        && !output.timed_out
        && !output.stdout_truncated
        && !output.stderr_truncated
    {
        Ok(())
    } else {
        bail!("{}", command_failure(&output))
    }
}

fn bounded_result(result: BoundedCommandResult) -> Result<BoundedCommandResult> {
    if result.status.is_none()
        || result.timed_out
        || result.stdout_truncated
        || result.stderr_truncated
        || result.termination == crate::process::CommandTermination::ReaderPanicked
    {
        let detail = result
            .spawn_error
            .as_deref()
            .map(sanitize_message)
            .unwrap_or_else(|| format!("command terminated: {:?}", result.termination));
        bail!("{detail}");
    }
    Ok(result)
}

pub fn command_failure(output: &BoundedCommandResult) -> String {
    let stderr = sanitize_excerpt(&output.stderr);
    if !stderr.is_empty() {
        return stderr;
    }
    let stdout = sanitize_excerpt(&output.stdout);
    if !stdout.is_empty() {
        return stdout;
    }
    format!("command exited with {:?}", output.status)
}

pub fn sanitize_excerpt(bytes: &[u8]) -> String {
    let text = String::from_utf8_lossy(bytes);
    let (clean, _) = strip_control_chars(text.trim());
    let (bounded, _) = bound_text(&clean, 512);
    bounded
}

pub fn sanitize_message(text: &str) -> String {
    let (clean, _) = strip_control_chars(text.trim());
    let (bounded, _) = bound_text(&clean, 512);
    bounded
}

pub fn command_succeeded(output: &BoundedCommandResult) -> bool {
    output.status.is_some_and(|status| status.success())
        && !output.timed_out
        && !output.stdout_truncated
        && !output.stderr_truncated
}

pub fn shell_join(argv: &[String]) -> String {
    argv.iter()
        .map(|arg| {
            if arg
                .bytes()
                .all(|b| b.is_ascii_alphanumeric() || b"-._/:.=,@".contains(&b))
            {
                arg.clone()
            } else {
                format!("'{}'", arg.replace('\'', "'\\''"))
            }
        })
        .collect::<Vec<_>>()
        .join(" ")
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn stdin_acknowledgement_bound_is_enforced() {
        let oversized = vec![b'y'; MAX_STDIN_BYTES + 1];
        let error = match run_process_with_input("sh", &[], &oversized, 64) {
            Err(error) => error,
            Ok(_) => panic!("oversized stdin must be rejected"),
        };
        assert!(
            error.to_string().contains("exceeds the 1024-byte bound"),
            "{error}"
        );
    }

    #[cfg(unix)]
    #[test]
    fn stdin_acknowledgement_is_delivered() {
        let output = run_process_with_input(
            "sh",
            &[
                "-c".to_string(),
                "read a; read b; printf '%s|%s' \"$a\" \"$b\"".to_string(),
            ],
            b"y\ny\n",
            64,
        )
        .unwrap();
        assert!(command_succeeded(&output));
        assert_eq!(String::from_utf8_lossy(&output.stdout), "y|y");
    }

    #[cfg(unix)]
    #[test]
    fn timeout_terminates_process_and_returns_error() {
        let start = std::time::Instant::now();
        let error = match run_process_with_timeout(
            "sh",
            &["-c".to_string(), "sleep 5".to_string()],
            64,
            Duration::from_millis(150),
        ) {
            Err(error) => error,
            Ok(_) => panic!("timeout must return an error"),
        };
        let text = error.to_string();
        assert!(
            text.contains("TimedOut") || text.contains("terminated"),
            "{text}"
        );
        assert!(start.elapsed() < Duration::from_secs(3));
    }

    #[cfg(unix)]
    #[test]
    fn output_cap_breach_returns_error() {
        let error = match run_process_with_timeout(
            "sh",
            &[
                "-c".to_string(),
                "i=0; while [ $i -lt 2000 ]; do printf x; i=$((i+1)); done".to_string(),
            ],
            64,
            Duration::from_secs(5),
        ) {
            Err(error) => error,
            Ok(_) => panic!("output cap breach must return an error"),
        };
        let text = error.to_string();
        assert!(
            text.contains("StdoutLimitExceeded") || text.contains("terminated"),
            "{text}"
        );
    }

    #[cfg(unix)]
    #[test]
    fn nonzero_exit_is_detected_and_failures_are_sanitized() {
        let args = vec![
            "-c".to_string(),
            "printf 'bad\ntext' >&2; exit 7".to_string(),
        ];
        let output = run_process_with_timeout("sh", &args, 1024, Duration::from_secs(5)).unwrap();
        assert!(!command_succeeded(&output));
        let failure = command_failure(&output);
        assert!(failure.contains("bad"), "{failure}");
        assert!(!failure.contains('\u{1b}'));
        let clean = sanitize_message("a\u{1b}[31mb\u{7}");
        assert!(!clean.contains('\u{1b}'));
        assert!(!clean.contains('\u{7}'));
    }

    #[test]
    fn shell_join_quotes_non_simple_arguments() {
        let joined = shell_join(&["egg".to_string(), "a b".to_string(), "it's".to_string()]);
        assert_eq!(joined, "egg 'a b' 'it'\\''s'");
    }
}
