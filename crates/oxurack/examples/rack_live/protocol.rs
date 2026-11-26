use std::collections::BTreeMap;
use std::fmt;

use serde::{Deserialize, Serialize};

use super::scope_live::ScopeUpdate;

pub(super) const PROTOCOL_VERSION: u16 = 3;
pub(super) const MAX_DATA_FRAME: usize = 131_072;
pub(super) const MAX_CONTROL_FRAME: usize = 4_096;
pub(super) const MAX_INPUT_LINE: usize = 8_192;
pub(super) const MAX_REPLY_TEXT: usize = 16_384;
pub(super) const MAX_REASON: usize = 1_024;
pub(super) const RETAINED_OUTCOMES: usize = 32;

const TRUNCATION_MARKER: &str = "…";

struct BoundedFormatter {
    value: String,
    limit: usize,
    truncated: bool,
}

impl fmt::Write for BoundedFormatter {
    fn write_str(&mut self, text: &str) -> fmt::Result {
        let content_limit = self.limit.saturating_sub(TRUNCATION_MARKER.len());
        let remaining = content_limit.saturating_sub(self.value.len());
        if text.len() <= remaining {
            self.value.push_str(text);
            return Ok(());
        }
        let mut end = remaining.min(text.len());
        while !text.is_char_boundary(end) {
            end -= 1;
        }
        self.value.push_str(&text[..end]);
        self.truncated = true;
        Err(fmt::Error)
    }
}

impl BoundedFormatter {
    fn finish(mut self) -> String {
        if self.truncated {
            self.value.push_str(TRUNCATION_MARKER);
        }
        self.value
    }
}

pub(super) fn bounded_format(arguments: fmt::Arguments<'_>, limit: usize) -> String {
    let mut formatter = BoundedFormatter {
        value: String::new(),
        limit,
        truncated: false,
    };
    let _ = fmt::write(&mut formatter, arguments);
    formatter.finish()
}

