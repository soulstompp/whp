<?php
// An uncaught throwable's fatal error is the last error a shutdown function reads.
register_shutdown_function(function () {
    echo "Shutting down\n";
    $e = error_get_last();
    echo $e['type'], " ", $e['line'], " ", $e['file'], "\n";
    echo $e['message'], "\n";
});
function f() { throw new ErrorException("boom", 3, 0, "x.php", 7); }
f();
