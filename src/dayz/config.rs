use crate::{crypto::Secret, dayz::server::Server};
use core::fmt;
use derive_more::Eq;
use serde::{Serialize, ser};
use smart_default::SmartDefault;
use toasty::{Embed, Model};

/// DayZ dedicated server configuration.
#[derive(Debug, Clone, Model, SmartDefault, Serialize)]
#[serde(rename_all = "camelCase", default)]
pub struct ServerConfig {
    /// [General] Server name. (Serialized as hostname)
    #[key]
    #[default("EXAMPLE NAME".to_string())]
    #[serde(rename = "hostname")]
    pub name: String,

    /// [General] Description of the server. Gets displayed to users in the client server browser, max length 255 characters.
    /// Use `\\n` to insert a line break, e.g. `Line 1\\nLine 2` will be displayed on two lines.
    /// Example: `Vanilla, no mods needed\\n3rd person: OFF\\nDay 3h / night 1h (real time)\\nRestart every 8h\\n\\nDiscord: example.gg/abc`.
    #[default("Some description".to_string())]
    pub description: String,

    /// [General] Maximum amount of players.
    #[default(60)]
    pub max_players: u16,

    /// [General] Number of players concurrently processed during the login process.
    /// Should prevent massive performance drop during connection when a lot of people are connecting at the same time.
    #[default(5)]
    pub login_queue_concurrent_players: u32,

    /// [General] Maximum number of players that can wait in the login queue.
    #[default(255)]
    pub login_queue_max_players: u32,

    /// [General] Message of the day displayed in the in-game chat.
    #[default(vec!["Welcome to my DayZ Server.".to_string(), "I Hope you enjoy!".to_string()])]
    #[serde(rename = "motd[]")]
    pub motd: Vec<String>,

    /// [General] Time interval (in seconds) between each message of the day.
    #[default(1)]
    pub motd_interval: u32,

    /// [Security] Password to connect to the server.
    #[default(Secret::default())]
    pub password: Secret,

    /// [Security] Password to become a server admin.
    #[default(Secret::default())]
    pub password_admin: Secret,

    /// [Security] Enable/disable whitelist (value 0-1).
    #[default(ConfigFlag::Off)]
    pub enable_whitelist: ConfigFlag,

    /// [Security] Disables the usage of `ban.txt` (default: false).
    #[default(false)]
    pub disable_banlist: bool,

    /// [Security] Disables usage of `priority.txt` (default: false).
    #[default(false)]
    pub disable_prioritylist: bool,

    /// [Security] Verifies `.pbos` against `.bisign` files (only 2 is supported).
    #[default(2)]
    pub verify_signatures: u8,

    /// [Security] When enabled, the server will allow the connection only to clients with the same `.exe` revision as the server (value 0-1).
    #[default(ConfigFlag::On)]
    pub force_same_build: ConfigFlag,

    /// [Security] If set to 1, enables connection of clients with the `-filePatching` launch parameter enabled.
    #[default(ConfigFlag::On)]
    pub allow_file_patching: ConfigFlag,

    /// [Network] Voice over network codec quality, the higher the better (values 0-20).
    #[default(20)]
    pub von_codec_quality: u8,

    /// [Network] Defines Steam query port; should fix the issue with the server not being visible in the client server browser.
    #[default(2305)]
    pub steam_query_port: u16,

    /// [Network] Ping value in milliseconds from which the initial yellow ping warning is triggered.
    #[default(200)]
    pub ping_warning: u32,

    /// [Network] Ping value in milliseconds from which the red ping warning is triggered.
    #[default(250)]
    pub ping_critical: u32,

    /// [Network] Ping value in milliseconds from which a player is kicked from the server.
    #[default(300)]
    #[serde(rename = "MaxPing")]
    pub max_ping: u32,

    /// [Network] Forces the port clients connect with.
    #[default(2304)]
    pub client_port: u16,

    /// [Gameplay] Enable/disable voice over network (value 0-1).
    #[default(ConfigFlag::Off)]
    #[serde(rename = "disableVoN")]
    pub disable_von: ConfigFlag,

