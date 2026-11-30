<?php
class F9U {
    function __destruct() {
        echo "destructor\n";
        $a = [];
        $x = $a['k'];
        trigger_error('not said', E_USER_ERROR);
        echo "not run\n";
    }
}
register_shutdown_function(function () { echo "shutdown 1\n"; $GLOBALS['u'] = new F9U; });
register_shutdown_function(function () { echo "shutdown 2\n"; });
function load() { include __DIR__ . '/inc/f9_dup.php'; }
load();
