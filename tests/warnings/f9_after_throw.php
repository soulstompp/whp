<?php
class F9T {
    function __destruct() {
        $a = [];
        $x = $a['k'];
        $e = error_get_last();
        echo "destructor ", $e['type'], ' ', $e['line'], "\n";
    }
}
register_shutdown_function(function () {
    echo "shutdown 1\n";
    $GLOBALS['t'] = new F9T;
    throw new Exception('thrown in a shutdown function');
});
register_shutdown_function(function () { echo "shutdown 2, not run\n"; });
function load() { include __DIR__ . '/inc/f9_dup.php'; }
load();
