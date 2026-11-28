ui_diag_parent=/tmp/diagnostic-tail-control
false
run_status=$?
printf 'Logs: %s\n' "$ui_diag_parent/run"
printf 'rack-live exit status: %s\n' "$run_status"

printf 'RETURNED_TO_CALLER\n'
