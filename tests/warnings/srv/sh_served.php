<?php
class D { function __construct(public $n) {} function __destruct() { echo "dtor {$this->n}\n"; } }
$a = new D('a');
register_shutdown_function(function () {
    echo "shut 1\n";
    $e = error_get_last();
    echo $e['type'], ' ', $e['line'], ' ', $e['message'], ' ', count($e['trace']), "\n";
    $GLOBALS['g'] = new D('g');
});
register_shutdown_function(function () { echo "shut 2\n"; });
function f() { $b = new D('b'); trigger_error('custom', E_USER_ERROR); }
echo "before\n";
f();
