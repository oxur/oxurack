
    #[cfg(unix)]
    #[test]
    fn cdc_yielded_tail_cancel_must_retain_every_fetched_id() {
        use std::os::unix::net::UnixStream;
        use super::super::protocol::{ControlMessage,FrameDecoder,MAX_DATA_FRAME,MAX_CONTROL_FRAME};
        struct PeerTrace {
            control: UnixStream, shared: Arc<Mutex<Vec<(u64,ReplyStatus)>>>, acked: usize, start: Instant,
            round: usize, seen: Vec<(u64,ReplyStatus)>, child_stdin: Option<std::process::ChildStdin>,
        }
        impl TraceSink for PeerTrace {
            fn reserve_batch(&mut self,_:usize)->Result<(),Box<dyn Error>>{Ok(())}
            fn commit_reserved(&mut self,_:MidiOutputEvent)->Result<(),Box<dyn Error>>{Ok(())}
            fn release_unused(&mut self){}
            fn flush_batch(&mut self)->Result<(),Box<dyn Error>>{Ok(())}
            fn service(&mut self,_:Instant)->Result<(),Box<dyn Error>>{
                self.round+=1;
                assert!(self.start.elapsed()<Duration::from_secs(4),"peer exceeded finite fixture deadline");
                let new=self.shared.lock().unwrap().clone();
                let acks=new.len()-self.acked;
                for (id,_) in &new[self.acked..] {write_test_frame(&mut self.control,&ControlMessage::PaintAck{id:FrontendRequestId(*id)},MAX_CONTROL_FRAME)?;}
                self.acked=new.len();self.seen=new;
                eprintln!("CDC round={} full outcomes={:?}",self.round,self.seen);
                if self.round==1 {return Ok(());}
                let cancel=self.round==4;
                if cancel {write_test_frame(&mut self.control,&ControlMessage::Cancel{reason:"cdc_urgent_after_yield".into()},MAX_CONTROL_FRAME)?;}
                let count=64-acks-if cancel{1}else{0};
                for n in 0..count {write_test_frame(&mut self.control,&ControlMessage::RenderProgress{epoch:(self.round*100+n+1) as u64},MAX_CONTROL_FRAME)?;}
                Ok(())
            }
            fn begin_stop(&mut self,_:Instant){ if let Some(mut stdin)=self.child_stdin.take(){let _=stdin.write_all(b"done\n");} }
        }
        let fixture=patch_path("turing-machine-midi.ron");let mut rack=build_rack(&fixture,false);
        rack.add_note(&"x".repeat(14_000),Some("CDC")).unwrap();
        let (mut supervisor,mut data,control,child_stdin)=super::super::supervisor::ChildSupervisor::test_with_peer().unwrap();
        data.set_read_timeout(Some(Duration::from_millis(1))).unwrap();
        for id in 1..=8 {write_test_frame(&mut data,&DataMessage::Request{id:FrontendRequestId(id),line:"note history 1".into()},MAX_DATA_FRAME).unwrap();}
        let shared=Arc::new(Mutex::new(Vec::new()));let observer=Arc::clone(&shared);
        let finish=Arc::new(AtomicBool::new(false));let reader_finish=Arc::clone(&finish);
        let reader=thread::spawn(move|| {let mut decoder=FrameDecoder::new(MAX_DATA_FRAME);while !reader_finish.load(Ordering::SeqCst){
            let mut bytes=[0u8;8192];if let Ok(n)=data.read(&mut bytes){for message in decoder.push::<DataMessage>(&bytes[..n]).unwrap(){if let DataMessage::Protected{id,status,..}=message{observer.lock().unwrap().push((id.0,status));}}}
        }});
        // Writes are bounded to the existing 32-ticket population and kernel socket capacity.
        let mut trace=PeerTrace{control,shared,acked:0,start:Instant::now(),round:0,seen:Vec::new(),child_stdin:Some(child_stdin)};
        let cancellation=AtomicBool::new(false);
        let result=run_supervised::<RecordingSender,_>(&mut rack,&fixture,None,&mut trace,"cdc",&cancellation,&mut supervisor);
        finish.store(true,Ordering::SeqCst);reader.join().unwrap();
        eprintln!("CDC final result={result:?}, rounds={}, seen={:?}",trace.round,trace.seen);
        for id in 1..=8 {assert!(trace.seen.iter().any(|(seen,_)|*seen==id),"already-fetched ID{id} disappeared after yielded-turn cancellation; seen={:?}",trace.seen);}
    }
