//! Install/uninstall harness lewat package manager sistem.
//!
//! Perintahnya datang dari katalog core (`presets/harnesses.json`), bukan
//! hard-coded di sini. Eksekusinya memakai shell pengguna (`bash -lc` /
//! `cmd /C`) supaya `npm`, `bun`, `pip`, dan PATH lain yang biasa dipakai
//! pengguna ikut terbaca. Setiap baris output dilaporkan lewat callback
//! sehingga UI bisa menampilkannya langsung.

use std::io::{BufRead, BufReader};
use std::process::{Command, Stdio};
use std::time::{Duration, Instant};

use hakonfig_core::engine::catalog;

#[derive(Debug, Clone)]
pub struct InstallResult {
    pub ok: bool,
    /// Perintah lengkap yang dijalankan (ditampilkan di modal install).
    #[allow(dead_code)]
    pub command: String,
    /// Potongan akhir output (maks 4000 karakter) untuk log kegagalan.
    #[allow(dead_code)]
    pub output: String,
}

pub fn install_command(harness_id: &str) -> Option<String> {
    catalog::get(harness_id)?.install_command()
}

pub fn uninstall_command(harness_id: &str) -> Option<String> {
    catalog::get(harness_id)?.uninstall_command()
}

/// Jalankan satu perintah package, laporkan tiap baris lewat `on_line`.
///
/// Output dialirkan per baris dari stdout; stderr digabung ke stdout supaya
/// urutannya masuk akal di log. Proses dibunuh setelah 10 menit.
pub fn execute<F: Fn(&str)>(harness_id: &str, command: &str, on_line: F) -> InstallResult {
    let _ = harness_id;
    use std::sync::atomic::{AtomicBool, Ordering};
    use std::sync::{Arc, Mutex};

    const LIMIT: Duration = Duration::from_secs(600);

    // Di POSIX, dibungkus `{ ...; }` supaya redireksi berlaku untuk seluruh
    // rangkaian perintah, bukan hanya perintah terakhir.
    let full = if cfg!(windows) {
        format!("{} 2>&1", command)
    } else {
        format!("{{ {}; }} 2>&1", command)
    };
    let mut process = if cfg!(windows) {
        let mut cmd = Command::new("cmd");
        cmd.args(["/C", &full]);
        cmd
    } else {
        let mut cmd = Command::new("bash");
        cmd.args(["-lc", &full]);
        cmd
    };
    process
        .stdin(Stdio::null())
        .stdout(Stdio::piped())
        .stderr(Stdio::null());

    let mut child = match process.spawn() {
        Ok(child) => child,
        Err(error) => {
            return InstallResult {
                ok: false,
                command: command.to_string(),
                output: format!("failed to run command: {}", error),
            };
        }
    };

    let stdout = child.stdout.take();
    let child = Arc::new(Mutex::new(child));
    let finished = Arc::new(AtomicBool::new(false));
    let timed_out = Arc::new(AtomicBool::new(false));

    // Watchdog: bunuh proses bila melewati batas waktu.
    let watchdog = {
        let child = Arc::clone(&child);
        let finished = Arc::clone(&finished);
        let timed_out = Arc::clone(&timed_out);
        let started = Instant::now();
        std::thread::spawn(move || {
            loop {
                if finished.load(Ordering::Relaxed) {
                    return;
                }
                if started.elapsed() > LIMIT {
                    timed_out.store(true, Ordering::Relaxed);
                    if let Ok(mut child) = child.lock() {
                        let _ = child.kill();
                    }
                    return;
                }
                std::thread::sleep(Duration::from_millis(250));
            }
        })
    };

    let mut output = String::new();
    if let Some(stdout) = stdout {
        for line in BufReader::new(stdout).lines() {
            let Ok(line) = line else { break };
            on_line(&line);
            if output.len() < 60_000 {
                output.push_str(&line);
                output.push('\n');
            }
        }
    }

    let status = child.lock().ok().and_then(|mut child| child.wait().ok());
    finished.store(true, Ordering::Relaxed);
    let _ = watchdog.join();

    let timed_out = timed_out.load(Ordering::Relaxed);
    let ok = !timed_out && status.map(|s| s.success()).unwrap_or(false);
    let mut tail = output;
    if timed_out {
        tail.push_str("\n[timed out: process stopped]");
    }
    let trimmed: String = tail
        .chars()
        .rev()
        .take(4000)
        .collect::<Vec<_>>()
        .into_iter()
        .rev()
        .collect();

    InstallResult {
        ok,
        command: command.to_string(),
        output: trimmed.trim().to_string(),
    }
}

#[cfg(test)]
mod tests {
    use super::execute;

    #[test]
    fn successful_command_yields_ok_and_output() {
        let lines = std::sync::Arc::new(std::sync::Mutex::new(Vec::new()));
        let sink = std::sync::Arc::clone(&lines);
        let result = execute("test", "echo hakonfig-ok", move |line| {
            sink.lock().unwrap().push(line.to_string());
        });
        assert!(
            lines
                .lock()
                .unwrap()
                .iter()
                .any(|l| l.contains("hakonfig-ok")),
            "streaming harus melaporkan baris output"
        );
        assert!(result.ok, "harus sukses: {:?}", result);
        assert!(result.output.contains("hakonfig-ok"));
        assert_eq!(result.command, "echo hakonfig-ok");
    }

    #[test]
    fn failed_command_is_not_reported_as_ok() {
        let result = execute("test", "exit 3", |_| {});
        assert!(!result.ok);
    }

    #[test]
    fn missing_command_does_not_panic() {
        let result = execute("test", "perintah-yang-tidak-ada-xyz", |_| {});
        assert!(!result.ok);
        assert!(!result.output.is_empty());
    }

    #[test]
    fn stderr_is_captured_too() {
        let result = execute("test", "echo pesan-error 1>&2; exit 1", |_| {});
        assert!(!result.ok);
        assert!(
            result.output.contains("pesan-error"),
            "output: {:?}",
            result.output
        );
    }
}
