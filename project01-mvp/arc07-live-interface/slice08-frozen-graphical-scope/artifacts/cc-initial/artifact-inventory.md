# Slice08 CC artifact inventory

All paths below are relative to this `cc-initial/` directory. Thirty-three files are retained including this inventory; the table lists the thirty-two evidence files and excludes itself. Empty `scope-pty-attempt-01/` has no committed file: its restricted startup error and unavailable raw bytes are documented in `execution-log.md`. No protected research/audit artifact is included.

| Path | Purpose | SHA-256 |
| --- | --- | --- |
| `execution-log.md` | Pre-edit contract readback; source extents; boundary incident; freeze identities; self-review; complete gate, attempt, retry and final runbook record | `a3186ba6a8a078fbff208c38e73d370b5bb9e9e5ef89b46024654e2fcde3be56` |
| `retained-input-walk.json` | Exact historical 0a fixed-input comparison, current Slice08 delta and dated-count qualification | `422dcfbd854d785fe6ab4247653f5980a5fb9f673fde89cdaa2ce35e8cf67495` |
| `scope-pty-attempt-02/scope-failure.txt` | Frame-extractor attempt failure | `eaea94213e33e3d90e34ee0a48aa5b308fbfdb4b68561e71ef7a795e43a57a6f` |
| `scope-pty-attempt-02/scope-failure-midi.stdout` | Empty strict-MIDI stdout receipt | `d5ccac44a027e40c8f3e732f702295e1d4b3710339b66e5d05e17ccf60b7dc3d` |
| `scope-pty-attempt-02/scope-failure-terminal.raw` | Raw terminal demonstrating rendered frame and extractor failure | `37f2a9b5c5527aec28cda12dae6b44f703f9804ec342c803eae920e05b70af05` |
| `scope-pty-attempt-03/scope-failure.txt` | Quit/prompt-wait failure after zero exit | `a5ffdae8ef03d7c170ddf5d35068520ffd83d3b92008ae5517882c68636be6cf` |
| `scope-pty-attempt-03/scope-failure-midi.stdout` | Strict-MIDI stdout at failed quit-wait attempt | `80f68834034c774bb21cc166bdfc0ddda71bd28cd38b737598efc42728156407` |
| `scope-pty-attempt-03/scope-failure-terminal.raw` | Raw paused capture and quit output | `89d73e3da38c94fa7b5ed97b55ee937536763fb9083d427b682b520600eb7abc` |
| `scope-pty-attempt-03/scope-capture.csv` | CSV from that paused interval; separate from later samples | `51ae9aa597019e1b854e14b534f82548c11171bdf60a411f091614859c688425` |
| `scope-pty-attempt-04/scope-pty.raw` | Earlier complete PTY attempt before final Clippy/lifecycle harness identity | `86b26e9d7df82722bf7855200406f14918fc8a7cd8c1d5ab26525754c4811d2c` |
| `scope-pty-attempt-04/scope-frame.txt` | Earlier readable frame, retained as qualified historical artifact | `ef76ee2cb81c31dbcb41af2fc21d4904fd00099712e4a224bfa440fd256a9cec` |
| `scope-pty-attempt-04/scope-capture.csv` | Earlier same-interval CSV | `9f88c375f4926f65a589afa4d1bdff3d7b1d890c222aa05659d082b49161a84c` |
| `scope-pty-attempt-04/scope-midi.stdout` | Earlier four-row MIDI stdout | `d108f48235c251cb89c7245c2429be1ea85313bfc570309c2a95e19eae5e07f7` |
| `scope-pty-final-01/scope-pty.raw` | Successful real frame before reset/reselect lifecycle was added | `fac32bfcf177bbdcfd5613de3ec880279122efe00021a5d0e1a4ff95292be93d` |
| `scope-pty-final-01/scope-frame.txt` | Readable paused frame for final-01 | `aad9c04fe86a3a2d5f748bb9d0fac48bba34efc07bc053a24b37782389f6e6fd` |
| `scope-pty-final-01/scope-capture.csv` | Same paused capture CSV for final-01 | `1581c335ebb82692d34da7cbcc076b3df4576c1b9c95390ab159f837317b5c27` |
| `scope-pty-final-01/scope-midi.stdout` | Four strict MIDI rows for final-01 | `6d116719d262d219e43a3b0c36930aac1678c3debd9016fc80d049d83f003c11` |
| `scope-pty-final-02/scope-failure.txt` | Required reset/reselect passed; fast run had no MIDI rows | `ab20b8d157c5aa0dc4867ffe97e6ec992590f517733f1438b7431502208da442` |
| `scope-pty-final-02/scope-failure-terminal.raw` | Raw lifecycle witness at reset/reselect sample 366 | `42c49378ca668d02c754cf0abb85fe853bb5f7e20b8859ab0768437c8889c864` |
| `scope-pty-final-02/scope-failure-midi.stdout` | Empty strict-MIDI stdout, preserved | `e3b0c44298fc1c149afbf4c8996fb92427ae41e4649b934ca495991b7852b855` |
| `scope-pty-final-02/scope-capture.csv` | Paused same-capture CSV from the no-MIDI failure | `aa24b4644935bd4d3fbbd99921d6acae07b0cb0f894ff8e2f03de3103a3c4484` |
| `scope-pty-final-03/scope-pty.raw` | Final successful host PTY with visible sample barrier and reset/reselect | `d1f6dc191c7e5ac2db47a980490e025cc4d9ae898e1e5163a793eb4f4ce6e4d8` |
| `scope-pty-final-03/scope-frame.txt` | Final readable paused four-lane frame | `5d57520f8053281fcffa49c191125f6a727a427b8fe1c0499ab09dee9fe6b164` |
| `scope-pty-final-03/scope-capture.csv` | CSV from the exact paused capture above | `2602dc3d6ffcd960d75400c6a6a8431babf04184658f9254b590fa2b1eeb60fd` |
| `scope-pty-final-03/scope-midi.stdout` | Four strict MIDI stdout rows for final-03 | `877ede7b11ee9cea6433a35a47a24c1053314c5b4ae2d7a52d622a02dcbe991d` |
| `trace-entrypoint/trace-released-failed.json` | Preserved restricted startup no-start receipt | `2bcdfe3a3cdca354f8d4e7813e4bf8d95ecbd4ad1e5b7ea0880833a7ad2e05f2` |
| `trace-entrypoint/trace-released.json` | Host released-trace success and process evidence | `c9b1fd34cafde0f288dd90aa3b7e4ea63b28164e197f83bb1e0b6f5b63761270` |
| `trace-entrypoint/trace-held-failure.json` | Expected held/failure trace scenario | `5800a4c72b76e75f0ecf56732c68007ea06be61a1683b16bef4407a1c94c529e` |
| `trace-entrypoint/trace-combined-watch-cancel.json` | Combined watch/cancel scenario receipt | `dd3546b4f3a70f68bb54868a24eab6f22a16215b2e8562ac8ecf6a4dcafa347a` |
| `trace-entrypoint/trace-closed-reader.json` | Closed-reader scenario receipt | `2d72e8ea96851834c92281b5136fb778a2a416b877e3a2897fdc59905b218094` |
| `trace-entrypoint/trace-slow-stderr.json` | Slow-stderr scenario receipt | `580d24b97ebb6b5f1caa29c2ba53be73ae7568faa68cac71170c466892f862af` |
| `trace-entrypoint/trace-playing-command-flood.json` | Playing command-flood scenario receipt | `e5f99075ffb04136a757462b66143d2943683cbc99b117c0fded1769fb47d6f8` |

The log links the main checkout boundary incident, each source/harness identity, complete gate outcomes, the historical 0a walk, and the distinction between current gates and dated receipts. The final actual frame bounds were independently checked at 60 ASCII lines, 77 maximum bytes per line, 2,189 bytes total.
