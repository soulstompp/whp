<?php
// A compound assignment to an element whose operator warns, with an error handler that throws:
// PHP writes nothing, the element as it was.
set_error_handler(function ($no, $msg) {
    throw new Exception($msg);
});
$a = ['k' => 1];
$a['k'] += 2;
var_dump($a);
try {
    $a['k'] += '5 apples'; // refused here
} catch (Exception $e) {
    echo $e->getMessage(), "\n";
}
var_dump($a);