    /// [Gameplay] Toggles the 3rd person view for players (value 0-1).
    #[default(ConfigFlag::Off)]
    pub disable_3rd_person: ConfigFlag,

    /// [Gameplay] Toggles the cross-hair (value 0-1).
    #[default(ConfigFlag::Off)]
    pub disable_crosshair: ConfigFlag,

    /// [Network] Communication protocol used with game server (use only number 1).
    #[default(1)]
    pub guaranteed_updates: u8,

    /// [Gameplay] Initial in-game time of the server. `SystemTime` means the local time of the machine.
    /// Another possibility is to set the time to a value in `YYYY/MM/DD/HH/MM` format, e.g. `2015/4/8/17/23`.
    #[default("SystemTime".to_string())]
    pub server_time: String,

    /// [Gameplay] Accelerated time multiplier (0.1-64). At 24, time moves 24 times faster than normal and an entire day passes in one hour.
    #[default(1.0)]
    pub server_time_acceleration: f32,

    /// [Gameplay] Accelerated night time multiplier (0.1-64), also multiplied by `serverTimeAcceleration`.
    /// For example, if this is 4 and `serverTimeAcceleration` is 2, night time moves 8 times faster than normal and an entire night passes in 3 hours.
    #[default(1.0)]
    pub server_night_time_acceleration: f32,

    /// [Gameplay] Persistent time (value 0-1). The actual server time is saved to storage, so when active, the next server start will use the saved time value.
    #[default(ConfigFlag::Off)]
    pub server_time_persistent: ConfigFlag,

    /// [Gameplay] Respawn delay (in seconds) before the player is able to get a new character on the server when the previous one is dead.
    #[default(5)]
    pub respawn_time: u32,

    /// [Gameplay] Highest terrain render distance on the server (if higher than `viewDistance` in the DayZ client profile, the client-side parameter applies).
    #[default(1375)]
    pub default_visibility: u32,

    /// [Gameplay] Highest object render distance on the server (if higher than `preferredObjectViewDistance` in the DayZ client profile, the client-side parameter applies).
    #[default(1375)]
    pub default_object_view_distance: u32,

    /// [Gameplay] `0` for brighter night, `1` for darker night, `2` for Sakhal-specific lighting; if `enableCfgGameplayFile` is enabled, this is overridden by the `WorldsData::lightingConfig` value.
    #[default(LightingConfig::BrighterNights)]
    pub lighting_config: LightingConfig,

    /// [Gameplay] Disables personal light for all clients connected to the server.
    #[default(ConfigFlag::On)]
    pub disable_personal_light: ConfigFlag,

    /// [Gameplay] Set to 1 to disable damage/destruction of fences and watchtowers.
    #[default(ConfigFlag::Off)]
    pub disable_base_damage: ConfigFlag,

    /// [Gameplay] Set to 1 to disable damage/destruction of tents, barrels, wooden crates, and sea chests.
    #[default(ConfigFlag::Off)]
    pub disable_container_damage: ConfigFlag,

    /// [Gameplay] Set to 1 to disable the respawn dialog (new characters will spawn randomly).
    #[default(ConfigFlag::Off)]
    pub disable_respawn_dialog: ConfigFlag,

    /// [Gameplay] Alternative 3rd person toggle with the option of enabling it only while in a vehicle, added with 1.30 (`0` = disabled, `1` = enabled, `2` = enabled for vehicles only).
    #[default(ThirdPersonView::Enabled)]
    pub third_person_view: ThirdPersonView,

    /// [Gameplay] Mission to load on server startup. <MissionName>.<TerrainName>
    #[default("dayzOffline.chernarusplus".to_string())]
    #[serde(skip)] // needs special serialization
    pub mission: String,

    /// [Logs] Format for timestamps in the `.rpt` file (value `Full`/`Short`).
    #[default(TimestampFormat::Short)]
    #[serde(rename = "timeStampFormat")]
    pub time_stamp_format: TimestampFormat,

