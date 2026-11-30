<?php
// A property __set answers written with a value whose read the error handler takes: the handler
// runs first, and __set is called on the object read after it.
class S {
    function __construct(public $n) {}
    function __set($k, $v) { echo "set $this->n $k ", var_export($v, true), "\n"; }
}
set_error_handler(function ($no, $s) {
    echo "h $s\n";
    $GLOBALS['o'] = new S(2);
});
$o = new S(1);
$o->p = $c;
$o->q = 5;
echo "end\n";
