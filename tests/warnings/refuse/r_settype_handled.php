<?php
// `settype()` of NAN with an error handler that takes its warning and changes the variable:
// PHP calls the handler, then writes what it converted, or, to an array or an object, wraps
// what the handler left.
set_error_handler(function ($no, $msg) {
    global $nan;
    $nan = null;
    echo $msg, "\n";
});
$nan = fdiv(0, 0);
settype($nan, 'float');
var_dump($nan);
settype($nan, 'bool'); // refused here
var_dump($nan);
