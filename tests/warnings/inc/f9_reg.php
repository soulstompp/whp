<?php
register_shutdown_function(function () {
    echo "shutdown\n";
    $a = [];
    $x = $a['k'];
    $e = error_get_last();
    echo $e['type'], ' ', $e['line'], ' ', implode(',', array_keys($e)), ' ', json_encode($e['trace'] ?? 'none'), "\n";
});
