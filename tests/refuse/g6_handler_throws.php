<?php
// An exception handler that throws leaves none set.
function h1($e)
{
    echo "h1 ", $e->getMessage(), "\n";
    throw new Exception("from h1");
}
function h2($e)
{
    echo "h2 ", $e->getMessage(), "\n";
}
set_exception_handler('h2');
set_exception_handler('h1');
register_shutdown_function(function () {
    var_dump(set_exception_handler(null));
    restore_exception_handler();
    restore_exception_handler();
    var_dump(set_exception_handler(null));
});
throw new Exception("first");
