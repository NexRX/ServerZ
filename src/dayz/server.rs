use crate::{
    dayz::{DayZRuntimeState, Lifecycle, ServerConfig, ServerLogs, launch_params::LaunchParams, mods::Mod},
    db::Singleton,
    guard::Guard,
    utils::ansi::Ansi,
};
use anyhow::{Context as _, Result, ensure};
use itertools::Itertools as _;
use jiff::Timestamp;
use std::{
    fmt::Display,
    process::{ExitStatus, Stdio},
};
use toasty::{Executor, Model};
use tokio::{
    fs::{canonicalize, create_dir_all},
    io::{AsyncBufReadExt as _, AsyncRead, BufReader},
    process::{Child, Command},
    sync::watch::error::SendError,
};
use topcoat::context::{Cx, context};
use tracing::{instrument, trace};

#[derive(Debug, Model)]
pub struct Server {
    #[key]
    #[default(Server::SINGLETON_ID)]
    pub id: u8,
    #[auto]
    pub created_at: Timestamp,
    #[auto]
    pub updated_at: Timestamp,

    pub name: String,

    #[has_one]
    pub launch_params: LaunchParams,
    #[has_one]
    pub config: ServerConfig,
    #[has_many]
    pub mods: Vec<Mod>,
}

impl Server {
    pub fn start(self, cx: &Cx) {
        let cx = cx.clone();
        tokio::spawn(self.run_dayz_server(cx));
    }

    pub fn state<'a>(&self, cx: &'a Cx) -> &'a DayZRuntimeState {
        context(cx)
    }

    pub fn logs<'a>(&self, cx: &'a Cx) -> &'a ServerLogs {
        context(cx)
    }

    async fn log(&self, cx: &Cx, line: impl Display) {
        self.logs(cx).write().await.push(line.to_string());
    }

    async fn log_info(&self, cx: &Cx, line: impl Display) {
        self.log(cx, Ansi::Cyan.bounded(line)).await;
    }

    async fn log_err(&self, cx: &Cx, line: impl Display) {
        self.log(cx, Ansi::Red.bounded(line)).await;
    }
}

// Actual Running impl
impl Server {
    #[instrument(level = "trace", skip_all, err)]
    async fn run_dayz_server(self, cx: Cx) -> Result<()> {
        let result = self.run_dayz_server_inner(&cx).await;

        let lifecycle = match result {
            Ok(_) => Lifecycle::Stopped,
            Err(_) => Lifecycle::Crashed,
        };

        let state = self.state(&cx);
        let _ = state.lifecycle.send(lifecycle).inspect_err(handle_send_err);

        if let Err(err) = &result {
            self.log_err(&cx, "DayZ Server crashed...").await;
            self.log_err(&cx, err).await;
        }

        result
    }

    #[instrument(level = "trace", skip_all, err)]
    async fn run_dayz_server_inner(&self, cx: &Cx) -> Result<()> {
        let state = self.state(cx);
        let _ = state.lifecycle.send(Lifecycle::Starting).inspect_err(handle_send_err);
        self.log_info(cx, "Starting DayZ Server...").await;

        let process = self.spawn_dayz().await?;
        let status = capture_output(process, self.logs(cx)).await?;
        ensure!(status.success(), "Dayz Server exited with a unhealthy exit code: {status:?}");

        Ok(())
    }

    #[instrument(level = "trace", skip_all, err)]
    async fn spawn_dayz(&self) -> Result<Child> {
        create_dir_all(&self.launch_params.data_path).await?;
        let data_path = canonicalize(&self.launch_params.data_path).await?;

        let mut server_binary = data_path.clone();
        server_binary.push("depots/223352/27258642/DayZServer");

        let mut permissions = tokio::fs::metadata(&server_binary).await?.permissions();
        use std::os::unix::fs::PermissionsExt as _;
        permissions.set_mode(permissions.mode() | 0o111);
        tokio::fs::set_permissions(&server_binary, permissions).await?;

        let mut command = Command::new(server_binary);
        command
            .current_dir(data_path)
            .arg(self.launch_params.config_filepath())
            .arg(format!("-port={}", self.launch_params.port))
            .arg(format!("-profiles={}", self.launch_params.profile_path()))
            .arg(format!("-mission={}", self.launch_params.mission_path()))
            .arg(format!("-doLogs={}", self.launch_params.do_logs))
            .arg(format!("-adminLog={}", self.launch_params.admin_logs))
            .arg(format!("-netLog={}", self.launch_params.net_logs))
            .arg(format!("-freezeCheck={}", self.launch_params.freeze_check))
            .arg(format!("-filePatching={}", self.launch_params.file_patching))
            .arg(format!("-BEpath={}", self.launch_params.battleye_path()))
            .arg(format!("-cpuCount={}", self.launch_params.cpu_count))
            .arg(format!("-limitFPS={}", self.launch_params.limit_fps))
            .arg(format!("-storage={}", self.launch_params.data_path));

        let server_mods: String = self.mods.iter().filter(|v| v.server_only).map(Mod::folder_name).join(";");
        if !server_mods.is_empty() {
            command.arg(format!("-serverMod={server_mods}"));
        }
        let client_mods: String = self.mods.iter().filter(|v| !v.server_only).map(Mod::folder_name).join(";");
        if !client_mods.is_empty() {
            command.arg(format!("-mod={client_mods}"));
        }

        command.stdin(Stdio::piped());
        Ok(spawn_with_log_pipes(&mut command)?)
    }
}

