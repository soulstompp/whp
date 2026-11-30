<?php
// count() of a variable not set, with an error handler that throws for its warning: PHP goes on
// past the throw to count()'s own TypeError, the handler's throw chained under it.
function h($no, $str) { throw new Exception("handled: $str"); }
set_error_handler('h');
echo "a\n";
try {
    $r = count($u); // refused here
} catch (Throwable $e) {
    echo get_class($e), ": ", $e->getMessage(), "\n";
    echo "under: ", get_class($e->getPrevious()), "\n";
}
