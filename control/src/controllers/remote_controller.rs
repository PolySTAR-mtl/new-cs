use polystar_drivers::remote::Remote;
use time::Instant;

use input::{input::Input, input_state::InputState};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum RemoteStatus {
    Connected,
    Disconnected,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum RemoteEvent {
    FrameProcessed,
    InvalidFrame,
    Incomplete,
}

pub struct RemoteController {
    remote: Remote,
}

impl RemoteController {
    pub fn new(remote: Remote) -> Self {
        Self { remote }
    }

    pub fn handle_byte(&mut self, byte: u8, now: Instant) -> RemoteEvent {
        let is_frame_ready = self.remote.read(byte, now);
        if !is_frame_ready {
            return RemoteEvent::Incomplete;
        }

        if self.remote.parse_frame().is_err() {
            return RemoteEvent::InvalidFrame;
        }

        self.remote.update_inputs(now);

        RemoteEvent::FrameProcessed
    }

    pub fn watchdog(&mut self, now: Instant) -> RemoteStatus {
        self.remote.check_timeout(now);

        if self.remote.is_connected() {
            RemoteStatus::Connected
        } else {
            RemoteStatus::Disconnected
        }
    }

    pub fn get_inputs(&self) -> &[InputState; Input::COUNT] {
        self.remote.get_inputs()
    }
}
