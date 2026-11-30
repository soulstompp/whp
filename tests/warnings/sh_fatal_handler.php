<?php
set_error_handler(function ($n, $s) { echo "handler $s\n"; trigger_error('from handler', E_USER_ERROR); });
register_shutdown_function(function () { echo "shut\n"; $e = error_get_last(); echo $e['message'], ' ', count($e['trace']), "\n"; });
echo $undefined;
echo "not\n";
