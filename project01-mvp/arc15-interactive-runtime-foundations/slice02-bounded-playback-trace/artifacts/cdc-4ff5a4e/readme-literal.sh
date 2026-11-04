TRACE_SESSION_DIR="$(mktemp -d)"
target/debug/examples/rack-live \
  --patch crates/oxurack/examples/patches/turing-machine-midi.ron \
  --trace-capacity 4096 <<EOF
set clock_main bpm 1000
set clock_main ppqn 30
set tm_main inversion_probability 0.375
play
status
pause
save $TRACE_SESSION_DIR/live.ron
quit
EOF
target/debug/examples/rack-live --patch "$TRACE_SESSION_DIR/live.ron" <<'EOF'
get clock_main bpm
get tm_main inversion_probability
status
quit
EOF
