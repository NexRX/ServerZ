use super::{DownloadEvent, Downloader};
use crate::TMP_FOLDER;
use crate::download::{AnyReceiver, AnySender, Download, DownloadId, DownloadJobs};
use anyhow::{Result, bail};
use derive_more::{Deref, DerefMut};
use std::hash::{DefaultHasher, Hash as _, Hasher as _};
use std::os::unix::fs::PermissionsExt;
use std::{fmt::Debug, fs::File};
use std::{
    io::{ErrorKind, Read, Write},
    path::Path,
};
use stream_download::{StreamDownload, storage::temp::TempStorageProvider};
use tempfile::NamedTempFile;
use tokio::fs;
use tokio::{fs::create_dir_all, task::spawn_blocking};
use topcoat::context::{Cx, context};
use tracing::{debug, info, instrument};
use typed_builder::TypedBuilder;
use zip::ZipArchive;

#[derive(TypedBuilder)]
pub struct HttpDownloadOptions {
    #[builder(setter(into))]
    url: String,
    #[builder(setter(into))]
    target: String,
    #[builder(setter(into))]
    name: String,
    #[builder(setter(into))]
    total_download_bytes: u64,
    #[builder(default, setter(strip_option, into))]
    filename_in_archive: Option<String>,
    #[builder(default = true, setter(into))]
    remove_target: bool,
    #[builder(default = false, setter(into))]
    make_executable: bool,
}

#[derive(Clone)]
pub struct HttpDownload {
    url: String,
    target: String,
    pub name: String,
    total_download_bytes: u64,
    filename_in_archive: Option<String>,
    remove_target: bool,
    make_executable: bool,
    sender: AnySender<DownloadEvent>,
}

impl HttpDownload {
    pub fn options() -> HttpDownloadOptionsBuilder {
        HttpDownloadOptions::builder()
    }

    pub async fn build_options(cx: &Cx, options: impl Into<HttpDownloadOptions>) -> Self {
        let HttpDownloadOptions {
            url,
            target,
            name,
            total_download_bytes,
            filename_in_archive,
            remove_target,
            make_executable,
        } = options.into();

        let sender = context::<DownloadJobs>(cx).start(id_from_name(&name)).await;

        Self { url, target, name, total_download_bytes, filename_in_archive, remove_target, make_executable, sender }
    }
}

#[derive(Deref, DerefMut)]
struct Publisher {
    has_extract_step: bool,
    total_download_bytes: u64,
    #[deref]
    #[deref_mut]
    inner: AnySender<DownloadEvent>,
}

/// Methods
impl HttpDownload {
    #[instrument(level = "info", name = "HttpDownload::start", skip_all, fields(name = %self.name, url = %self.url), ret, err)]
    pub async fn start(self, cx: &Cx) -> Result<File> {
        info!("Starting");
        let id = self.id();

        let result = match self.filename_in_archive.as_ref() {
            Some(filename_in_archive) => self.start_with_extract(filename_in_archive).await,
            None => self.start_without_extract().await,
        };

        Download::register_download(cx, id, result.is_ok()).await?;

        result
    }

    async fn start_with_extract(&self, filename_in_archive: &str) -> Result<File> {
        let tmp_zip_file = download(&self.url, self.publisher()).await?;

        let archive = zip::ZipArchive::new(tmp_zip_file)?;
        let tmp_file = extract(archive, filename_in_archive, &self.target, self.publisher()).await?;

        self.persist(tmp_file).await
    }

    async fn start_without_extract(&self) -> Result<File> {
        let tmp_file = download(&self.url, self.publisher()).await?;
        self.persist(tmp_file).await
    }

    async fn persist(&self, tmp_file: NamedTempFile) -> Result<File> {
        if self.remove_target {
            remove_file(&self.target).await?;
        }
        if let Some(parent) = Path::new(&self.target).parent() {
            create_dir_all(parent).await?;
        }
        let file = tmp_file.persist(&self.target)?;
        if self.make_executable {
            make_executable(&self.target).await?;
        }

        Ok(file)
    }

    fn publisher(&self) -> Publisher {
        Publisher {
            has_extract_step: self.filename_in_archive.is_some(),
            total_download_bytes: self.total_download_bytes,
            inner: self.sender.clone(),
        }
    }
}

fn id_from_name(name: &str) -> DownloadId {
    let mut hasher = DefaultHasher::new();
    name.hash(&mut hasher);
    DownloadId::Http { hash: hasher.finish() }
}

impl Downloader for HttpDownload {
    fn id(&self) -> DownloadId {
        id_from_name(&self.name)
    }

