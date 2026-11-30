<?php
// An element of an ArrayAccess object written where reading its key or its value raises what the
// error handler takes: the handler runs first, and offsetSet is called on the object found
// before it.
class A implements ArrayAccess {
    function __construct(public $n) {}
    public function offsetGet($k): mixed { return null; }
    public function offsetSet($k, $v): void {
        echo "set $this->n ", var_export($k, true), " ", var_export($v, true), "\n";
    }
    public function offsetUnset($k): void {}
    public function offsetExists($k): bool { return false; }
    function __destruct() { echo "dtor $this->n\n"; }
}
set_error_handler(function ($no, $s) {
    echo "h $s\n";
    $GLOBALS['a'] = new A(0);
});
$a = new A(1);
$a[$c] = 1;
$a = new A(2);
$a[1] = $d;
$a = new A(3);
$a[] = $e;
$b = [new A(4)];
$b[0][$f] = 4;
$k = 'k';
$a = new A(5);
$a[$k] = $g;
echo "end\n";
