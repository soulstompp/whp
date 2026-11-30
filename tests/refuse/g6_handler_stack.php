<?php
// While the exception handler runs none is set, and the one it replaced is where
// restore_exception_handler() takes it back; where none is set once it returns, that one is set.
function h1($e)
{
    echo "h1\n";
    var_dump(set_exception_handler(null));
    restore_exception_handler();
    restore_exception_handler();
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
});
throw new Exception("first");
