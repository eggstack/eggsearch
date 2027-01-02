use super::*;

#[test]
fn cron_state_dir_prefers_state_dir_and_falls_back_to_data_dir() {
    let preferred = cron_state_dir_from(
        Some(PathBuf::from("/tmp/state")),
        Some(PathBuf::from("/tmp/data")),
    )
    .unwrap();
    assert_eq!(preferred, PathBuf::from("/tmp/state/eggsearch"));
    let fallback = cron_state_dir_from(None, Some(PathBuf::from("/tmp/data"))).unwrap();
    assert_eq!(fallback, PathBuf::from("/tmp/data/eggsearch"));
    let error = cron_state_dir_from(None, None).unwrap_err();
    assert!(error
        .to_string()
        .contains("local state directory is unavailable"));
}

#[cfg(target_os = "linux")]
#[test]
fn cron_state_dir_honors_xdg_state_home_on_linux() {
    let dir = tempfile::tempdir().unwrap();
    let previous = std::env::var_os("XDG_STATE_HOME");
    std::env::set_var("XDG_STATE_HOME", dir.path());
    let resolved = cron_state_dir();
    if let Some(previous) = previous {
        std::env::set_var("XDG_STATE_HOME", previous);
    } else {
        std::env::remove_var("XDG_STATE_HOME");
    }
    assert_eq!(resolved.unwrap(), dir.path().join("eggsearch"));
}

#[test]
fn auto_selection_obeys_platform_policy() {
    let linux = PlatformInfo {
        os: HostOs::Linux,
        systemd_active: true,
        launchd_available: false,
        windows_scm_available: false,
    };
    assert_eq!(
        select_method(StartupMethod::Auto, linux).unwrap(),
        StartupMethod::Systemd
    );
    let fallback = PlatformInfo {
        systemd_active: false,
        ..linux
    };
    assert_eq!(
        select_method(StartupMethod::Auto, fallback).unwrap(),
        StartupMethod::Cron
    );
    let mac = PlatformInfo {
        os: HostOs::Macos,
        systemd_active: false,
        launchd_available: true,
        windows_scm_available: false,
    };
    assert_eq!(
        select_method(StartupMethod::Auto, mac).unwrap(),
        StartupMethod::Launchd
    );
}

#[test]
fn explicit_methods_are_platform_gated() {
    let linux = PlatformInfo {
        os: HostOs::Linux,
        systemd_active: true,
        launchd_available: false,
        windows_scm_available: false,
    };
    assert!(select_method(StartupMethod::Launchd, linux).is_err());
    assert_eq!(
        select_method(StartupMethod::Systemd, linux).unwrap(),
        StartupMethod::Systemd
    );
}

#[test]
fn platform_info_matches_compile_target() {
    let info = platform_info();
    #[cfg(windows)]
    {
        assert_eq!(info.os, HostOs::Windows);
    }
    #[cfg(target_os = "macos")]
    {
        assert_eq!(info.os, HostOs::Macos);
    }
    #[cfg(target_os = "linux")]
    {
        assert_eq!(info.os, HostOs::Linux);
    }
    #[cfg(all(unix, not(target_os = "macos"), not(target_os = "linux")))]
    {
        assert_eq!(info.os, HostOs::OtherUnix);
    }
    #[cfg(not(any(unix, windows)))]
    {
        assert_eq!(info.os, HostOs::OtherUnix);
    }
}

#[test]
fn pid_record_empty_token_never_matches() {
    let executable = std::env::current_exe().unwrap_or_else(|_| PathBuf::from("eggsearch-test"));
    let record = PidRecord {
        pid: std::process::id(),
        executable,
        start_token: String::new(),
    };
    assert!(!process_matches(&record));
}

#[test]
fn pid_record_mismatched_token_never_matches() {
    let executable = std::env::current_exe().unwrap_or_else(|_| PathBuf::from("eggsearch-test"));
    let record = PidRecord {
        pid: std::process::id(),
        executable,
        start_token: "eggsearch-mismatched-start-token".to_string(),
    };
    assert!(!process_matches(&record));
}

