<?php
// An exception handler that sets none leaves set the one it replaced once it returns.
function h1($e)
{
    echo "h1\n";
}
function h2($e)
{
    echo "h2\n";
}
set_exception_handler('h2');
set_exception_handler('h1');
register_shutdown_function(function () {
    var_dump(set_exception_handler(null));
    restore_exception_handler();
    restore_exception_handler();
    var_dump(set_exception_handler(null));
    restore_exception_handler();
    restore_exception_handler();
    var_dump(set_exception_handler(null));
});
throw new Exception();
