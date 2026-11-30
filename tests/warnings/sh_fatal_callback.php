<?php
register_shutdown_function(function () { echo "shut\n"; $e = error_get_last(); foreach ($e['trace'] as $t) echo $t['function'], ' ', $t['line'] ?? '-', "\n"; var_dump(new stdClass); });
$r = array_map(function ($v) { if ($v == 2) trigger_error('in map', E_USER_ERROR); return new stdClass; }, [1, 2, 3]);
