<?php
// The same where the error handler throws, as bug61767.
set_error_handler(function ($code, $msg, $file = null, $line = null) {
    echo "Error handler called ($msg)\n";
    throw new \ErrorException($msg, $code, 0, $file, $line);
});
register_shutdown_function(function () {
    echo "Shutting down\n";
    $e = error_get_last();
    echo $e['type'], " ", $e['line'], "\n";
});
$undefined->foo();
