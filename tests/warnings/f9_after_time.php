<?php
register_shutdown_function(function () {
    echo "shutdown 1\n";
    ini_set('max_execution_time', '1');
    for (;;) {}
});
register_shutdown_function(function () { echo "shutdown 2, not run\n"; });
function load() { include __DIR__ . '/inc/f9_dup.php'; }
load();
