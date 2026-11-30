<?php
function gen() { try { yield 1; yield 2; } finally { echo "gen finally\n"; } }
$g = gen();
$g->current();
register_shutdown_function(function () use ($g) { echo "shut\n"; $g2 = gen(); $g2->current(); $g2 = null; echo "shut end\n"; });
function f() { $h = gen(); $h->current(); trigger_error('custom', E_USER_ERROR); }
f();
