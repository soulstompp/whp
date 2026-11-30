<?php
register_shutdown_function(function () {
    echo "shutdown 1\n";
    ini_set('memory_limit', '8M');
    $s = str_repeat('x', 20000000);
    echo "not run\n";
});
register_shutdown_function(function () { echo "shutdown 2, not run\n"; });
function load() { include __DIR__ . '/inc/f9_dup.php'; }
load();
