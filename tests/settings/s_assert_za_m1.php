<?php
// zend.assertions below 0, from a flag: assertions are compiled out, so their arguments never
// run, and no page can turn them on again.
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
t(fn() => assert(f(0), f("description")));
t(fn() => \assert(false));
$f = 'assert';
t(fn() => $f(false));
var_dump(ini_set('zend.assertions', '1'));
t(fn() => assert(f(0)));
var_dump(ini_set('zend.assertions', '0'));
var_dump(ini_set('zend.assertions', '-1'));
var_dump(ini_set('zend.assertions', '-2'));
var_dump(ini_get('zend.assertions'));
echo "end\n";
