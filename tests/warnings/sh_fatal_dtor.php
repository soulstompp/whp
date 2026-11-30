<?php
class D { function __construct(public $n) {} function __destruct() { echo "dtor {$this->n}\n"; if ($this->n == 'f') trigger_error('in dtor', E_USER_ERROR); } }
register_shutdown_function(function () { echo "shut\n"; $e = error_get_last(); echo $e['message'], ' ', count($e['trace']), ' ', $e['trace'][1]['function'], "\n"; });
$a = new D('a');
function f() { $x = new D('f'); }
f();
echo "after\n";
