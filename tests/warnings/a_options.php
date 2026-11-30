<?php
// assert_options(), which PHP deprecates, as each ASSERT_* constant it reads: the setting as an
// int, the callback's name or null, set for the request where a value is given; its errors once
// the deprecation is raised.
function t(Closure $c) {
    try {
        var_dump($c());
    } catch (Throwable $e) {
        echo get_class($e), ": ", $e->getMessage(), "\n";
    }
}
echo "a\n";
t(fn() => assert_options(ASSERT_ACTIVE));
t(fn() => assert_options(ASSERT_EXCEPTION));
t(fn() => assert_options(ASSERT_WARNING));
t(fn() => assert_options(ASSERT_BAIL));
t(fn() => assert_options(ASSERT_CALLBACK));
t(fn() => assert_options(ASSERT_ACTIVE, 0));
t(fn() => ini_get('assert.active'));
t(fn() => assert(false));
t(fn() => assert_options(ASSERT_ACTIVE, "1"));
t(fn() => assert_options(ASSERT_EXCEPTION, false));
t(fn() => ini_get('assert.exception'));
t(fn() => assert(false));
t(fn() => assert(false, "described"));
t(fn() => assert_options(ASSERT_WARNING, 0));
t(fn() => assert(false));
t(fn() => assert_options(ASSERT_WARNING, true));
t(fn() => assert_options(ASSERT_EXCEPTION, true));
t(fn() => assert_options(1, "abc"));
t(fn() => ini_get('assert.active'));
t(fn() => assert_options(1));
t(fn() => assert_options(1, 2.5));
t(fn() => ini_get('assert.active'));
t(fn() => assert_options(1, null));
t(fn() => ini_get('assert.active'));
t(fn() => assert_options(1, []));
t(fn() => ini_get('assert.active'));
t(fn() => assert_options(1, "1"));
t(fn() => assert_options(2, null));
t(fn() => assert_options(3, 0));
t(fn() => assert_options(1.0));
t(fn() => assert_options(true));
t(fn() => assert_options("5"));
t(fn() => assert_options(99));
t(fn() => assert_options(0));
t(fn() => assert_options(6));
t(fn() => assert_options());
t(fn() => assert_options("x"));
t(fn() => assert_options([]));
t(fn() => assert_options(1, 1, 1));
var_dump(ASSERT_ACTIVE, ASSERT_CALLBACK, ASSERT_BAIL, ASSERT_WARNING, ASSERT_EXCEPTION);
var_dump(constant('ASSERT_BAIL'), defined('ASSERT_ACTIVE'), defined('ASSERT_QUIET_EVAL'));
var_dump(error_get_last()['message']);
echo "end\n";
