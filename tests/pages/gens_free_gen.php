<?php
class D { function __construct(public $n) {} function __destruct() { echo "~", $this->n, " "; } }
function g($n) { try { yield 1; yield 2; } finally { echo "[", $n, "] "; } }
function gn($n) { yield 1; yield 2; }
function ids($k) { $o = []; for ($i = 0; $i < $k; $i++) { $o[] = new stdClass; } $s = []; foreach ($o as $x) { $s[] = spl_object_id($x); } return implode(',', $s); }
echo "1: "; function o1() { $i = g('in'); $i->current(); $o = new D('o'); try { yield 1; } finally { echo "[out] "; } } $x = o1(); $x->current(); unset($x); echo "| after\n";
echo "2: "; function o2() { $i = g('in'); $i->current(); $o = new D('o'); yield 1; } $x = o2(); $x->current(); unset($x); echo "| after\n";
echo "3: "; function o3() { if (false) { $o = 0; } $i = g('in'); $i->current(); $o = new D('o'); yield 1; } $x = o3(); $x->current(); unset($x); echo "| after\n";
echo "4: "; function o4($p) { $p->current(); $i = g('in'); $i->current(); yield 1; } $x = o4(g('param')); $x->current(); unset($x); echo "| after\n";
echo "5: "; function o5() { $o = new D('o'); foreach (g('walked') as $v) { yield $v; } } $x = o5(); $x->current(); unset($x); echo "| after\n";
echo "6: "; function o6() { $o = new D('o'); try { foreach (g('walked') as $v) { yield $v; } } finally { echo "[out] "; } } $x = o6(); $x->current(); unset($x); echo "| after\n";
echo "7: "; function o7() { $o = new D('o'); foreach ([new D('e0'), new D('e1')] as $v) { yield 1; } } $x = o7(); $x->current(); unset($x); echo "| after\n";
echo "8: "; function o8() { $o = new D('o'); $w = g('w'); foreach ($w as $v) { yield $v; } } $x = o8(); $x->current(); unset($x); echo "| after\n";
echo "9: "; function o9() { $o = new D('o'); try { yield from g('inner'); } finally { echo "[out] "; } } $x = o9(); $x->current(); unset($x); echo "| after\n";
echo "10: "; function o10() { $o = new D('o'); $in = g('inner'); try { yield from $in; } finally { echo "[out] "; } } $x = o10(); $x->current(); unset($x); echo "| after\n";
echo "11: "; function o11() { try { try { foreach (g('w') as $v) { try { yield $v; } finally { echo "[f1] "; } } } finally { echo "[f2] "; } } finally { echo "[f3] "; } } $x = o11(); $x->current(); unset($x); echo "| after\n";
echo "12: "; function c3() { try { yield 1; } finally { echo "[c] "; } } function b3() { $c = c3(); $c->current(); try { yield 1; } finally { echo "[b] "; } } function a3() { $b = b3(); $b->current(); try { yield 1; } finally { echo "[a] "; } } $x = a3(); $x->current(); unset($x); echo "| after\n";
echo "13: "; function o13() { $a = new D('a'); $b = new D('b'); yield 1; echo "body-end "; } foreach (o13() as $v) { echo "v "; } echo "| after\n";
echo "14: "; function o14() { $a = new D('a'); $b = new D('b'); yield 1; return 9; } $x = o14(); foreach ($x as $v) { echo "v "; } echo "loop-done "; echo $x->getReturn(), " "; unset($x); echo "| after\n";
echo "15: "; function o15() { $a = new D('a'); try { yield 1; } finally { echo "[f] "; $n = new D('made-in-finally'); } } $x = o15(); $x->current(); unset($x); echo "| after\n";
echo "16: "; function o16() { $i = g('in'); $i->current(); try { yield 1; } finally { echo "[out] "; unset($i); echo "unset-in-finally "; } } $x = o16(); $x->current(); unset($x); echo "| after\n";
echo "17: "; $mk = function ($n) { try { yield 1; } finally { echo "[", $n, "] "; } }; $x = $mk('cl'); $x->current(); echo "ids ", spl_object_id($mk), spl_object_id($x), " "; unset($mk); echo "| closure-gone "; unset($x); echo "| after\n";
echo "18: "; function o18() { $i = gn('in'); $i->current(); $o = new stdClass; $j = spl_object_id($i) . spl_object_id($o); yield $j; } $x = o18(); $j = $x->current(); echo "made ", spl_object_id($x), $j, " "; unset($x); echo "| next ", ids(3), "\n";
echo "19: "; function o19() { $o = new D('o'); foreach (g('w') as $v) { yield $v; } } foreach (o19() as $v) { echo "v$v "; break; } echo "| after\n";
echo "20: "; function o20() { $o = new D('o'); try { yield 1; } finally { echo "[out] "; } } function run20() { $x = o20(); foreach ($x as $v) { echo "v "; throw new Exception('t'); } } try { run20(); } catch (Exception $e) { echo "caught "; } unset($e); echo "| after\n";
echo "21: "; function o21() { $o = new D('o'); foreach (g('w') as $v) { try { yield $v; } finally { echo "[f] "; } } } $x = o21(); $x->current(); unset($x); echo "| after\n";
echo "22: "; function o22() { $o = new D('o'); foreach (g('w1') as $v) { try { foreach (g('w2') as $u) { yield $u; } } finally { echo "[f] "; } } } $x = o22(); $x->current(); unset($x); echo "| after\n";
echo "23: "; function f23() { $o = new D('o'); foreach (g('w') as $v) { echo "ret "; return 1; } } f23(); echo "| after\n";
echo "24: "; function o24() { $o = new D('o'); foreach (g('w1') as $v) { foreach (g('w2') as $u) { yield $u; } } } $x = o24(); $x->current(); unset($x); echo "| after\n";
echo "25: "; function o25() { $o = new D('o'); foreach (g('w') as $v) { try { yield $v; } catch (Exception $e) { echo "caught "; } } } $x = o25(); $x->current(); unset($x); echo "| after\n";
echo "26: "; function o26() { $o = new D('o'); try { foreach (g('w') as $v) { yield $v; } } catch (Exception $e) { echo "caught "; } } $x = o26(); $x->current(); unset($x); echo "| after\n";
echo "end\n";
