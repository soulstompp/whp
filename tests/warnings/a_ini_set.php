<?php
// The assert.* settings set by a page: PHP deprecates a value meaning other than the default,
// and takes it; zend.assertions switches between 0 and 1, and to or from below 0 only by a file
// or a flag, with a warning.
function f($x) { echo "f($x)\n"; return $x; }
function t(Closure $c) {
    try {
        var_dump($c());
    } catch (Throwable $e) {
        echo get_class($e), ": ", $e->getMessage(), "\n";
    }
}
var_dump(ini_set('assert.exception', '0'));
var_dump(ini_set('assert.exception', '0'));
t(fn() => assert(f(0)));
var_dump(ini_set('assert.exception', 'abc'));
var_dump(ini_set('assert.exception', 'on'));
t(fn() => assert(f(0)));
var_dump(ini_alter('assert.active', ''));
t(fn() => assert(f(0)));
var_dump(ini_restore('assert.active'));
var_dump(ini_get('assert.active'));
var_dump(ini_set('assert.warning', 'yes'));
var_dump(ini_set('assert.warning', 'Off'));
var_dump(ini_set('assert.exception', 'Off'));
t(fn() => assert(f(0)));
var_dump(ini_set('assert.exception', '1'));
var_dump(ini_set('assert.bail', '0'));
var_dump(ini_set('assert.callback', ''));
var_dump(ini_set('zend.assertions', '0'));
t(fn() => assert(f(0)));
var_dump(ini_set('zend.assertions', '2'));
t(fn() => assert(f(0)));
var_dump(ini_set('zend.assertions', '-1'));
var_dump(ini_set('zend.assertions', '1'));
var_dump(ini_get('zend.assertions'));
var_dump(error_get_last()['message']);
echo "end\n";
