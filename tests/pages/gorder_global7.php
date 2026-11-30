<?php
class D { function __construct(public $n) {} function __destruct() { echo "~", $this->n, "#", spl_object_id($this), "\n"; } }
function f1() { global $x1; $x1 = new D('x1'); }
function f2() { global $x2; $x2 = new D('x2'); }
$arr = [new D('in-array')];
$tmp = new D('tmp');
f2();
unset($tmp);
f1();
$m = new D('m');
echo "end\n";
