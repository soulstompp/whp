<?php
// zend.assertions above 1 runs assertions as 1 does.
function f($x) { echo "f($x)\n"; return $x; }
try {
    assert(f(0) > 1);
} catch (AssertionError $e) {
    echo $e->getMessage(), "\n";
}
var_dump(assert(f(2)));
echo "end\n";
