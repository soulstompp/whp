<?php
// An element of an ArrayAccess object read at a key whose read the error handler takes: the
// handler runs first, and offsetGet is called on the object read before it.
class A implements ArrayAccess {
    function __construct(public $n) {}
    public function &offsetGet($k): mixed {
        echo "get $this->n ", var_export($k, true), "\n";
        return null;
    }
    public function offsetSet($k, $v): void {}
    public function offsetUnset($k): void {}
    public function offsetExists($k): bool { return false; }
    function __destruct() { echo "dtor $this->n\n"; }
}
set_error_handler(function ($no, $s, $f, $l) {
    echo "h $no $s $l\n";
    $GLOBALS['a'] = null;
});
$a = new A(1);
$a[$c];
echo "--\n";
$a = new A(2);
$x = $a[$d];
var_dump($x);
echo "--\n";
$a = new A(3);
echo $a[$e], "|\n";
echo "--\n";
$b = [new A(4)];
$b[0][$g];
unset($b);
echo "--\n";
$a = new A(5);
$a[1];
echo "end\n";
