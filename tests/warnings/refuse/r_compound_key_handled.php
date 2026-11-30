<?php
// A compound write to an array's key not set, with an error handler that throws for its warning:
// PHP writes nothing, the throw leaving the array as it was.
set_error_handler(function ($no, $msg) { throw new Exception($msg); });
$a = [];
echo "a\n";
try {
    $a[0] .= "xyz"; // refused here
} catch (Exception $e) {
    echo $e->getMessage(), "\n";
}
var_dump($a);