#[cfg(target_os = "linux")]
#[test]
fn linux_process_token_is_non_empty_and_round_trips() {
    let pid = std::process::id();
    let token = process_start_token(pid);
    assert!(token.as_deref().is_some_and(|value| !value.is_empty()));
    assert!(process_start_token(u32::MAX).is_none());
    let executable = std::env::current_exe().unwrap_or_else(|_| PathBuf::from("eggsearch-test"));
    let contents = process_record_contents(&executable);
    let mut lines = contents.lines();
    assert_eq!(
        lines.next().unwrap_or_default().parse::<u32>().unwrap(),
        pid
    );
    assert_eq!(PathBuf::from(lines.next().unwrap_or_default()), executable);
    assert!(!lines.next().unwrap_or_default().is_empty());
}

#[cfg(target_os = "macos")]
#[test]
fn macos_process_token_preserves_match_semantics() {
    let pid = std::process::id();
    let token = process_start_token(pid);
    assert!(token.as_deref().is_some_and(|value| !value.is_empty()));
    assert!(process_start_token(u32::MAX).is_none());
    let executable = std::env::current_exe().unwrap_or_else(|_| PathBuf::from("eggsearch-test"));
    let matching = PidRecord {
        pid,
        executable: executable.clone(),
        start_token: token.unwrap_or_default(),
    };
    assert!(!matching.start_token.is_empty());
    let mismatched = PidRecord {
        pid,
        executable,
        start_token: "eggsearch-mismatched-start-token".to_string(),
    };
    assert!(!process_matches(&mismatched));
}

#[cfg(not(any(target_os = "linux", target_os = "macos")))]
#[test]
fn unsupported_process_token_is_explicitly_none() {
    assert!(process_start_token(std::process::id()).is_none());
    assert!(process_start_token(u32::MAX).is_none());
    let executable = PathBuf::from("eggsearch-test");
    let contents = process_record_contents(&executable);
    let mut lines = contents.lines();
    assert_eq!(
        lines.next().unwrap_or_default().parse::<u32>().unwrap(),
        std::process::id()
    );
    assert_eq!(PathBuf::from(lines.next().unwrap_or_default()), executable);
    assert_eq!(lines.next().unwrap_or_default(), "");
}

#[test]
fn cron_marker_update_preserves_unrelated_lines() {
    let before = "MAILTO=\"\"\n0 2 * * * backup\n* * * * * old # eggsearch-managed\n";
    let after = update_crontab(before, Some("* * * * * 'a' # eggsearch-managed")).unwrap();
    assert_eq!(
        after,
        "MAILTO=\"\"\n0 2 * * * backup\n* * * * * 'a' # eggsearch-managed\n"
    );
    assert_eq!(
        update_crontab(&after, None).unwrap(),
        "MAILTO=\"\"\n0 2 * * * backup\n"
    );
}

#[test]
fn cron_rejects_newline_injection() {
    assert!(update_crontab("", Some("bad\n* * * * * evil")).is_err());
}

#[test]
fn systemd_running_and_degraded_states_are_active() {
    assert!(systemd_state_is_active("running\n"));
    assert!(systemd_state_is_active("degraded\n"));
    assert!(!systemd_state_is_active("offline\n"));
    assert!(!systemd_state_is_active(""));
    assert!(!systemd_state_is_active("starting"));
}

#[test]
fn missing_crontab_diagnostic_is_an_empty_crontab() {
    assert!(crontab_missing_diagnostic("no crontab for alice\n"));
    assert!(crontab_missing_diagnostic(
        "crontab: no crontab for alice\r\n"
    ));
    assert!(!crontab_missing_diagnostic("crontab: permission denied\n"));
    assert!(!crontab_missing_diagnostic("no crontab for \n"));
    assert!(!crontab_missing_diagnostic(
        "no crontab for alice\nno crontab for bob\n"
    ));
}

#[test]
fn renderers_escape_paths() {
    let spec = RuntimeSpec::new(
        PathBuf::from("/tmp/a b/egg'search"),
        PathBuf::from("/tmp/c&d/config.toml"),
        None,
    );
    let launchd = render_launchd(&spec);
    assert!(launchd.contains("a b/egg&apos;search"));
    assert!(render_systemd(&spec).contains("/tmp/a b/egg'search"));
    assert!(cron_line(&spec).contains("'/tmp/a b/egg'\\''search'"));
}

