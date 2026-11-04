
#[cfg(test)]
mod cdc_eof_probe {
    use super::*;
    use std::io::Write;
    #[test]
    fn cdc_ordered_eof_must_not_cancel_already_fetched_tail() {
        let (mut supervisor, mut peer_data, mut peer_control, _child_stdin) =
            super::super::supervisor::ChildSupervisor::test_with_peer().unwrap();
        for n in 1..=3 {
            let frame = super::super::protocol::encode_frame(
                &DataMessage::Request { id: FrontendRequestId(n), line: "status".to_owned() },
                super::super::protocol::MAX_DATA_FRAME).unwrap();
            peer_data.write_all(&frame).unwrap();
        }
        let mut fetched = supervisor.take_events(2).unwrap();
        assert_eq!(fetched.len(), 3);
        assert!(matches!(fetched.remove(0), ParentEvent::Request { id: FrontendRequestId(1), .. }));
        let mut credits = OutcomeCredits::default();
        credits.admit_expected(FrontendRequestId(1)).unwrap();
        let outcome = DataMessage::Protected { id: FrontendRequestId(1), status: ReplyStatus::Ok,
            disposition: ExecutionDisposition::Completed, text: "first completed".to_owned() };
        credits.retain(outcome.clone()).unwrap();
        supervisor.send_data(&outcome).unwrap();
        let eof = super::super::protocol::encode_frame(
            &super::super::protocol::ControlMessage::Cancel { reason: "frontend_eof".to_owned() },
            super::super::protocol::MAX_CONTROL_FRAME).unwrap();
        peer_control.write_all(&eof).unwrap();
        let mut published = BTreeMap::new(); let mut watch = false;
        let mut renderer = RendererLiveness::new(Instant::now());
        let mut failure = LiveFailure::default(); let mut stopping = false; let mut fatal = false;
        service_control_events(&mut supervisor, &mut credits, &mut published, &mut watch,
            &mut renderer, &mut failure, &mut stopping, &mut fatal);
        assert!(!stopping, "first prepass should defer newly-seen EOF");
        assert!(matches!(fetched.remove(0), ParentEvent::Request { id: FrontendRequestId(2), .. }));
        credits.admit_expected(FrontendRequestId(2)).unwrap();
        let second = DataMessage::Protected { id: FrontendRequestId(2), status: ReplyStatus::Ok,
            disposition: ExecutionDisposition::Completed, text: "second completed".to_owned() };
        credits.retain(second.clone()).unwrap();
        supervisor.send_data(&second).unwrap();
        service_control_events(&mut supervisor, &mut credits, &mut published, &mut watch,
            &mut renderer, &mut failure, &mut stopping, &mut fatal);
        assert_eq!(fetched.len(), 1);
        assert!(!stopping, "ordered EOF stopped before already-fetched request3; failure={failure}");
    }
}
