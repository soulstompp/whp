<?php
function g($n) { try { yield 1; } finally { echo "fin $n "; } }
$a = g('a'); $a->current(); $b = g('b'); $b->current(); $c = g('c'); $c->current();
echo "end\n";
