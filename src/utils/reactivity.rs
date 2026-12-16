#[macro_export]
macro_rules! wait_any {
    ($($receiver:expr),+ $(,)?) => {
        tokio::select! {
            $(
                changed = $receiver.changed() => changed?,
            )+
        }
    };
}
