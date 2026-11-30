<?php
// An array read at a float key past the ints, with an error handler that takes the warning and
// lets go of the array: PHP finds nothing where the array is gone, and the element where it
// keeps the array with the page's code.
set_error_handler(function ($no, $msg) {
    global $ary;
    $ary = null;
    echo $msg, "\n";
});
$ary = [5];
var_dump(isset($ary[1.0E+42]));
$ary = [];
var_dump(isset($ary[1.5]));
$ary = ['k' => [1, 2]];
var_dump($ary[0.5] ?? 'none');
$ary = [rand()];
var_dump(isset($ary[0]));
var_dump(isset($ary[1.0E+42])); // refused here
