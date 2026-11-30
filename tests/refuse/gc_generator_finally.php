<?php
// A collection closing a generator stopped inside a try statement runs its finally first.
function g($o) { try { yield 1; } finally { echo "finally\n"; } }
$o = new stdClass; $o->g = g($o); $o->g->current(); unset($o);
var_dump(gc_collect_cycles()); // refused here
echo "after\n";
