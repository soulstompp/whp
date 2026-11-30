<?php
// An included page's compile-time messages print at the include, each time it compiles; `@`
// and `error_reporting` mask them as they do any other; `error_get_last()` keeps them, a
// warning at E_COMPILE_WARNING and a deprecation at E_DEPRECATED.
echo "a\n";
include "inc/compile_w.php";
include "inc/compile_w.php";
include_once "inc/compile_w.php";
@include "inc/compile_w.php";
$last = error_get_last();
echo $last['type'], " ", $last['message'], " ", $last['line'], "\n";
echo $last['file'], "\n";
error_reporting(E_ALL & ~E_COMPILE_WARNING);
include "inc/compile_w.php";
error_reporting(E_ALL);
$x = (integer) 1;
$last = error_get_last();
echo $last['type'], " ", $last['message'], "\n";
echo "end\n";
