<?php
// An element of an ArrayAccess object passed to a function at a key whose read the error handler
// takes: the handler runs first, and offsetGet is called on the object read before it.
class A implements ArrayAccess {
    function __construct(public $n) {}
    public function offsetGet($k): mixed { echo "get $this->n\n"; return $this->n * 10; }
    public function offsetSet($k, $v): void {}
    public function offsetUnset($k): void {}
    public function offsetExists($k): bool { return false; }
    function __destruct() { echo "dtor $this->n\n"; }
}
function show($x) { echo "show $x\n"; }
set_error_handler(function ($no, $s) {
    echo "h $s\n";
    $GLOBALS['a'] = new A(0);
});
$a = new A(1);
show($a[$c]);
$a = new A(2);
var_dump($a[$d]);
echo "end\n";
