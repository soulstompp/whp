<?php
// A function returning by reference a value that is no variable: the error handler takes PHP's
// notice inside the function, before its variables go, and the caller gets the value.
class D {
    function __construct(public $n) {}
    function __destruct() { echo "dtor $this->n\n"; }
}
function &f() { $o = new D(1); return null; }
function &g($x) { return $x + 1; }
class M {
    function &m() { return 7; }
    function __destruct() { echo "dtor M\n"; }
}
set_error_handler(function ($no, $s, $f, $l) { echo "h $no $s $l\n"; });
$v = f();
var_dump($v);
f();
$w = &f();
var_dump(g(1));
(new M)->m();
$m = new M;
$r = $m->m();
unset($m);
var_dump($r);
echo "end\n";
