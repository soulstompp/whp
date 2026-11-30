<?php
class D { function __construct(public $n) {} function __destruct() { echo "dtor {$this->n}\n"; } }
register_shutdown_function(function () {
    echo "shut\n";
    $GLOBALS['m'] = null;
    echo spl_object_id(new D('n')), "\n";
    $x = new D('x');
});
$m = new D('m');
$tmp = new D('t');
unset($tmp);
trigger_error('custom', E_USER_ERROR);