fn spawn_with_log_pipes(command: &mut Command) -> std::io::Result<Child> {
    command.stdout(Stdio::piped()).stderr(Stdio::piped());
    trace!(?command, "Spawning child from command");
    command.spawn()
}

async fn capture_output(mut child: Child, logs: &ServerLogs) -> Result<ExitStatus> {
    let stdout = child.stdout.take().context("DayZ stdout was not piped")?;
    let stderr = child.stderr.take().context("DayZ stderr was not piped")?;

    let (stdout_result, stderr_result) =
        tokio::join!(capture_log_lines(stdout, logs, "stdout"), capture_log_lines(stderr, logs, "stderr"));
    let status = child.wait().await?;
    stdout_result?;
    stderr_result?;
    Ok(status)
}

async fn capture_log_lines(pipe: impl AsyncRead + Unpin, logs: &ServerLogs, source: &str) -> Result<()> {
    let mut reader = BufReader::new(pipe);
    let mut bytes = Vec::new();
    while reader.read_until(b'\n', &mut bytes).await.with_context(|| format!("Failed to read DayZ {source}"))? != 0 {
        let line = bytes.strip_suffix(b"\n").map_or(bytes.as_slice(), |line| line.strip_suffix(b"\r").unwrap_or(line));
        let mut line = String::from_utf8_lossy(line);
        trace!(source, %line, "DayZ Server Log");

        if line.contains("Warning Message:") {
            line = Ansi::Yellow.bounded(line).into();
        };

        logs.write().await.push(line.into_owned());
        bytes.clear();
    }
    Ok(())
}

impl Singleton for Server {
    async fn get(db: &mut dyn Executor) -> toasty::Result<Self> {
        Server::get_by_id(db, Server::SINGLETON_ID).await
    }
}

impl Guard for Server {
    const REDIRECT_AVAILABLE: &str = "/setup/owner";
    const REDIRECT_UNAVAILABLE: &str = "/setup/server";

    async fn fetch_available(cx: &Cx) -> anyhow::Result<Self> {
        Server::fetch(cx).await.map_err(Into::into)
    }
}

fn handle_send_err<T>(err: &SendError<T>) {
    tracing::trace!("Failed to send watch channel message: {err:?}");
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::time::Duration;

    #[tokio::test]
    async fn captures_both_pipes_before_reporting_child_exit() -> Result<()> {
        let warning = format!("stderr: {}", "startup warning ".repeat(12));
        let mut command = Command::new("sh");
        command.args([
            "-c",
            r#"
                i=0
                while [ "$i" -lt 1024 ]; do
                    printf '%s\n' "$1" >&2
                    i=$((i + 1))
                done
                printf 'stdout\377\n'
                printf 'last stderr line' >&2
                exit 7
            "#,
            "capture-test",
            &warning,
        ]);
        let child = spawn_with_log_pipes(command.kill_on_drop(true))?;
        let logs = ServerLogs::default();
        let status = tokio::time::timeout(Duration::from_secs(5), capture_output(child, &logs)).await??;
        let lines = logs.read().await.page_after(0, 2000);

        assert_eq!(status.code(), Some(7));
        assert_eq!(lines.len(), 1026);
        assert_eq!(lines.iter().filter(|entry| entry.line == warning).count(), 1024);
        assert!(lines.iter().any(|entry| entry.line == "stdout\u{fffd}"));
        assert!(lines.iter().any(|entry| entry.line == "last stderr line"));
        Ok(())
    }
}
