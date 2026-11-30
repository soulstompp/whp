<?php
class F9E {
    function __construct(public $n) {}
    function __destruct() { echo "destructor {$this->n}\n"; $a = []; $x = $a['k']; }
}
$alive = new F9E('alive at the fatal');
include __DIR__ . '/inc/f9_reg.php';
register_shutdown_function(function () { $GLOBALS['made'] = new F9E('made in a shutdown function'); });
echo "main\n";