    /// [Logs] Logs the average server FPS (value in seconds); needs to have the `-doLogs` launch parameter active.
    #[default(60)]
    pub log_average_fps: u32,

    /// [Logs] Logs the server memory usage (value in seconds); needs to have the `-doLogs` launch parameter active.
    #[default(60)]
    pub log_memory: u32,

    /// [Logs] Logs the count of currently connected players (value in seconds); needs to have the `-doLogs` launch parameter active.
    #[default(60)]
    pub log_players: u32,

    /// [Logs] Saves the server console log to a file in the folder with the other server logs.
    #[default("server_console.log".to_string())]
    pub log_file: String,

    /// [Logs] `1` logs player hits only; `0` logs all hits (animals/infected).
    #[default(ConfigFlag::Off)]
    pub admin_log_player_hits_only: ConfigFlag,

    /// [Logs] `1` logs placement actions (traps, tents).
    #[default(ConfigFlag::Off)]
    pub admin_log_placement: ConfigFlag,

    /// [Logs] `1` logs basebuilding actions (build, dismantle, destroy).
    #[default(ConfigFlag::Off)]
    pub admin_log_build_actions: ConfigFlag,

    /// [Logs] `1` logs a periodic player list with position every 5 minutes.
    #[default(ConfigFlag::Off)]
    pub admin_log_player_list: ConfigFlag,

    /// [Network Bubble] Enables speedhack detection; values 1-10 (1 strict, 10 benevolent, can be float).
    #[default(1.0)]
    pub speedhack_detection: f32,

    /// [Network Bubble] Network bubble distance for spawning close objects with items in them (e.g. backpacks), in meters; default value if not set is 20.
    #[default(20)]
    pub network_range_close: u32,

    /// [Network Bubble] Network bubble distance for spawning (despawn +10%) near inventory item objects, in meters; default value if not set is 150.
    #[default(150)]
    pub network_range_near: u32,

    /// [Network Bubble] Network bubble distance for spawning (despawn +10%) far objects (other than inventory items), in meters; default value if not set is 1000.
    #[default(1000)]
    pub network_range_far: u32,

    /// [Network Bubble] Network bubble distance for spawning effects (currently only sound effects), in meters; default value if not set is 4000.
    #[default(4000)]
    pub network_range_distant_effect: u32,

    /// [Network Bubble] Maximum time a bubble can take to iterate in seconds before it is logged to the console.
    #[default(5)]
    pub network_object_batch_log_slow: u32,

    /// [Network Bubble] Enables a limiter for object creation based on bandwidth statistics.
    #[default(ConfigFlag::On)]
    pub network_object_batch_enforce_bandwidth_limits: ConfigFlag,

    /// [Network Bubble] Switches the method used to find the bandwidth usage of a connection.
    /// If set to 0, it uses the total actual data sent since the last server frame; if set to 1, it uses a crude estimation.
    #[default(ConfigFlag::Off)]
    pub network_object_batch_use_estimated_bandwidth: ConfigFlag,

    /// [Network Bubble] Determines if the bandwidth limit should be a factor of the maximum bandwidth that can be sent or a hard limit.
    /// The maximum bandwidth that can be sent fluctuates depending on demand in the system.
    #[default(ConfigFlag::On)]
    pub network_object_batch_use_dynamic_maximum_bandwidth: ConfigFlag,

    /// [Network Bubble] The actual bandwidth limit; could be a `[0,1]` value or a `[1,inf]` value depending on `networkObjectBatchUseDynamicMaximumBandwidth`.
    #[default(0.8)]
    pub network_object_batch_bandwidth_limit: f32,

    /// [Network Bubble] Number of objects in the create/destroy lists that are checked in a single server frame.
    #[default(1000)]
    pub network_object_batch_compute: u32,

    /// [Network Bubble] Maximum number of objects that can be sent for creation.
    #[default(10)]
    pub network_object_batch_send_create: u32,

    /// [Network Bubble] Maximum number of objects that can be sent for deletion.
    #[default(10)]
    pub network_object_batch_send_delete: u32,

