<?php
// ::class on an object no variable holds: its class is read before the object is let go.
class A {
    function __destruct() { echo "gone\n"; }
}
var_dump((new stdClass)::class);
var_dump((new A)::class);
function f() { return new A; }
echo f()::class, "\n";
$x = [new A];
var_dump(array_pop($x)::class);
$o = new A;
$r =& $o;
var_dump($r::class);
echo "end\n";
