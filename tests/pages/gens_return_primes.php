<?php
// getReturn() of a generator not begun runs it to its first yield or its end first.
function ret() { return 42; yield 24; }
var_dump(ret()->getReturn());
function nothing() { return; yield; }
var_dump(nothing()->getReturn());
function finally_returns() { try { throw new Exception('dropped'); } finally { return 7; } yield; }
var_dump(finally_returns()->getReturn());
function finally_throws() { try { return 1; } finally { throw new Exception('from finally'); } yield; }
$g = finally_throws();
foreach ([1, 2] as $_) {
    try { var_dump($g->getReturn()); } catch (Exception $e) { echo $e->getMessage(), " at line ", $e->getLine(), "\n"; }
}
function stops() { echo "began\n"; yield 1; return 2; }
$g = stops();
try { $g->getReturn(); } catch (Exception $e) { echo $e->getMessage(), "\n"; }
var_dump($g->current());
function throws_first() { throw new Exception('first'); yield; }
try { throws_first()->getReturn(); } catch (Exception $e) { echo $e->getMessage(), "\n"; }
