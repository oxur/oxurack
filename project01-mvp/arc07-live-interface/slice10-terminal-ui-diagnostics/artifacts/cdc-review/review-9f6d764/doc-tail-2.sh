ui_diag_parent=/tmp/diagnostic-tail-control
true
run_status=$?
printf 'Logs: %s\n' "$ui_diag_parent/offline"
exit "$run_status"

printf 'RETURNED_TO_CALLER\n'
