use crate::download::{AnyReceiver, AnySender, Download, DownloadEvent, DownloadId, Downloader};
use anyhow::{Result, anyhow, bail};
use std::{collections::HashSet, process::Stdio};
use tokio::{
    fs::{canonicalize, create_dir_all},
    io::{AsyncBufReadExt as _, BufReader, Lines},
    process::{Child, ChildStdout, Command},
};
use topcoat::context::Cx;
use tracing::{info, instrument, trace};
use typed_builder::TypedBuilder;

#[derive(Debug, Clone, TypedBuilder)]
pub struct DepotAppDownload {
    app_id: u32,
    #[builder(setter(into))]
    steam_username: String,
    #[builder(setter(into))]
    current_dir: String,
    #[builder(default_code = "AnySender::new_broadcast()", setter(skip))]
    sender: AnySender<DownloadEvent>,
}

// Methods
impl DepotAppDownload {
    #[instrument(level = "info", name = "DepotAppDownload::start", skip_all, ret, err)]
    pub async fn start(&self, cx: &Cx) -> Result<()> {
        info!("Starting");

        let result = self.download_app().await;
        Download::register_download(cx, self.id(), result.is_ok()).await?;

        result
    }

    #[instrument(level = "debug", skip_all, err)]
    async fn download_app(&self) -> Result<()> {
        let (mut child, mut lines) = self.spawn_app_dl(false).await?;
        let mut depot_keys_remaining: HashSet<String> = HashSet::with_capacity(3);

        while let Some(line) = lines.next_line().await? {
            tracing::trace!(?line, "New line");

            // e.g. " 99.12% depots/223354/26220720/mpmissions/dayzOffline.sakhal/mapgroupdirt.xml"
            if line.contains("% depot") {
                let remaining = depot_keys_remaining.len();

                let mut split = line.trim_start().split(' ');
                let percent = split
                    .next()
                    .ok_or_else(|| anyhow!("no progress in line"))?
                    .replace("%", "")
                    .parse()
                    .map_err(|_| anyhow!("progress couldn't be parsed"))
                    .map(|v: f32| if v != 0f32 && remaining != 0 { v / remaining as f32 } else { 0f32 })?;

                self.sender.publish(DownloadEvent::Downloading {
                    current_file: split.next().ok_or(anyhow!("no file in line"))?.to_owned(),
                    percent,
                    downloaded_bytes: None,
                    downloaded_bytes_total: None,
                    has_extract_step: false,
                })?;
            }

            // e.g. "Got depot key for 223351 result: OK"
            if line.contains("Got depot key for") {
                depot_keys_remaining
                    .insert(line.split(' ').nth(4).ok_or(anyhow!("Unable to parse depot key"))?.to_string());
            }

            // e.g. "100.00% depots/223354/27117878/mpmissions/dayzOffline.sakhal/mapgroupdirt.xml"
            if line.starts_with("100.00% depots/") {
                let key = line
                    .split(' ')
                    .nth(1)
                    .ok_or(anyhow!("Unable to parse completed depot key"))?
                    .split('/')
                    .nth(1)
                    .ok_or(anyhow!("Unable to parse completed depot key from path"))?;
                depot_keys_remaining.remove(key);
            }

            if line.starts_with("Total downloaded:") {
                let mut split = line.trim_start().split(' ');
                let total: u64 = split
                    .nth(2)
                    .ok_or_else(|| anyhow!("no bytes in line part (a)"))?
                    .parse()
                    .map_err(|_| anyhow!("bytes couldn't be parsed (a)"))?;
                // let total_uncompressed: u64 = split.nth(5).ok_or_else(|| anyhow!("no bytes in line part (b)"))?.replace("(", "").parse().map_err(|_| anyhow!("bytes couldn't be parsed (b)"))?;

                self.sender
                    .publish(DownloadEvent::Completed { downloaded_bytes_total: (total != 0).then_some(total) })?;
            }
        }

        if !child.wait().await?.success() {
            const MESSAGE: &str = "Download finished but depot exited unsuccessfully";
            self.sender.publish(DownloadEvent::Failed { message: MESSAGE.to_string() })?;
            bail!("Failed depot download: {MESSAGE}");
        }
        Ok(())
    }

    #[instrument(level = "trace", skip_all, err)]
    async fn spawn_app_dl(&self, manifest_only: bool) -> Result<(Child, Lines<BufReader<ChildStdout>>)> {
        create_dir_all(&self.current_dir).await?;
        let path = canonicalize(crate::steam::DEPOT_BINARY_FILEPATH).await?;

        let mut command = Command::new(path);
        command
            .current_dir(&self.current_dir)
            .arg("-app")
            .arg(self.app_id.to_string())
            .arg("-username")
            .arg(&self.steam_username)
            .arg("-remember-password");
        if manifest_only {
            command.arg("-manifest-only");
        }
        command.stdin(Stdio::piped()).stdout(Stdio::piped());
        trace!(?command, "Spawning child from command");
        let mut child = command.spawn()?;

        let stdout = child.stdout.take().ok_or_else(|| anyhow!("Failed depot sign-in (internal error 0b)"))?;
        let lines = BufReader::new(stdout).lines();
        Ok((child, lines))
    }
}

impl Downloader for DepotAppDownload {
    fn id(&self) -> DownloadId {
        DownloadId::DepotApp { app_id: self.app_id }
    }

    fn subscribe(&self) -> AnyReceiver<DownloadEvent> {
        self.sender.subscribe()
    }

    fn start_bg(&self, cx: &Cx) {
        let cx = cx.clone();
        let depot = self.clone();
        tokio::spawn(async move { depot.start(&cx).await });
    }

    fn has_extract_step(&self) -> bool {
        false
    }

    fn name(&self) -> String {
        format!("App ID: {}", self.app_id)
    }
}
