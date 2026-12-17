use derive_more::{Deref, DerefMut};
use serde::{Deserialize, Serialize};
use std::collections::VecDeque;
use tokio::sync::{
    RwLock,
    broadcast::{Receiver, Sender},
};

#[derive(Debug, Deref, DerefMut)]
pub struct ServerLogs(RwLock<LogStore>);

impl Default for ServerLogs {
    fn default() -> Self {
        Self(RwLock::new(LogStore::new()))
    }
}

#[derive(Debug)]
pub struct LogStore {
    lines: LogBuffer,
    sender: Sender<LogLine>,
}

impl LogStore {
    pub fn new() -> Self {
        Self { lines: LogBuffer::new(), sender: Sender::new(LogBuffer::DEFAULT_MAX_LINES) }
    }

    /// Pushes new logs to the store and subscribers
    pub fn push(&mut self, line: String) {
        // The line is stored even when there are no live broadcast subscribers.
        let _ = self.sender.send(LogLine { seq_id: self.lines.push(line.clone()), line });
    }

    pub fn sender(&self) -> &Sender<LogLine> {
        &self.sender
    }

    pub fn subscribe(&self) -> Receiver<LogLine> {
        self.sender.subscribe()
    }

    pub fn page_latest(&self, limit: usize) -> Vec<LogLine> {
        let latest_seq_id = self.lines.latest_seq_id;

        self.lines.page_before(latest_seq_id + 1, limit).into_iter().cloned().collect()
    }

    pub fn page_after(&self, after_seq_id: usize, limit: usize) -> Vec<LogLine> {
        self.lines.page_after(after_seq_id, limit).into_iter().cloned().collect()
    }
}

#[derive(Debug, Clone, Deref)]
pub struct LogBuffer {
    max_lines: usize,
    latest_seq_id: usize,
    #[deref]
    lines: VecDeque<LogLine>,
}

impl LogBuffer {
    pub const DEFAULT_MAX_LINES: usize = 10000;

    pub fn new() -> Self {
        let mut lines = VecDeque::with_capacity(Self::DEFAULT_MAX_LINES);
        lines.push_back(LogLine::default());

        Self { max_lines: Self::DEFAULT_MAX_LINES, latest_seq_id: 0, lines }
    }

    pub fn push(&mut self, line: String) -> usize {
        if self.latest_seq_id == usize::MAX {
            self.reset(line);
            return 0;
        };

        while self.lines.len() + 1 > self.max_lines {
            self.lines.pop_front();
        }

        self.latest_seq_id += 1;
        self.lines.push_back(LogLine { seq_id: self.latest_seq_id, line });
        self.latest_seq_id
    }

    pub fn page_before(&self, before_seq_id: usize, limit: usize) -> Vec<&LogLine> {
        let Some(oldest_seq_id) = self.lines.front().map(|line| line.seq_id) else {
            return Vec::new();
        };

        let end = before_seq_id.saturating_sub(oldest_seq_id).min(self.lines.len());
        let start = end.saturating_sub(limit);

        self.lines.range(start..end).collect()
    }

    pub fn page_after(&self, after_seq_id: usize, limit: usize) -> Vec<&LogLine> {
        self.lines.iter().filter(|line| line.seq_id > after_seq_id).take(limit).collect()
    }

    fn reset(&mut self, line: String) {
        self.latest_seq_id = 0;
        self.lines.push_back(LogLine { seq_id: 0, line });
    }
}

#[derive(Debug, Clone, Deref, Default, Serialize, Deserialize)]
pub struct LogLine {
    pub seq_id: usize,
    #[deref]
    pub line: String,
}
