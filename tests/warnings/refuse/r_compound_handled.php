<?php
// A compound assignment whose operator warns, with an error handler that takes the warning and
// changes the variable: PHP calls the handler, then writes what the operator made.
set_error_handler(function ($no, $msg) {
    global $v;
    echo $msg, "\n";
    $v = 0x123;
});
$v = str_repeat('a', 1);
$v .= 'b';
var_dump($v);
$v .= ['x']; // refused here
var_dump($v);
