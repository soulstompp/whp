<?php
register_shutdown_function(function () {
    echo "shutdown\n";
    $a = [];
    $x = $a['k'];
    echo error_get_last()['type'], "\n";
    trigger_error('said, the page compiled through OPcache', E_USER_ERROR);
});
function load() { include __DIR__ . '/inc/f9_dup.php'; }
echo "before\n";
load();
