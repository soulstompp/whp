<?php
// The assert settings given by a php.ini, and by a flag after it: the deprecations PHP raises at
// startup come before the page, in PHP's order, and error_get_last() does not hold them.
function f($x) { echo "f($x)\n"; return $x; }
echo "page\n";
foreach (['zend.assertions', 'assert.active', 'assert.exception', 'assert.warning', 'assert.bail', 'assert.callback'] as $k) {
    echo $k, '=', var_export(ini_get($k), true), "\n";
}
var_dump(error_get_last());
var_dump(assert(f(0)));
var_dump(ini_set('zend.assertions', '1'));
echo "end\n";
