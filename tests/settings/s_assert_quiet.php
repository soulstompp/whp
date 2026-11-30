<?php
// assert.exception and assert.warning off: a failed assertion is false, and says nothing.
function f($x) { echo "f($x)\n"; return $x; }
var_dump(assert(f(0)));
var_dump(assert(f(0), "desc"));
var_dump(assert(f(1)));
var_dump(error_get_last());
echo "end\n";
