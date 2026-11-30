<?php
// An object `new` made whose arguments never finished goes with no destructor run.
class D { function __construct(...$a) { echo "D made\n"; } function __destruct() { echo "D gone\n"; } }
function fail() { throw new Exception('x'); }
try { new D(fail()); } catch (Exception $e) { echo "caught\n"; }
try { $d = new D(1, new D(fail())); } catch (Exception $e) { echo "caught nested\n"; }
function inside() { new D(yield); }
$g = inside(); $g->current(); unset($g); echo "unset\n";
function in_try() { try { new D(yield); } finally { echo "finally\n"; } }
$g = in_try(); $g->current(); unset($g); echo "unset in try\n";
$g = inside(); $g->current(); $g->send(1); echo "sent\n";
function at_end() { new D(yield); }
$kept = at_end(); $kept->current();
echo "end\n";
