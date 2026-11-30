<?php
// assert() under PHP's defaults: a failed assertion throws an AssertionError of code 1, described
// by the call as PHP writes it back, or by the description given; a throwable given is thrown as
// itself. The trace shows the assertion's value and the description as the call's arguments.
function f($x) { echo "f($x)\n"; return $x; }
function t(Closure $c) {
    try {
        var_dump($c());
    } catch (Throwable $e) {
        echo get_class($e), ": [", $e->getMessage(), "] code ", $e->getCode(), " line ", $e->getLine(), "\n";
    }
}
var_dump(assert(true), assert(1), assert("a"), assert([0]), assert(f(1) == 1));
t(fn() => assert(false));
t(fn() => assert(f(0)));
t(fn() => assert(null));
t(fn() => assert([]));
t(fn() => assert("0"));
t(fn() => assert(""));
t(fn() => assert(0.0));
t(fn() => assert(false, "my message"));
t(fn() => assert(false, f("described")));
t(fn() => assert(false, null));
t(fn() => assert(0, ""));
t(fn() => assert(false, 5));
t(fn() => assert(false, 1.5));
t(fn() => assert(false, true));
t(fn() => assert(false, new RuntimeException("rt", 3)));
t(fn() => assert(false, new AssertionError("ae", 8)));
t(fn() => assert(true, []));
t(fn() => assert(false, []));
t(fn() => assert(false, new stdClass));
t(fn() => assert());
t(fn() => assert(false, "a", "b"));
t(fn() => assert(false,));
t(fn() => ASSERT(false));
t(fn() => \assert(1 > 2));
t(fn() => \Assert(1 > 2, "fully"));
$same = new LogicException("same");
t(fn() => assert(false, $same));
t(fn() => assert(false, $same));
$e = new AssertionError();
var_dump($e->getMessage(), $e->getCode(), $e instanceof Error, get_parent_class($e));
var_dump(new AssertionError("m", 2) instanceof Throwable, class_exists("AssertionError"));
function inner($x) { assert($x > 1, "big"); }
try {
    inner(0);
} catch (AssertionError $e) {
    echo $e, "\n";
}
try {
    assert(0);
} catch (AssertionError $e) {
    echo $e->getTraceAsString(), "\n";
    var_dump($e->getTrace()[0]['function'], $e->getTrace()[0]['args']);
}
// A call of assert() as a value has no description written for it.
$f = 'assert';
t(fn() => $f(false));
t(fn() => $f(false, "d"));
t(fn() => $f(true));
var_dump(get_exception_handler());
try {
    get_exception_handler(1);
} catch (Throwable $e) {
    echo get_class($e), ": ", $e->getMessage(), "\n";
}
var_dump(error_get_last());
echo "end\n";
