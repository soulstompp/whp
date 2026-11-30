<?php
register_shutdown_function(function () {
    $e = error_get_last();
    echo "shut ", $e['type'], ' ', str_replace(__DIR__ . '/', '', $e['file']), ' ', $e['line'], ' ', $e['message'], ' ', implode(',', array_keys($e)), "\n";
    foreach ($e['trace'] ?? [] as $t) { echo $t['function'], ' ', $t['line'], ' ', json_encode($t['args']), "\n"; }
});
function load($what) { include __DIR__ . '/inc/sh_static.php'; echo "not\n"; }
echo "before\n";
load('x');
