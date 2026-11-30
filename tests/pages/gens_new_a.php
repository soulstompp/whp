<?php
function g($n) { try { yield 1; yield 2; } finally { echo "fin $n\n"; } }
$a = g('a'); $a->current();
$b = g('b'); $b->current();
$c = [g('c1'), g('c2')]; $c[0]->current(); $c[1]->current();
function f() { $x = g('x'); $x->current(); $y = g('y'); $y->current(); echo "f ends\n"; return 1; }
f();
echo "end\n";
