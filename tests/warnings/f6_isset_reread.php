<?php
// isset() and empty() of a variable's element at a variable's key: the variable as the key's
// read leaves it, where the error handler replaces it while it takes the key's warning.
class A implements ArrayAccess {
    function __construct(public string $n) {}
    function offsetExists($o): bool { echo "exists {$this->n} ", var_export($o, true), "\n"; return true; }
    function offsetGet($o): mixed { echo "get {$this->n}\n"; return 1; }
    function offsetSet($o, $v): void { echo "set {$this->n}\n"; }
    function offsetUnset($o): void { echo "unset {$this->n}\n"; }
    function __destruct() { echo "dtor {$this->n}\n"; }
}
$mode = 0;
set_error_handler(function ($no, $msg) {
    global $mode;
    echo "handler: $msg\n";
    if ($mode == 0) $GLOBALS['a'] = new A("new");
    if ($mode == 1) $GLOBALS['a'] = ['' => 'arr'];
    if ($mode == 2) $GLOBALS['a'] = 'str';
    if ($mode == 3) $GLOBALS['a'] = null;
    return true;
});
$a = new A("old");
var_dump(isset($a[$c]));
$a = new A("old");
var_dump(empty($a[$c]));
$mode = 1; $a = new A("old");
var_dump(isset($a[$c]));
$mode = 3; $a = new A("old");
var_dump(isset($a[$c]));
$mode = 0; $a = "s";
var_dump(isset($a[$c]));
$mode = 0; $a = new A("old");
var_dump($a[$c] ?? 'none');
$a = new A("old");
unset($a[$c]);
$a = new A("old");
var_dump(isset($a[$c][1]));
function f() {
    $a = new A("local");
    var_dump(isset($a[$c]));
}
f();
// A handler that binds the variable by reference the first time it runs: PHP then finds no
// element, and asks no object.
set_error_handler(function ($no, $msg) { global $b; echo "binding: $msg\n"; $b = new A("bound"); return true; });
$b = new A("first");
var_dump(isset($b[$c]));
$b = new A("second");
var_dump(isset($b[$c]));
set_error_handler(function ($no, $msg) { global $e; echo "binding: $msg\n"; $e = new A("bound"); return true; });
$e = new A("first");
var_dump(empty($e[$c]));
// A computed key: the variable is read once the key is.
restore_error_handler();
restore_error_handler();
$new = null;
function k($v) { global $new; $GLOBALS['d'] = $new; return $v; }
$new = new A("new"); $d = new A("old");
var_dump(isset($d[k(0)]), empty($d[k(1)]), $d[k(2)] ?? 'none');
$new = ['x' => ['y' => 1]]; $d = ['x' => []];
var_dump(isset($d[k('x')]['y']));
$new = ['x' => ['y' => 1]]; $d = ['x' => []];
var_dump($d[k('x')]['y'] ?? 'none');
$new = new A("new"); $d = ['x'];
var_dump(empty($d[k(0)]));
echo "end\n";