#[test]
fn runtime_command_is_canonical() {
    let spec = RuntimeSpec::new(
        PathBuf::from("/opt/eggsearch"),
        PathBuf::from("/etc/eggsearch/config.toml"),
        Some(PathBuf::from("/run/egg.pid")),
    );
    assert_eq!(
        spec.args(),
        vec![
            "--config",
            "/etc/eggsearch/config.toml",
            "mcp",
            "serve",
            "--bind",
            "127.0.0.1:11320",
            "--path",
            "/mcp",
            "--pid-file",
            "/run/egg.pid"
        ]
    );
}

fn loopback_spec(bind: SocketAddr) -> RuntimeSpec {
    let mut spec = RuntimeSpec::new(
        PathBuf::from("/opt/eggsearch"),
        PathBuf::from("/etc/eggsearch/config.toml"),
        None,
    );
    spec.bind = bind;
    spec
}

#[tokio::test]
async fn probe_health_reports_a_closed_port_as_not_healthy() {
    let listener = tokio::net::TcpListener::bind("127.0.0.1:0").await.unwrap();
    let addr = listener.local_addr().unwrap();
    drop(listener);
    assert_ne!(
        probe_health(&loopback_spec(addr)).await,
        HealthState::Healthy
    );
}

#[tokio::test]
async fn probe_health_reports_malformed_for_non_json_body() {
    use tokio::io::AsyncWriteExt;
    let listener = tokio::net::TcpListener::bind("127.0.0.1:0").await.unwrap();
    let addr = listener.local_addr().unwrap();
    tokio::spawn(async move {
        if let Ok((mut stream, _)) = listener.accept().await {
            let _ = stream
                .write_all(
                    b"HTTP/1.1 200 OK\r\ncontent-length: 5\r\nconnection: close\r\n\r\nhello",
                )
                .await;
        }
    });
    assert_eq!(
        probe_health(&loopback_spec(addr)).await,
        HealthState::Malformed
    );
}

#[tokio::test]
async fn probe_health_reports_healthy_for_ready_service() {
    use tokio::io::AsyncWriteExt;
    let listener = tokio::net::TcpListener::bind("127.0.0.1:0").await.unwrap();
    let addr = listener.local_addr().unwrap();
    tokio::spawn(async move {
        if let Ok((mut stream, _)) = listener.accept().await {
            let body = r#"{"service":"eggsearch","status":"ready"}"#;
            let _ = stream
                .write_all(
                    format!(
                        "HTTP/1.1 200 OK\r\ncontent-length: {}\r\nconnection: close\r\n\r\n{body}",
                        body.len()
                    )
                    .as_bytes(),
                )
                .await;
        }
    });
    assert_eq!(
        probe_health(&loopback_spec(addr)).await,
        HealthState::Healthy
    );
}

#[tokio::test]
async fn probe_health_reports_malformed_for_oversized_chunked_body() {
    use tokio::io::AsyncWriteExt;
    let listener = tokio::net::TcpListener::bind("127.0.0.1:0").await.unwrap();
    let addr = listener.local_addr().unwrap();
    tokio::spawn(async move {
        if let Ok((mut stream, _)) = listener.accept().await {
            // Chunked transfer has no Content-Length for the size pre-check.
            let body = format!(
                r#"{{"service":"eggsearch","status":"ready","pad":"{}"}}"#,
                "x".repeat(1024)
            );
            let mut framed = String::from(
                "HTTP/1.1 200 OK\r\ntransfer-encoding: chunked\r\nconnection: close\r\n\r\n",
            );
            for chunk in body.as_bytes().chunks(64) {
                framed.push_str(&format!("{:x}\r\n", chunk.len()));
                framed.push_str(&String::from_utf8_lossy(chunk));
                framed.push_str("\r\n");
            }
            framed.push_str("0\r\n\r\n");
            let _ = stream.write_all(framed.as_bytes()).await;
        }
    });
    assert_eq!(
        probe_health(&loopback_spec(addr)).await,
        HealthState::Malformed
    );
}

