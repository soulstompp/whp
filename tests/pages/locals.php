<?php
class D { function __construct(public $n) {} function __destruct() { echo "~", $this->n, " "; } }
function f($p) { $a = new D('a'); $b = new D('b'); $c = new D('c'); echo "ret "; return 1; }
f(new D('param')); echo "| after\n";
function g() { $x = new D('x'); $y = new D('y'); unset($x); $x = new D('x2'); echo "ret "; }
g(); echo "| after\n";
function h() { $a = new D('ha'); $b = new D('hb'); throw new Exception('e'); }
try { h(); } catch (Exception $e) { echo "caught "; } echo "| after\n";
function k() { $o = new D('ret-local'); $o2 = new D('other'); return $o; }
$r = k(); echo "got "; unset($r); echo "| after\n";
