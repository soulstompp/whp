<?php
function g($n) { try { yield 1; } finally { echo "fin $n "; } }
$a = [g('a')]; $a[0]->current(); $b = g('b'); $b->current(); $c = g('c'); $c->current(); $d = [g('d')]; $d[0]->current();
echo "end\n";
