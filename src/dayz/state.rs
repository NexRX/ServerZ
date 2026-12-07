use reactive_stores::Store;

#[derive(Store)]
pub struct ServerState {
    pub installed: bool,
    pub running: bool,
}
