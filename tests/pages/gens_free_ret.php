<?php
class D { function __construct(public $n) {} function __destruct() { echo "~", $this->n, " "; } }
function g($n) { try { yield 1; yield 2; } finally { echo "[", $n, "] "; } }
function gh($n, $o) { try { yield 1; } finally { echo "[", $n, "] "; } }
function gl($n) { $o = new D($n . '.o'); try { yield 1; } finally { echo "[", $n, "] "; } }
function gn() { yield 1; }
echo "1: "; function f1() { $x = g('x'); $x->current(); $y = new D('y'); $z = g('z'); $z->current(); echo "ret "; } f1(); echo "| after\n";
echo "2: "; function f2() { if (false) { $z = 0; $y = 0; } $x = g('x'); $x->current(); $y = new D('y'); $z = g('z'); $z->current(); echo "ret "; } f2(); echo "| after\n";
echo "3: "; function f3($p) { $p->current(); $a = g('a'); $a->current(); $b = new D('b'); echo "ret "; } f3(g('param')); echo "| after\n";
echo "4: "; function f4() { $h = gh('h', new D('h.o')); $h->current(); $o2 = new D('o2'); echo "ret "; } f4(); echo "| after\n";
echo "5: "; function f5() { $h = gl('h'); $h->current(); $o2 = new D('o2'); echo "ret "; } f5(); echo "| after\n";
echo "6: "; function f6() { $a = g('a'); $a->current(); $r = g('r'); $r->current(); $b = new D('b'); return $r; } $r6 = f6(); echo "got "; unset($r6); echo "| after\n";
echo "7: "; function f7() { $a = g('a'); $a->current(); $o = new D('o'); $c = g('c'); $c->current(); throw new Exception('e'); } try { f7(); } catch (Exception $e) { echo "caught "; } unset($e); echo "| after\n";
echo "8: "; function f8() { $arr = [g('a0'), new D('a1'), g('a2')]; $arr[0]->current(); $arr[2]->current(); $o = new D('o'); echo "ret "; } f8(); echo "| after\n";
echo "9: "; function f9() { $u = gh('u', new D('u.o')); $o = new D('o'); echo "ret "; } f9(); echo "| after\n";
echo "10: "; function f10() { $b = g('b'); $b->current(); $a = gh('a', $b); $a->current(); echo "ret "; } f10(); echo "| after\n";
echo "11: "; function f11() { $b = g('b'); $b->current(); $a = gh('a', $b); $a->current(); unset($b); echo "ret "; } f11(); echo "| after\n";
echo "12: "; function f12() { $x = g('x'); $x->current(); unset($x); $y = g('y'); $y->current(); $x = g('x2'); $x->current(); echo "ret "; } f12(); echo "| after\n";
echo "13: "; function f13() { $x = gn(); $x->current(); $o = new D('o'); $i = spl_object_id($x); echo "ret "; return $i; } $i = f13(); $n1 = new stdClass; $n2 = new stdClass; echo "| ids ", $i, " ", spl_object_id($n1), " ", spl_object_id($n2), "\n"; unset($n1, $n2);
echo "14: "; function f14() { $a = new stdClass; $x = gn(); $x->current(); $b = new stdClass; echo "made ", spl_object_id($a), spl_object_id($x), spl_object_id($b), " "; } f14(); $n1 = new stdClass; $n2 = new stdClass; $n3 = new stdClass; echo "| next ", spl_object_id($n1), spl_object_id($n2), spl_object_id($n3), "\n"; unset($n1, $n2, $n3);
echo "15: "; function f15() { $h = gl('h'); $h->current(); $o = new D('o'); echo "made ", spl_object_id($h), " "; } f15(); $n1 = new stdClass; $n2 = new stdClass; $n3 = new stdClass; echo "| next ", spl_object_id($n1), spl_object_id($n2), spl_object_id($n3), "\n"; unset($n1, $n2, $n3);
echo "end\n";
