<?php
ini_set('max_execution_time', '1');
register_shutdown_function(function () {
    $e = error_get_last();
    echo "shut ", $e['type'], ' ', $e['line'], ' ', $e['message'], ' ', implode(',', array_keys($e)), ' ', count($e['trace']), "\n";
    echo $e['trace'][0]['function'], "\n";
});
function spin() { while (true) {} }
echo "before\n";
spin();
