<?php
// A variable read as a key: the handler PHP calls for its warning runs once the element is read.
set_error_handler(function ($code, $msg) {
    echo "Err: $msg\n";
    $GLOBALS['a'] = 8;
});
$z = "z";
$a = ["xx$z"];
var_dump($a[0][$b]);
var_dump($a);
$a = 'a';
$x = $a[$c];
var_dump($x, $a);
