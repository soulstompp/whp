<?php
register_shutdown_function(function () {
    echo "shutdown\n";
    $a = [];
    $x = $a['k'];
    trigger_error('not said', E_USER_ERROR);
});
include __DIR__ . '/inc/f9_abstract.php';
