<?php
// A `yield from` in the finally a generator's close runs is PHP's error.
function one() { echo "one\n"; yield 1; }
function closes() {
    try { echo "try\n"; yield from one(); }
    finally { echo "finally\n"; yield from one(); }
}
function closes_array() {
    try { yield 1; }
    finally { echo "finally\n"; yield from [1, 2]; }
}
foreach (['closes', 'closes_array'] as $f) {
    try { $g = $f(); $g->current(); unset($g); }
    catch (Error $e) { echo get_class($e), ': ', $e->getMessage(), ' at line ', $e->getLine(), "\n"; }
}
