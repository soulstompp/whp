<?php
class D { function __construct(public $n) {} function __destruct() { echo "~", $this->n, " "; } }
function a($x, $y = 'dy') { echo "a($x,$y) "; }
register_shutdown_function('a', 1);
register_shutdown_function('a', 2, 3);
register_shutdown_function(function () { echo "c "; register_shutdown_function(fn() => print("late ")); });
$d = new D("d");
function reg() { $local = "loc" . strlen("abc"); $o = new D("arg"); register_shutdown_function(function ($s, $o) { echo "f($s,", $o->n, ") "; }, $local, $o); }
reg();
register_shutdown_function([new D("bound"), '__destruct']);
var_dump(register_shutdown_function('strlen', 'abc'));
echo "end\n";
