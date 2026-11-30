<?php
ini_set('memory_limit', '4M');
register_shutdown_function(function () { echo "shut\n"; $e = error_get_last(); echo $e['message'], "\n"; });
echo "before\n";
$s = str_repeat('x', 8000000);
