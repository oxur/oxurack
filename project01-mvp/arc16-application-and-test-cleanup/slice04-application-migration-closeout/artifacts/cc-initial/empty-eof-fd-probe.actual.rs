    #[cfg(unix)]
    {
        use std::fs::File;
        use std::io::Read;
        use std::os::fd::{AsFd, AsRawFd};

        use nix::poll::{PollFd, PollFlags, PollTimeout, poll};
        use nix::sys::select::{FdSet, select};
        use nix::sys::time::TimeVal;

        let mut file = File::open("/dev/null").unwrap();
        let mut poll_fds = [PollFd::new(
            file.as_fd(),
            PollFlags::POLLIN | PollFlags::POLLHUP,
        )];
        let poll_count = poll(&mut poll_fds, PollTimeout::from(20u16)).unwrap();
        let poll_revents = poll_fds[0].revents();

        let mut read_fds = FdSet::new();
        read_fds.insert(file.as_fd());
        let mut timeout = TimeVal::new(0, 20_000);
        let select_count = select(
            file.as_raw_fd() + 1,
            Some(&mut read_fds),
            None,
            None,
            Some(&mut timeout),
        )
        .unwrap();
        let select_readable = read_fds.contains(file.as_fd());
        let mut byte = [0u8; 1];
        let read_count = file.read(&mut byte).unwrap();
        eprintln!(
            "empty-dev-null-readiness poll_count={poll_count} poll_revents={poll_revents:?} select_count={select_count} select_readable={select_readable} read_count={read_count}"
        );
        assert_eq!(read_count, 0);
    }