    fn subscribe(&self) -> AnyReceiver<DownloadEvent> {
        self.sender.subscribe()
    }

    fn start_bg(&self, cx: &Cx) {
        let cx = cx.clone();
        let download = self.clone();
        tokio::spawn(async move { download.start(&cx).await });
    }

    fn has_extract_step(&self) -> bool {
        self.filename_in_archive.is_some()
    }

    fn name(&self) -> String {
        self.name.clone()
    }
}

#[instrument(level = "debug", skip(p), ret, err)]
async fn extract(
    mut archive: ZipArchive<NamedTempFile>,
    filename_in_archive: impl ToString + Debug,
    to: impl ToString + Debug,
    p: Publisher,
) -> Result<NamedTempFile> {
    let filename_in_archive = filename_in_archive.to_string();
    let to = to.to_string();

    let parent = Path::new(&to).parent().unwrap_or(Path::new(&to));
    create_dir_all(parent).await?;

    spawn_blocking(move || {
        debug!("Starting extract");
        let mut file = match archive.by_name(&filename_in_archive) {
            Ok(file) => file,
            Err(e) => {
                println!("File not found in archive");
                return Err(e.into());
            }
        };

        let total = file.size() as f32;
        let mut current: f32 = 0f32;

        let mut tmp_file = NamedTempFile::new_in(TMP_FOLDER)?;

        loop {
            let mut buf = [0u8; 1024];
            let bytes_read = file.read(&mut buf)?;
            current += bytes_read as f32;

            let percent = if total == 0.0 { 0.0 } else { (current / total) * 100.0 };

            let event = match bytes_read {
                0 => DownloadEvent::Completed { downloaded_bytes_total: Some(p.total_download_bytes) },
                _ => DownloadEvent::Extracting { percent, downloaded_bytes_total: Some(p.total_download_bytes) },
            };
            let _ = p.publish(event);

            if bytes_read == 0 {
                break;
            }

            tmp_file.write_all(&buf[0..bytes_read])?;
        }

        Ok::<NamedTempFile, anyhow::Error>(tmp_file)
    })
    .await?
}

#[instrument(level = "debug", skip_all, ret, err)]
async fn download(url: impl ToString + Debug, p: Publisher) -> Result<NamedTempFile> {
    let url = url.to_string();
    let filename = url.split('/').next_back().unwrap_or("File (Unknown Name)").to_owned();

    let mut reader =
        match StreamDownload::new_http(url.parse()?, TempStorageProvider::new(), stream_download::Settings::default())
            .await
        {
            Ok(reader) => reader,
            Err(err) => {
                bail!("Failed to start download: {err:?}");
            }
        };

    let download_file = spawn_blocking(move || {
        let mut tmp_file = NamedTempFile::new_in(TMP_FOLDER)?;
        let mut current: u64 = 0;
        loop {
            let mut buf = [0u8; 1024];
            let bytes_read = reader.read(&mut buf)?;
            current += bytes_read as u64;

            let percent = if p.total_download_bytes == 0 {
                0f32
            } else {
                (current as f32 / p.total_download_bytes as f32) * 100f32
            };

            let event = match bytes_read {
                0 if !p.has_extract_step => DownloadEvent::Completed { downloaded_bytes_total: Some(current) },
                _ => DownloadEvent::Downloading {
                    current_file: filename.clone(),
                    has_extract_step: p.has_extract_step,
                    percent,
                    downloaded_bytes: Some(current),
                    downloaded_bytes_total: Some(p.total_download_bytes),
                },
            };
            let _ = p.publish(event);

            if bytes_read == 0 {
                break;
            }

            tmp_file.write_all(&buf[0..bytes_read])?;
        }
        Ok::<NamedTempFile, std::io::Error>(tmp_file)
    })
    .await??;

    Ok(download_file)
}

#[instrument(level = "trace", skip_all, ret, err)]
pub async fn make_executable(path: impl AsRef<Path>) -> Result<()> {
    let path = path.as_ref();
    let mut perms = fs::metadata(path).await?.permissions();
    let current_mode = perms.mode();
    perms.set_mode(current_mode | 0o110); // Adds +x for user, group, and others
    fs::set_permissions(path, perms).await?;
    Ok(())
}

#[instrument(level = "trace", skip_all, ret, err)]
pub async fn remove_file(path: impl AsRef<Path>) -> Result<()> {
    if let Err(err) = tokio::fs::remove_file(path).await
        && err.kind() != ErrorKind::NotFound
    {
        bail!("Failed to remove file: {err:?}");
    }
    Ok(())
}
