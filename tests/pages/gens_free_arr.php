<?php
#[AllowDynamicProperties] class D { function __construct(public $n) {} function __destruct() { echo "~", $this->n, " "; } }
function g($n) { try { yield 1; yield 2; } finally { echo "[", $n, "] "; } }
function gl($n) { $o = new D($n . '.o'); try { yield spl_object_id($o); } finally { echo "[", $n, "] "; } }
function ids($k) { $o = []; for ($i = 0; $i < $k; $i++) { $o[] = new stdClass; } $s = []; foreach ($o as $x) { $s[] = spl_object_id($x); } return implode(',', $s); }
echo "1: "; $a = [g('a0'), new D('a1'), g('a2'), new D('a3')]; $a[0]->current(); $a[2]->current(); unset($a); echo "| after\n";
echo "2: "; $a = []; $a[5] = g('k5'); $a[1] = g('k1'); $a[3] = new D('k3'); $a[5]->current(); $a[1]->current(); unset($a); echo "| after\n";
echo "3: "; $t1 = new stdClass; $t2 = new stdClass; unset($t1); unset($t2); $a = [g('p'), g('q')]; $a[0]->current(); $a[1]->current(); echo "ids ", spl_object_id($a[0]), spl_object_id($a[1]), " "; unset($a); echo "| after\n";
echo "4: "; $a = [[g('n0'), new D('n1')], g('n2'), [new D('n3')]]; $a[0][0]->current(); $a[1]->current(); unset($a); echo "| after\n";
echo "5: "; $a = [gl('h'), new D('m')]; $a[0]->current(); unset($a); echo "| after\n";
echo "6: "; $a = [g('s0'), g('s1')]; $a[0]->current(); $a[1]->current(); $keep = $a[0]; unset($a); echo "| kept "; unset($keep); echo "| after\n";
echo "7: "; $a = [g('r0'), g('r1')]; $a[0]->current(); $a[1]->current(); $a = [new D('new')]; echo "| reassigned "; unset($a); echo "| after\n";
echo "8: "; $a = [g('e0'), g('e1'), g('e2')]; foreach ($a as $x) $x->current(); unset($x); array_pop($a); echo "| popped "; unset($a[0]); echo "| unset0 "; $a = null; echo "| after\n";
echo "9: "; $p = new D('par'); $p->kid = new D('kid'); $p->gen = gl('pg'); $j = $p->gen->current(); echo "made ", spl_object_id($p), spl_object_id($p->kid), spl_object_id($p->gen), $j, " "; unset($p); echo "| next ", ids(4), "\n";
echo "10: "; $q = new stdClass; $q->kid = new stdClass; $q->kid2 = new stdClass; echo "made ", spl_object_id($q), spl_object_id($q->kid), spl_object_id($q->kid2), " "; unset($q); echo "| next ", ids(3), "\n";
echo "11: "; $h = gl('h'); $j = $h->current(); echo "made ", spl_object_id($h), $j, " "; unset($h); echo "| next ", ids(2), "\n";
echo "12: "; $a = [new stdClass, gl('h'), new stdClass]; $j = $a[1]->current(); echo "made ", spl_object_id($a[0]), spl_object_id($a[1]), spl_object_id($a[2]), $j, " "; unset($a); echo "| next ", ids(4), "\n";
echo "end\n";