    /// [Misc] DayZ server instance id, to identify the number of instances per box and their storage folders with persistence files.
    #[default(1)]
    pub instance_id: u32,

    /// [Misc] Checks if the persistence files are corrupted and replaces corrupted ones with empty ones (value 0-1).
    #[default(ConfigFlag::On)]
    pub storage_auto_fix: ConfigFlag,

    /// [Misc] Disables multi-account mitigation on consoles when true (default: false).
    #[default(false)]
    pub disable_multi_account_mitigation: bool,

    /// [Misc] Shows info about the character using a debug window in a corner of the screen (value 0-1).
    #[default(ConfigFlag::On)]
    pub enable_debug_monitor: ConfigFlag,

    /// [Misc] Sets the limit of how many players can be simulated per frame (for server performance gain).
    #[default(20)]
    pub simulated_players_batch: u32,

    /// [Misc] Enables multi-threaded processing of the server's replication system.
    /// The number of worker threads is derived by settings of jobsystem in `dayzSettings.xml` through the `maxcores` and `reservedcores` parameters (value 0-1).
    #[default(ConfigFlag::On)]
    pub multithreaded_replication: ConfigFlag,

    /// [Misc] Server FPS value under which the initial server FPS warning is triggered (minimum value is 11).
    #[default(15)]
    pub server_fps_warning: u32,

    /// [Misc] `1` enables shot validation; `0` disables it.
    #[default(ConfigFlag::On)]
    pub shot_validation: ConfigFlag,

    #[index]
    #[serde(skip)]
    pub server_id: u8,

    #[serde(skip)]
    #[belongs_to(key = server_id, references = id)]
    pub server: toasty::Deferred<Server>,
}

impl ServerConfig {
    pub fn to_cfg_string(&self) -> Result<String, DayZCfgSerializerError> {
        let mut s = DayZCfgSerializer {
            output: String::from("// This file is managed by ServerZ, do not edit manually\n"),
            depth: 0,
        };
        self.serialize(&mut s)?;
        s.serialize_missions_class(&self.mission)?;
        Ok(s.output)
    }
}

#[derive(Debug, Copy, Clone, Embed, Default, Eq, PartialEq, Serialize)]
#[serde(try_from = "u8", into = "u8")]
pub enum ConfigFlag {
    #[default]
    Off = 0,
    On = 1,
}

impl ConfigFlag {
    pub fn html_value(self) -> String {
        match self {
            ConfigFlag::Off => "false",
            ConfigFlag::On => "true",
        }
        .to_string()
    }
}

impl From<bool> for ConfigFlag {
    fn from(value: bool) -> Self {
        match value {
            true => Self::On,
            false => Self::Off,
        }
    }
}
impl From<ConfigFlag> for bool {
    fn from(value: ConfigFlag) -> Self {
        match value {
            ConfigFlag::On => true,
            ConfigFlag::Off => false,
        }
    }
}

impl From<ConfigFlag> for u8 {
    fn from(value: ConfigFlag) -> Self {
        value as u8
    }
}

impl TryFrom<u8> for ConfigFlag {
    type Error = String;

    fn try_from(value: u8) -> Result<Self, Self::Error> {
        match value {
            0 => Ok(Self::Off),
            1 => Ok(Self::On),
            _ => Err(format!("invalid config flag: {value}")),
        }
    }
}

#[derive(Debug, Copy, Clone, Embed, Default, Eq, PartialEq, Serialize)]
#[serde(try_from = "u8", into = "u8")]
pub enum LightingConfig {
    #[default]
    BrighterNights = 0,
    DarkerNights = 1,
    Sakhal = 2,
}

impl From<LightingConfig> for u8 {
    fn from(value: LightingConfig) -> Self {
        value as u8
    }
}

impl TryFrom<u8> for LightingConfig {
    type Error = String;

    fn try_from(value: u8) -> Result<Self, Self::Error> {
        match value {
            0 => Ok(Self::BrighterNights),
            1 => Ok(Self::DarkerNights),
            2 => Ok(Self::Sakhal),
            _ => Err(format!("invalid lighting config: {value}")),
        }
    }
}

