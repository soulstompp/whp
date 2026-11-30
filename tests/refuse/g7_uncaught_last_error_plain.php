<?php
register_shutdown_function(function () {
    $e = error_get_last();
    echo $e['type'], " ", $e['line'], "\n", $e['message'], "\n";
});
undefined_fn();
