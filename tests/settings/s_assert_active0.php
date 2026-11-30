<?php
// assert.active off: an assertion's arguments run, and it is true, whatever it was given.
function f($x) { echo "f($x)\n"; return $x; }
var_dump(assert(f(0)));
var_dump(assert(f(0), f("d")));
var_dump(assert(false, []));
var_dump(assert());
var_dump(ini_get('assert.active'));
echo "end\n";
