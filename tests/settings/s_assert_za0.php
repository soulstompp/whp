<?php
// zend.assertions at 0: an assertion is compiled but skipped, its arguments with it, and is true;
// set to 1 by the page, assertions run again; set below 0, PHP warns and keeps it.
function f($x) { echo "f($x)\n"; return $x; }
function t(Closure $c) {
    try {
        var_dump($c());
    } catch (Throwable $e) {
        echo get_class($e), ": ", $e->getMessage(), "\n";
    }
}
echo "zend.assertions=", ini_get('zend.assertions'), "\n";
t(fn() => assert(f(0)));
t(fn() => assert(f(1), f("description")));
t(fn() => assert());
t(fn() => assert(false, []));
$f = 'assert';
t(fn() => $f(false));
t(fn() => $f());
var_dump(ini_set('zend.assertions', '1'));
t(fn() => assert(f(0)));
t(fn() => $f(false));
var_dump(ini_set('zend.assertions', '0'));
t(fn() => assert(f(0)));
var_dump(ini_set('zend.assertions', '-1'));
var_dump(ini_get('zend.assertions'));
echo "end\n";
