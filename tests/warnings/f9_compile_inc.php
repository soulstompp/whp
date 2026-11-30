<?php
include __DIR__ . '/inc/f9_battery.php';
f9_shutdown();
register_shutdown_function(function () {
    error_clear_last();
    $a = [];
    $x = $a['m'];
    echo "cleared, then a warning: ", json_encode(error_get_last()), "\n";
    error_log('error_log still writes');
    echo @$a['z'], "silenced\n";
    try { intdiv(1, 0); } catch (DivisionByZeroError $e) { echo get_class($e), "\n"; }
});
function load() { include __DIR__ . '/inc/f9_dup.php'; }
echo "before\n";
load();