#[tokio::test]
async fn probe_health_times_out_on_stalled_headers() {
    let listener = tokio::net::TcpListener::bind("127.0.0.1:0").await.unwrap();
    let addr = listener.local_addr().unwrap();
    tokio::spawn(async move {
        if let Ok((_stream, _)) = listener.accept().await {
            tokio::time::sleep(Duration::from_secs(5)).await;
        }
    });
    assert_eq!(
        probe_health(&loopback_spec(addr)).await,
        HealthState::Timeout
    );
}

#[test]
fn startup_lock_creates_missing_state_directory_and_persists() {
    let dir = tempfile::tempdir().unwrap();
    let lock_path = dir.path().join("fresh/state/croncheck.lock");
    let lock = StartupLock::acquire(&lock_path).expect("lock acquires in a fresh state dir");
    assert!(lock_path.exists());
    drop(lock);
    assert!(
        lock_path.exists(),
        "lock file must stay persistent after release"
    );
}

#[test]
fn startup_lock_reports_busy_while_held_and_releases_on_drop() {
    let dir = tempfile::tempdir().unwrap();
    let lock_path = dir.path().join("croncheck.lock");
    let first = StartupLock::acquire(&lock_path).expect("first lock");
    let error = StartupLock::acquire(&lock_path)
        .err()
        .expect("second lock must report busy");
    assert_eq!(error.kind(), io::ErrorKind::WouldBlock);
    drop(first);
    let _second = StartupLock::acquire(&lock_path).expect("lock reacquires after release");
}

#[test]
fn startup_lock_ignores_empty_and_stale_contents() {
    let dir = tempfile::tempdir().unwrap();
    let lock_path = dir.path().join("croncheck.lock");
    fs::write(&lock_path, b"").unwrap();
    let first = StartupLock::acquire(&lock_path).expect("empty lock file must not block");
    drop(first);
    fs::write(&lock_path, b"stale-holder\n").unwrap();
    let _second = StartupLock::acquire(&lock_path).expect("stale contents must not block");
}

#[test]
fn stop_owned_process_if_running_treats_absent_and_stale_records_as_absent() {
    let dir = tempfile::tempdir().unwrap();
    let pid_path = dir.path().join("mcp-serve.pid");
    assert!(!stop_owned_process_if_running(&pid_path).expect("absent record is not an error"));
    fs::write(&pid_path, b"").unwrap();
    assert!(!stop_owned_process_if_running(&pid_path).expect("empty record is not an error"));
    fs::write(&pid_path, b"not-a-pid\n").unwrap();
    let error = match read_pid_record(&pid_path) {
        Ok(_) => panic!("malformed record must fail to parse"),
        Err(error) => error,
    };
    assert_eq!(error.kind(), io::ErrorKind::InvalidData);
    assert!(!stop_owned_process_if_running(&pid_path).expect("malformed record is not an error"));
    fs::write(
        &pid_path,
        format!(
            "{}\n{}\nstale-token\n",
            u32::MAX,
            dir.path().join("eggsearch").display()
        ),
    )
    .unwrap();
    assert!(!stop_owned_process_if_running(&pid_path).expect("stale record is not an error"));
}

#[test]
fn croncheck_post_lock_recheck_classifies_only_healthy_and_refused_as_actionable() {
    assert_eq!(
        cron_recheck_outcome(&HealthState::Healthy),
        CronRecheckOutcome::AlreadyHealthy
    );
    assert_eq!(
        cron_recheck_outcome(&HealthState::Refused),
        CronRecheckOutcome::Spawn
    );
    for state in [
        HealthState::Timeout,
        HealthState::Malformed,
        HealthState::WrongService,
        HealthState::NonReady,
        HealthState::Error("probe failed".to_string()),
    ] {
        assert_eq!(
            cron_recheck_outcome(&state),
            CronRecheckOutcome::Ambiguous,
            "ambiguous state {state:?} must fail closed"
        );
    }
}
