<?php
class D { function __construct(public $n) {} function __destruct() { echo "dtor {$this->n}\n"; $e = error_get_last(); echo $e === null ? "none\n" : "last {$e['type']} {$e['line']}\n"; } }
$a = new D('a');
register_shutdown_function(function () {
    $e = error_get_last();
    echo "shut ", $e['type'], ' ', str_replace(__DIR__ . '/', '', $e['file']), ' ', $e['line'], ' ', implode(',', array_keys($e)), "\n";
    echo str_replace(__DIR__, 'DIR', $e['message']), "\n";
});
function f($x) { $b = new D('b'); throw new LogicException('boom'); }
echo "before\n";
f(1);
