<?php
set_error_handler(function ($code, $msg) {
    echo "Err: $msg\n";
    $GLOBALS['a'] = '';
});
$a = [false];
$a[0]['k'] = 'b'; // refused here
var_dump($a);
