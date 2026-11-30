<?php
ini_set('memory_limit', '4M');
register_shutdown_function(function () {
    echo "shut 1\n";
    $e = error_get_last();
    echo $e['type'], ' ', $e['line'], ' ', $e['message'], ' ', implode(',', array_keys($e)), "\n";
    $s = str_repeat('y', 8000000);
    echo "not\n";
});
register_shutdown_function(function () { echo "shut 2\n"; });
function grow() { $s = str_repeat('x', 8000000); }
echo "before\n";
grow();