pub(super) fn bounded_text(text: &str, limit: usize) -> String {
    bounded_format(format_args!("{text}"), limit)
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize)]
#[serde(transparent)]
pub(super) struct FrontendRequestId(pub(super) u64);

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub(super) enum ReplyStatus {
    Ok,
    Rejected,
    Error,
    CancelledBeforeExecution,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub(super) enum ExecutionDisposition {
    NotStarted,
    Completed,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(tag = "type", rename_all = "snake_case")]
pub(super) enum DataMessage {
    Ready {
        version: u16,
        process_id: u32,
        mode: FrontendMode,
    },
    Request {
        id: FrontendRequestId,
        line: String,
    },
    InputRejected {
        id: FrontendRequestId,
        reason: String,
    },
    Notice {
        text: String,
    },
    Protected {
        id: FrontendRequestId,
        status: ReplyStatus,
        disposition: ExecutionDisposition,
        text: String,
        scope_fence: Option<ScopeUpdate>,
    },
    ScopeUpdate {
        update: ScopeUpdate,
    },
    WatchPage {
        from: u64,
        through: u64,
        omitted: Option<(u64, u64)>,
        text: String,
    },
    Snapshot {
        generation: u64,
        commands: Vec<String>,
        modules: Vec<ModuleRow>,
        cables: Vec<CableRow>,
        notes: Vec<NoteRow>,
        truncated: bool,
    },
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub(super) struct ModuleRow {
    pub(super) name: String,
    pub(super) kind: String,
    pub(super) parameters: Vec<String>,
    pub(super) inputs: Vec<String>,
    pub(super) outputs: Vec<String>,
    pub(super) scope_ports: Vec<String>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub(super) struct CableRow {
    pub(super) source_module: String,
    pub(super) source_port: String,
    pub(super) target_module: String,
    pub(super) target_port: String,
    pub(super) occurrence: usize,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub(super) struct NoteRow {
    pub(super) id: u64,
    pub(super) active: bool,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, clap::ValueEnum)]
#[serde(rename_all = "snake_case")]
#[value(rename_all = "snake_case")]
pub(super) enum FrontendMode {
    Tty,
    Pipe,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(tag = "type", rename_all = "snake_case")]
pub(super) enum ControlMessage {
    Hello {
        version: u16,
        process_id: u32,
        mode: FrontendMode,
    },
    InitialCredits {
        count: u8,
    },
    PaintAck {
        id: FrontendRequestId,
    },
    RenderProgress {
        epoch: u64,
    },
    WatchAck,
    Cancel {
        reason: String,
    },
    StopAdmission,
    Shutdown,
    Fatal {
        reason: String,
    },
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub(super) struct FrameError(&'static str);

impl fmt::Display for FrameError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(self.0)
    }
}

impl std::error::Error for FrameError {}

/// A length-prefixed JSON decoder. It validates the advertised size before
/// reserving payload storage and can return several complete frames per read.
#[derive(Debug)]
pub(super) struct FrameDecoder {
    header: [u8; 4],
    header_len: usize,
    payload: Vec<u8>,
    expected: Option<usize>,
    maximum: usize,
}

impl FrameDecoder {
    pub(super) fn new(maximum: usize) -> Self {
        Self {
            header: [0; 4],
            header_len: 0,
            payload: Vec::new(),
            expected: None,
            maximum,
        }
    }

    pub(super) fn push<T: for<'de> Deserialize<'de>>(
        &mut self,
        mut bytes: &[u8],
    ) -> Result<Vec<T>, FrameError> {
        let mut decoded = Vec::new();
        while !bytes.is_empty() {
            if self.expected.is_none() {
                let take = (4 - self.header_len).min(bytes.len());
                self.header[self.header_len..self.header_len + take]
                    .copy_from_slice(&bytes[..take]);
                self.header_len += take;
                bytes = &bytes[take..];
                if self.header_len < 4 {
                    continue;
                }
                let length = u32::from_be_bytes(self.header) as usize;
                if length == 0 {
                    return Err(FrameError("zero-length frame"));
                }
                if length > self.maximum {
                    return Err(FrameError("frame exceeds configured limit"));
                }
                self.payload.clear();
                self.payload.reserve(length);
                self.expected = Some(length);
            }

            let expected = self.expected.expect("set after a validated header");
            let remaining = expected - self.payload.len();
            let take = remaining.min(bytes.len());
            self.payload.extend_from_slice(&bytes[..take]);
            bytes = &bytes[take..];
            if self.payload.len() == expected {
                let value = serde_json::from_slice(&self.payload)
                    .map_err(|_| FrameError("invalid UTF-8 or JSON frame"))?;
                decoded.push(value);
                self.header_len = 0;
                self.expected = None;
                self.payload.clear();
            }
        }
        Ok(decoded)
    }

    pub(super) fn finish(&self) -> Result<(), FrameError> {
        if self.header_len == 0 && self.expected.is_none() {
            Ok(())
        } else {
            Err(FrameError("truncated frame at EOF"))
        }
    }
}

pub(super) fn encode_frame<T: Serialize>(value: &T, maximum: usize) -> Result<Vec<u8>, FrameError> {
    let payload = serde_json::to_vec(value).map_err(|_| FrameError("JSON encoding failed"))?;
    if payload.is_empty() || payload.len() > maximum || payload.len() > u32::MAX as usize {
        return Err(FrameError("encoded frame exceeds configured limit"));
    }
    let mut frame = Vec::with_capacity(4 + payload.len());
    frame.extend_from_slice(&(payload.len() as u32).to_be_bytes());
    frame.extend_from_slice(&payload);
    Ok(frame)
}

#[derive(Debug, Clone, PartialEq, Eq)]
struct RetainedOutcome {
    retained: bool,
    published: bool,
    outcome: DataMessage,
}

/// Parent-owned capacity accounting. Retention reserves bounded storage;
/// publication is recorded only after the complete frame is written. Replayed
/// old ACKs are idempotent and never release an additional credit.
#[derive(Debug, Default)]
pub(super) struct OutcomeCredits {
    next_id: u64,
    slots: BTreeMap<FrontendRequestId, RetainedOutcome>,
}

impl OutcomeCredits {
    pub(super) fn admit(&mut self) -> Result<FrontendRequestId, FrameError> {
        if self.slots.len() == RETAINED_OUTCOMES {
            return Err(FrameError("all protected outcome credits are retained"));
        }
        let id = FrontendRequestId(
            self.next_id
                .checked_add(1)
                .ok_or(FrameError("frontend request identifier exhausted"))?,
        );
        self.slots.insert(
            id,
            RetainedOutcome {
                retained: false,
                published: false,
                outcome: DataMessage::Protected {
                    id,
                    status: ReplyStatus::Error,
                    disposition: ExecutionDisposition::NotStarted,
                    text: String::new(),
                    scope_fence: None,
                },
            },
        );
        self.next_id = id.0;
        Ok(id)
    }

    pub(super) fn admit_expected(&mut self, expected: FrontendRequestId) -> Result<(), FrameError> {
        let reserved = self.admit()?;
        if reserved != expected {
            return Err(FrameError(
                "child request identifier did not match parent reservation",
            ));
        }
        Ok(())
    }

    pub(super) fn retain(&mut self, outcome: DataMessage) -> Result<(), FrameError> {
        let DataMessage::Protected {
            id,
            ref text,
            ref scope_fence,
            ..
        } = outcome
        else {
            return Err(FrameError("only protected outcomes use credits"));
        };
        if text.len() > MAX_REPLY_TEXT {
            return Err(FrameError("protected reply text exceeds limit"));
        }
        if scope_fence.is_some()
            && serde_json::to_vec(&outcome).is_ok_and(|bytes| bytes.len() > MAX_REPLY_TEXT)
        {
            return Err(FrameError(
                "protected reply and Scope fence exceed serialized limit",
            ));
        }
        let slot = self
            .slots
            .get_mut(&id)
            .ok_or(FrameError("outcome has no reserved credit"))?;
        if slot.retained {
            return Err(FrameError("outcome was already retained"));
        }
        slot.outcome = outcome;
        slot.retained = true;
        Ok(())
    }

    pub(super) fn mark_published(&mut self, id: FrontendRequestId) -> Result<(), FrameError> {
        let slot = self
            .slots
            .get_mut(&id)
            .ok_or(FrameError("published outcome has no reserved credit"))?;
        if !slot.retained {
            return Err(FrameError("outcome was published before retention"));
        }
        if slot.published {
            return Err(FrameError("outcome was published more than once"));
        }
        slot.published = true;
        Ok(())
    }

    pub(super) fn acknowledge(&mut self, id: FrontendRequestId) -> Result<bool, FrameError> {
        let Some(slot) = self.slots.get(&id) else {
            if id.0 != 0 && id.0 <= self.next_id {
                return Ok(false);
            }
            return Err(FrameError("ACK refers to an unknown or future request"));
        };
        if !slot.published {
            return Err(FrameError("ACK arrived before outcome publication"));
        }
        self.slots.remove(&id);
        Ok(true)
    }

    pub(super) fn len(&self) -> usize {
        self.slots.len()
    }

    #[cfg(test)]
    pub(super) fn next_id(&self) -> u64 {
        self.next_id
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn request(id: u64, line: &str) -> DataMessage {
        DataMessage::Request {
            id: FrontendRequestId(id),
            line: line.to_owned(),
        }
    }

    #[test]
    fn decoder_handles_split_header_body_and_multiple_frames() {
        let first = encode_frame(&request(1, "help"), MAX_DATA_FRAME).unwrap();
        let second = encode_frame(&request(2, "status"), MAX_DATA_FRAME).unwrap();
        let mut decoder = FrameDecoder::new(MAX_DATA_FRAME);
        assert!(decoder.push::<DataMessage>(&first[..2]).unwrap().is_empty());
        let mut rest = first[2..].to_vec();
        rest.extend_from_slice(&second);
        assert_eq!(
            decoder.push::<DataMessage>(&rest).unwrap(),
            vec![request(1, "help"), request(2, "status")]
        );
        decoder.finish().unwrap();
    }

    #[test]
    fn decoder_rejects_zero_oversize_truncated_invalid_json_and_version() {
        assert!(
            FrameDecoder::new(MAX_DATA_FRAME)
                .push::<DataMessage>(&0u32.to_be_bytes())
                .is_err()
        );
        assert!(
            FrameDecoder::new(MAX_DATA_FRAME)
                .push::<DataMessage>(&((MAX_DATA_FRAME + 1) as u32).to_be_bytes())
                .is_err()
        );

        let mut truncated = FrameDecoder::new(MAX_DATA_FRAME);
        truncated.push::<DataMessage>(&[0, 0, 0, 4, b'{']).unwrap();
        assert!(truncated.finish().is_err());

        let invalid = [0, 0, 0, 1, 0xff];
        assert!(
            FrameDecoder::new(MAX_DATA_FRAME)
                .push::<DataMessage>(&invalid)
                .is_err()
        );

        let unsupported = DataMessage::Ready {
            version: PROTOCOL_VERSION + 1,
            process_id: 1,
            mode: FrontendMode::Pipe,
        };
        assert!(
            matches!(unsupported, DataMessage::Ready { version, .. } if version != PROTOCOL_VERSION)
        );

        let empty = DataMessage::Notice {
            text: String::new(),
        };
        let base_len = encode_frame(&empty, MAX_DATA_FRAME).unwrap().len() - 4;
        let exact = DataMessage::Notice {
            text: "x".repeat(MAX_DATA_FRAME - base_len),
        };
        let frame = encode_frame(&exact, MAX_DATA_FRAME).unwrap();
        assert_eq!(
            u32::from_be_bytes(frame[..4].try_into().unwrap()) as usize,
            MAX_DATA_FRAME
        );
        assert_eq!(
            FrameDecoder::new(MAX_DATA_FRAME)
                .push::<DataMessage>(&frame)
                .unwrap(),
            vec![exact]
        );
    }

    #[test]
    fn outcome_credits_reserve_before_execution_and_release_only_valid_ack() {
        let mut credits = OutcomeCredits::default();
        let mut admitted = Vec::new();
        for _ in 0..RETAINED_OUTCOMES {
            admitted.push(credits.admit().unwrap());
        }
        assert_eq!(credits.len(), RETAINED_OUTCOMES);
        assert!(credits.admit().is_err());
        assert_eq!(credits.next_id(), RETAINED_OUTCOMES as u64);

        for id in &admitted {
            credits
                .retain(DataMessage::Protected {
                    id: *id,
                    status: ReplyStatus::Ok,
                    disposition: ExecutionDisposition::Completed,
                    text: format!("reply {}", id.0),
                    scope_fence: None,
                })
                .unwrap();
        }
        let first = admitted[0];
        assert!(
            credits.acknowledge(first).is_err(),
            "retention alone is not publication"
        );
        credits.mark_published(first).unwrap();
        assert!(credits.acknowledge(first).unwrap());
        assert!(
            !credits.acknowledge(first).unwrap(),
            "a replay must be harmless and must not release another slot"
        );
        assert_eq!(credits.admit().unwrap(), FrontendRequestId(33));
        assert!(credits.acknowledge(FrontendRequestId(34)).is_err());
        let never_published = FrontendRequestId(33);
        assert!(credits.acknowledge(never_published).is_err());
        assert!(credits.acknowledge(FrontendRequestId(0)).is_err());
    }

    #[test]
    fn protocol_caps_are_checked_without_truncating_protected_results() {
        assert!(encode_frame(&request(1, "x"), 2).is_err());
        let mut credits = OutcomeCredits::default();
        let id = credits.admit().unwrap();
        let oversized = DataMessage::Protected {
            id,
            status: ReplyStatus::Error,
            disposition: ExecutionDisposition::Completed,
            text: "x".repeat(MAX_REPLY_TEXT + 1),
            scope_fence: None,
        };
        assert!(credits.retain(oversized).is_err());
        assert_eq!(
            credits.len(),
            1,
            "failed retention must keep its reservation"
        );
    }
}
