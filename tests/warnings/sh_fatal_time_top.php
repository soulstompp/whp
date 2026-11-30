<?php
ini_set('max_execution_time', '1');
register_shutdown_function(function () {
    $e = error_get_last();
    echo "shut ", $e['type'], ' ', $e['line'], ' ', implode(',', array_keys($e)), "\n";
    var_dump($e['trace'] ?? 'none');
});
for (;;) {}
