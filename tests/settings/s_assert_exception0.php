<?php
// assert.exception off, which PHP deprecates at startup: a failed assertion warns with its
// description and is false; a throwable given as its description is still thrown.
function f($x) { echo "f($x)\n"; return $x; }
function t(Closure $c) {
    try {
        var_dump($c());
    } catch (Throwable $e) {
        echo get_class($e), ": ", $e->getMessage(), "\n";
    }
}
t(fn() => assert(f(0)));
t(fn() => assert(f(1)));
t(fn() => assert(false, "desc"));
t(fn() => assert(false, null));
t(fn() => assert(false, 7));
t(fn() => assert(false, new RuntimeException("r")));
t(fn() => assert(false, []));
t(fn() => @assert(false));
var_dump(error_get_last()['message']);
var_dump(ini_get('assert.exception'), ini_set('assert.exception', '1'));
t(fn() => assert(f(0)));
echo "end\n";