#[derive(Debug, Copy, Clone, Embed, Default, Eq, PartialEq, Serialize)]
#[serde(try_from = "u8", into = "u8")]
pub enum ThirdPersonView {
    Disabled = 0,
    #[default]
    Enabled = 1,
    VehiclesOnly = 2,
}

impl From<ThirdPersonView> for u8 {
    fn from(value: ThirdPersonView) -> Self {
        value as u8
    }
}

impl TryFrom<u8> for ThirdPersonView {
    type Error = String;

    fn try_from(value: u8) -> Result<Self, Self::Error> {
        match value {
            0 => Ok(Self::Disabled),
            1 => Ok(Self::Enabled),
            2 => Ok(Self::VehiclesOnly),
            _ => Err(format!("invalid third-person view setting: {value}")),
        }
    }
}

#[derive(Debug, Copy, Clone, Embed, Default, Eq, PartialEq, Serialize)]
pub enum TimestampFormat {
    Full,
    #[default]
    Short,
}

// ------ Serialization Logic ------

#[derive(Debug, Eq, PartialEq)]
pub struct DayZCfgSerializerError(pub String);
impl fmt::Display for DayZCfgSerializerError {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        f.write_str(&self.0)
    }
}
impl std::error::Error for DayZCfgSerializerError {}
impl ser::Error for DayZCfgSerializerError {
    fn custom<T: fmt::Display>(msg: T) -> Self {
        DayZCfgSerializerError(msg.to_string())
    }
}

pub struct DayZCfgSerializer {
    output: String,
    depth: usize,
}

impl DayZCfgSerializer {
    fn serialize_missions_class(&mut self, template: &str) -> Result<(), DayZCfgSerializerError> {
        self.output.push_str("class Missions\n{\n\tclass DayZ\n\t{\n\t\ttemplate = ");
        ser::Serializer::serialize_str(&mut *self, template)?;
        self.output.push_str(";\n\t};\n};\n");
        Ok(())
    }

    fn begin(&mut self) {
        if self.depth > 0 {
            self.output.push('{');
        }
        self.depth += 1;
    }
    fn end(&mut self) {
        self.depth -= 1;
        if self.depth > 0 {
            self.output.push('}');
        }
    }
    fn entry_prefix(&mut self) {
        if self.depth > 1 && !self.output.ends_with('{') {
            self.output.push_str(", ");
        }
    }
    fn entry_suffix(&mut self) {
        if self.depth == 1 {
            self.output.push_str(";\n");
        } // top level: one entry per line
    }
}

macro_rules! via_to_string {
    ($($method:ident: $ty:ty),* $(,)?) => {$(
        fn $method(self, v: $ty) -> Result<(), Self::Error> {
            self.output.push_str(&v.to_string());
            Ok(())
        }
    )*};
}

impl ser::Serializer for &mut DayZCfgSerializer {
    type Ok = ();
    type Error = DayZCfgSerializerError;

    type SerializeSeq = Self;
    type SerializeTuple = Self;
    type SerializeTupleStruct = Self;
    type SerializeMap = Self;
    type SerializeStruct = Self;
    // Not supported by this format: Impossible is a ready-made placeholder
    type SerializeTupleVariant = ser::Impossible<(), Self::Error>;
    type SerializeStructVariant = ser::Impossible<(), Self::Error>;

    via_to_string! {
        serialize_bool: bool,
        serialize_i8: i8, serialize_i16: i16, serialize_i32: i32, serialize_i64: i64,
        serialize_u8: u8, serialize_u16: u16, serialize_u32: u32, serialize_u64: u64,
        serialize_f32: f32, serialize_f64: f64,
    }

    fn serialize_char(self, v: char) -> Result<(), Self::Error> {
        self.serialize_str(&v.to_string())
    }

    fn serialize_str(self, v: &str) -> Result<(), Self::Error> {
        self.output.push_str(&format!("{:?}", v)); // quoted + escaped
        Ok(())
    }

