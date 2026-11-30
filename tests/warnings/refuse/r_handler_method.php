<?php
// A static method named as a string, and a method as an array, as the error handler.
class C { static function h($n, $s) { echo "C::h\n"; return true; } }
echo "a\n";
set_error_handler('C::h');
$x = $u;
