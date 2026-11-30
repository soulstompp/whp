<?php
class D { function __construct(public $n) {} function __destruct() { echo "dtor {$this->n}\n"; } }
$a = new D('a');
$k = new D('k');
register_shutdown_function(function () {
    echo "shut 1\n";
    $e = error_get_last();
    echo $e['type'], ' ', str_replace(__DIR__ . '/', '', $e['file']), ' ', $e['line'], ' ', $e['message'], "\n";
    foreach ($e['trace'] as $t) { echo $t['function'], ' ', $t['line'], ' ', json_encode($t['args']), "\n"; }
    global $a;
    echo "a is {$a->n}\n";
    $a = null;
    $s = new D('s');
    $s = null;
    $GLOBALS['g'] = new D('g');
    var_dump(new stdClass);
});
register_shutdown_function(function ($x) {
    echo "shut 2 $x\n";
    register_shutdown_function(function () { echo "shut 3\n"; });
}, 'arg');
function f($p) { $b = new D('b'); $c = [new stdClass]; try { g($p, 'two'); } finally { echo "finally\n"; } }
function g($p, $q) { trigger_error('custom', E_USER_ERROR); echo "not\n"; }
echo "before\n";
f(new D('p'));
echo "after\n";
