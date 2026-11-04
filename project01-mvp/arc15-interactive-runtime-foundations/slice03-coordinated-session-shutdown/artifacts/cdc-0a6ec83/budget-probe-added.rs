
#[cfg(test)]
mod cdc_budget_probe {
    use super::*;
    #[test]
    fn cdc_nine_prepasses_must_share_one_data_turn_budget() {
        use super::super::protocol::{ExecutionDisposition, ReplyStatus, MAX_REPLY_TEXT};
        let (mut supervisor, mut peer_data, _peer_control, _child_stdin) =
            ChildSupervisor::test_with_peer().unwrap();
        peer_data.set_nonblocking(true).unwrap();
        for n in 1..=8 {
            supervisor.send_data(&DataMessage::Protected {
                id: FrontendRequestId(n), status: ReplyStatus::Ok,
                disposition: ExecutionDisposition::Completed,
                text: "x".repeat(MAX_REPLY_TEXT),
            }).unwrap();
        }
        let mut bytes = [0u8; 8192];
        let mut observed = 0usize;
        // One initial pump and the eight actual per-command prepasses in one owner turn.
        for call in 0..9 {
            supervisor.take_events(0).unwrap();
            loop {
                match peer_data.read(&mut bytes) {
                    Ok(0) => break,
                    Ok(n) => observed += n,
                    Err(e) if e.kind() == io::ErrorKind::WouldBlock => break,
                    Err(e) => panic!("peer read failed: {e}"),
                }
            }
            assert!(observed <= READ_BYTES_PER_TURN,
                "one owner turn transferred {observed} UI data bytes after {} prepasses; limit={READ_BYTES_PER_TURN}",call+1);
        }
    }
}
