<?php
register_shutdown_function(function () {
    echo "shutdown 1\n";
    $a = [];
    $x = $a['k'];
    trigger_error('not said', E_USER_ERROR);
    echo "not run\n";
});
register_shutdown_function(function () { echo "shutdown 2, not run\n"; });
function load() { include __DIR__ . '/inc/f9_dup.php'; }
load();