    fn serialize_bytes(self, _: &[u8]) -> Result<(), Self::Error> {
        Err(ser::Error::custom("bytes not supported"))
    }

    fn serialize_none(self) -> Result<(), Self::Error> {
        self.output.push_str("null");
        Ok(())
    }
    fn serialize_some<T: ?Sized + Serialize>(self, v: &T) -> Result<(), Self::Error> {
        v.serialize(self)
    }
    fn serialize_unit(self) -> Result<(), Self::Error> {
        self.serialize_none()
    }
    fn serialize_unit_struct(self, _: &'static str) -> Result<(), Self::Error> {
        self.serialize_none()
    }

    // Enums: unit variants become their name as a string
    fn serialize_unit_variant(self, _: &'static str, _: u32, variant: &'static str) -> Result<(), Self::Error> {
        self.serialize_str(variant)
    }
    fn serialize_newtype_struct<T: ?Sized + Serialize>(self, _: &'static str, v: &T) -> Result<(), Self::Error> {
        v.serialize(self)
    }
    fn serialize_newtype_variant<T: ?Sized + Serialize>(
        self,
        _: &'static str,
        _: u32,
        _: &'static str,
        _: &T,
    ) -> Result<(), Self::Error> {
        Err(ser::Error::custom("newtype variants not supported"))
    }

    // Compound types
    fn serialize_seq(self, _len: Option<usize>) -> Result<Self, Self::Error> {
        self.output.push('{');
        self.depth += 1;
        Ok(self)
    }
    fn serialize_tuple(self, len: usize) -> Result<Self, Self::Error> {
        self.serialize_seq(Some(len))
    }
    fn serialize_tuple_struct(self, _: &'static str, len: usize) -> Result<Self, Self::Error> {
        self.serialize_seq(Some(len))
    }
    fn serialize_tuple_variant(
        self,
        _: &'static str,
        _: u32,
        _: &'static str,
        _: usize,
    ) -> Result<Self::SerializeTupleVariant, Self::Error> {
        Err(ser::Error::custom("tuple variants not supported"))
    }
    fn serialize_map(self, _len: Option<usize>) -> Result<Self, Self::Error> {
        self.begin();
        Ok(self)
    }
    fn serialize_struct(self, _: &'static str, _len: usize) -> Result<Self, Self::Error> {
        self.begin();
        Ok(self)
    }
    fn serialize_struct_variant(
        self,
        _: &'static str,
        _: u32,
        _: &'static str,
        _: usize,
    ) -> Result<Self::SerializeStructVariant, Self::Error> {
        Err(ser::Error::custom("struct variants not supported"))
    }
}

impl ser::SerializeSeq for &mut DayZCfgSerializer {
    type Ok = ();
    type Error = DayZCfgSerializerError;
    fn serialize_element<T: ?Sized + Serialize>(&mut self, v: &T) -> Result<(), Self::Error> {
        if !self.output.ends_with('{') {
            self.output.push_str(", ");
        }
        v.serialize(&mut **self)
    }
    fn end(self) -> Result<(), Self::Error> {
        self.depth -= 1;
        self.output.push('}');
        Ok(())
    }
}

impl ser::SerializeTuple for &mut DayZCfgSerializer {
    type Ok = ();
    type Error = DayZCfgSerializerError;
    fn serialize_element<T: ?Sized + Serialize>(&mut self, v: &T) -> Result<(), Self::Error> {
        ser::SerializeSeq::serialize_element(self, v)
    }
    fn end(self) -> Result<(), Self::Error> {
        ser::SerializeSeq::end(self)
    }
}

impl ser::SerializeTupleStruct for &mut DayZCfgSerializer {
    type Ok = ();
    type Error = DayZCfgSerializerError;
    fn serialize_field<T: ?Sized + Serialize>(&mut self, v: &T) -> Result<(), Self::Error> {
        ser::SerializeSeq::serialize_element(self, v)
    }
    fn end(self) -> Result<(), Self::Error> {
        ser::SerializeSeq::end(self)
    }
}

