<?php
class D { function __construct(public $n) {} function __destruct() { echo "~", $this->n, "\n"; } }
class H { public static $h; }
function f() { static $s; $s = new D('static-var'); }
H::$h = new D('static-prop');
f();
$g = new D('global');
echo "end of script\n";
