use crate::{DATA_FOLDER, dayz::server::Server, db::Singleton};
use constcat::concat;
use jiff::Timestamp;
use toasty::{Executor, Model};

// pub const DEFAULT_SERVER_QUERY_PORT: u16 = 27016;
pub const DEFAULT_SERVER_PORT: u16 = 2302;
pub const DEFAULT_DO_LOGS: bool = true;
pub const DEFAULT_ADMIN_LOGS: bool = true;
pub const DEFAULT_NET_LOGS: bool = true;
pub const DEFAULT_FREEZE_CHECK: bool = true;
pub const DEFAULT_FILE_PATCHING: bool = true;
pub const DEFAULT_LIMIT_FPS: u16 = 120;

// these are relative to the server
pub const SERVER_PROFILE_RELATIVE_PATH: &str = "profile";
pub const SERVER_CONFIG_RELATIVE_PATH: &str = "serverDZ.cfg";
pub const SERVER_MISSION_RELATIVE_PATH: &str = "mpmissions/dayzOffline.chernarusplus";
pub const SERVER_BATTLEYE_RELATIVE_PATH: &str = "battleye";

pub const DEFAULT_SERVER_PATH: &str = concat!(DATA_FOLDER, "/server");

/// Modelled after [launch parameters](https://community.bistudio.com/wiki/DayZ:Server_Configuration#Launch_Parameters)
#[derive(Debug, Clone, Model)]
pub struct LaunchParams {
    #[key]
    #[default(LaunchParams::SINGLETON_ID)]
    pub id: u8,
    #[auto]
    pub created_at: Timestamp,
    #[auto]
    pub updated_at: Timestamp,
    /// Path containing all data specific to the server
    #[default(DEFAULT_SERVER_PATH.to_string())]
    pub data_path: String,
    /// Port to have dedicated server listen on
    #[default(DEFAULT_SERVER_PORT)]
    pub port: u16,
    /// Sets the number of logical CPU cores to use for parallel tasks processing. It should be less or equal than the numbers of available cores.
    #[default(default_cpus())]
    pub cpu_count: u16,
    /// Enables all log messages in the server RPT file
    #[default(DEFAULT_DO_LOGS)]
    pub do_logs: bool,
    /// Enables the admin log
    #[default(DEFAULT_ADMIN_LOGS)]
    pub admin_logs: bool,
    /// Enables the network traffic logging
    #[default(DEFAULT_NET_LOGS)]
    pub net_logs: bool,
    /// Stops the server when frozen for more than 5 min and create a dump file
    #[default(DEFAULT_FREEZE_CHECK)]
    pub freeze_check: bool,
    /// Ensures that only PBOs are loaded and NO unpacked data.
    #[default(DEFAULT_FILE_PATCHING)]
    pub file_patching: bool,
    /// Limits server FPS to specified value (current max is 200) to lower CPU usage of low population servers.
    #[default(DEFAULT_LIMIT_FPS)]
    pub limit_fps: u16,
    /// Defines custom root folder for storage location.
    #[default(Option::<String>::None)]
    pub storage_path: Option<String>,

    #[index]
    pub server_id: u8,
    #[belongs_to(key = server_id, references = id)]
    pub server: toasty::Deferred<Server>,
}

impl LaunchParams {
    pub fn data_path_abs(&self) -> String {
        let path = std::path::Path::new(&self.data_path);
        let abs = if path.is_absolute() {
            path.to_path_buf()
        } else {
            std::env::current_dir().expect("Failed to get current working directory").join(path)
        };
        abs.to_string_lossy().into_owned()
    }

    pub fn profile_path_abs(&self) -> String {
        format!("{}/{}", self.data_path_abs(), SERVER_PROFILE_RELATIVE_PATH)
    }

    pub fn config_filepath_abs(&self) -> String {
        format!("{}/{}", self.data_path_abs(), SERVER_CONFIG_RELATIVE_PATH)
    }

    pub fn mission_path_abs(&self) -> String {
        format!("{}/{}", self.data_path_abs(), SERVER_MISSION_RELATIVE_PATH)
    }

    pub fn battleye_path_abs(&self) -> String {
        format!("{}/{}", self.data_path_abs(), SERVER_BATTLEYE_RELATIVE_PATH)
    }

    pub const fn profile_path_rel(&self) -> &'static str {
        SERVER_PROFILE_RELATIVE_PATH
    }

    pub const fn config_filepath_rel(&self) -> &'static str {
        SERVER_CONFIG_RELATIVE_PATH
    }

    pub const fn mission_path_rel(&self) -> &'static str {
        SERVER_MISSION_RELATIVE_PATH
    }

    pub const fn battleye_path_rel(&self) -> &'static str {
        SERVER_BATTLEYE_RELATIVE_PATH
    }
}

impl Singleton for LaunchParams {
    async fn get(db: &mut dyn Executor) -> toasty::Result<Self> {
        Self::get_by_id(db, Self::SINGLETON_ID).await
    }
}

pub fn default_cpus() -> u16 {
    std::thread::available_parallelism().map(|v| v.get() as u16).unwrap_or(1)
}