impl ser::SerializeMap for &mut DayZCfgSerializer {
    type Ok = ();
    type Error = DayZCfgSerializerError;
    fn serialize_key<T: ?Sized + Serialize>(&mut self, key: &T) -> Result<(), Self::Error> {
        self.entry_prefix();
        key.serialize(&mut **self)?;
        self.output.push_str(" = ");
        Ok(())
    }
    fn serialize_value<T: ?Sized + Serialize>(&mut self, v: &T) -> Result<(), Self::Error> {
        v.serialize(&mut **self)?;
        self.entry_suffix();
        Ok(())
    }
    fn end(self) -> Result<(), Self::Error> {
        self.end();
        Ok(())
    }
}

impl ser::SerializeStruct for &mut DayZCfgSerializer {
    type Ok = ();
    type Error = DayZCfgSerializerError;
    fn serialize_field<T: ?Sized + Serialize>(&mut self, key: &'static str, v: &T) -> Result<(), Self::Error> {
        self.entry_prefix();
        self.output.push_str(key);
        self.output.push_str(" = ");
        v.serialize(&mut **self)?;
        self.entry_suffix();
        Ok(())
    }
    fn end(self) -> Result<(), Self::Error> {
        self.end();
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::ServerConfig;
    use pretty_assertions::assert_eq;

    #[test]
    fn default_matches_cfg_format() {
        const DEFAULT_CFG: &str = r#"// This file is managed by ServerZ, do not edit manually
hostname = "EXAMPLE NAME";
description = "Some description";
maxPlayers = 60;
disableVoN = 0;
loginQueueConcurrentPlayers = 5;
loginQueueMaxPlayers = 255;
motd[] = {"Welcome to my DayZ Server.", "I Hope you enjoy!"};
motdInterval = 1;
password = "";
passwordAdmin = "";
enableWhitelist = 0;
disableBanlist = false;
disablePrioritylist = false;
verifySignatures = 2;
forceSameBuild = 1;
allowFilePatching = 1;
vonCodecQuality = 20;
steamQueryPort = 2305;
pingWarning = 200;
pingCritical = 250;
MaxPing = 300;
clientPort = 2304;
disable3rdPerson = 0;
disableCrosshair = 0;
serverTime = "SystemTime";
serverTimeAcceleration = 1;
serverNightTimeAcceleration = 1;
serverTimePersistent = 0;
respawnTime = 5;
defaultVisibility = 1375;
defaultObjectViewDistance = 1375;
lightingConfig = 0;
disablePersonalLight = 1;
disableBaseDamage = 0;
disableContainerDamage = 0;
disableRespawnDialog = 0;
thirdPersonView = 1;
guaranteedUpdates = 1;
instanceId = 1;
storageAutoFix = 1;
disableMultiAccountMitigation = false;
enableDebugMonitor = 1;
simulatedPlayersBatch = 20;
multithreadedReplication = 1;
serverFpsWarning = 15;
shotValidation = 1;
timeStampFormat = "Short";
logAverageFps = 60;
logMemory = 60;
logPlayers = 60;
logFile = "server_console.log";
adminLogPlayerHitsOnly = 0;
adminLogPlacement = 0;
adminLogBuildActions = 0;
adminLogPlayerList = 0;
speedhackDetection = 1;
networkRangeClose = 20;
networkRangeNear = 150;
networkRangeFar = 1000;
networkRangeDistantEffect = 4000;
networkObjectBatchLogSlow = 5;
networkObjectBatchEnforceBandwidthLimits = 1;
networkObjectBatchUseEstimatedBandwidth = 0;
networkObjectBatchUseDynamicMaximumBandwidth = 1;
networkObjectBatchBandwidthLimit = 0.8;
networkObjectBatchCompute = 1000;
networkObjectBatchSendCreate = 10;
networkObjectBatchSendDelete = 10;
class Missions
{
	class DayZ
	{
		template = "dayzOffline.chernarusplus";
	};
};
"#;
        let cfg = ServerConfig::default().to_cfg_string();
        assert_eq!(Ok(DEFAULT_CFG), cfg.as_deref());
    }
}
