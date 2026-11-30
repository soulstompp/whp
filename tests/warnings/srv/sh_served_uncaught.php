<?php
register_shutdown_function(function () {
    $e = error_get_last();
    echo "shut ", $e['type'], ' ', $e['line'], "\n";
});
function f() { throw new RuntimeException('boom'); }
echo "before\n";
f();
