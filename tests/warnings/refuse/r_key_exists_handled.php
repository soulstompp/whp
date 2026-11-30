<?php
// `array_key_exists()` at a float key with a fraction, with an error handler that takes the
// deprecation and lets go of the array.
set_error_handler(function ($no, $msg) {
    global $ary;
    $ary = null;
    echo $msg, "\n";
});
$ary = [rand(), rand()];
var_dump(array_key_exists(1, $ary));
var_dump(\array_key_exists(1.5, $ary)); // refused here
