<?php
declare(strict_types=1);
// Under strict types a description other than a string, a throwable or null is a TypeError, and
// so is an option of assert_options() other than an int.
function t(Closure $c) {
    try {
        var_dump($c());
    } catch (Throwable $e) {
        echo get_class($e), ": ", $e->getMessage(), "\n";
    }
}
t(fn() => assert(false, 5));
t(fn() => assert(false, 1.5));
t(fn() => assert(false, true));
t(fn() => assert(false, false));
t(fn() => assert(false, null));
t(fn() => assert(0, "s"));
t(fn() => assert(true, 5));
t(fn() => assert_options(true));
t(fn() => assert_options("1"));
t(fn() => assert_options(1.0));
t(fn() => assert_options(1, 0));
t(fn() => ini_get("assert.active"));
echo "end\n";
