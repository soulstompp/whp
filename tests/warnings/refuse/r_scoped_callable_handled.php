<?php
// `static::` in a callable with an error handler that throws for its deprecation: PHP's callback
// then finds nothing, and its TypeError is thrown over the handler's.
set_error_handler(function ($no, $msg) { throw new Exception($msg); });
class Test {
    static function test() {
        call_user_func("static::ok"); // refused here
    }
    static function ok() { echo "ok\n"; }
}
echo "a\n";
try {
    Test::test();
} catch (Throwable $e) {
    echo get_class($e), ": ", $e->getMessage(), "\n";
}
