<?php
// Cycles through a generator: what its variables and the calls it stopped inside hold; its close
// is its destructor, and the count is PHP's.
class C { function __destruct() { echo static::class, " gone\n"; } }
function f(...$x) {}
function show($n) { echo "$n: ", gc_collect_cycles(), "\n"; }
$gen = function ($c) use (&$gen) { f($gen, yield); };
$gen = $gen(new C); foreach ($gen as $v) { break; } $gen = null; show('pending self');
$gen = function ($c) use (&$gen) { f(b: $gen, c: yield); };
$gen = $gen(new C); foreach ($gen as $v) { break; } $gen = null; show('named pending self');
class N { function __destruct() { echo "N gone\n"; } }
$gen = function ($c) use (&$gen) { new N($gen, yield); };
$gen = $gen(new C); foreach ($gen as $v) { break; } $gen = null; show('new pending self');
function vars($c, $h) { $x = $h; yield; }
$h = new stdClass; $h->g = vars(new C, $h); $h->g->current(); unset($h); show('variables');
function plain() { yield 1; }
function holds($o) { yield 1; }
$a = new stdClass; $a->self = $a; $a->g = plain(); unset($a); show('not begun under a cycle');
$a = new stdClass; $a->self = $a; $a->g = plain(); $a->g->current(); unset($a); show('begun under a cycle');
$a = new stdClass; $a->self = $a; $a->g = plain(); foreach ($a->g as $_); unset($a); show('ended under a cycle');
$a = new stdClass; $a->self = $a; $a->g = (function () { yield; })(); unset($a); show('a closure\'s, not begun');
$o = new stdClass; $o->g = holds($o); unset($o); show('holding its holder');
$o = new stdClass; $o->g = holds($o); $o->g->current(); unset($o); show('holding its holder, begun');
$o = new stdClass; $o->d = new C; $o->g = holds($o); $o->g->current(); unset($o); show('holding its holder and C');
$o = new stdClass; $o->g = holds([$o]); $o->g->current(); unset($o); show('holding an array');
$o = new stdClass; $o->g = holds($o); $o->g2 = holds($o); $o->g->current(); unset($o); show('two');
function me() { $me = yield; yield; }
$g = me(); $g->current(); $g->send($g); unset($g); show('itself');
$c = function () { $me = yield; yield; };
$g = $c(); unset($c); $g->current(); $g->send($g); unset($g); show('itself, a closure\'s');
function made() { $me = yield; $o = new stdClass; $o->x = [1]; yield; }
$g = made(); $g->current(); $g->send($g); unset($g); show('itself and what it made');
$func = function () { yield 2; };
$a = new stdClass; $b = new stdClass; $a->b = $b; $b->a = $a;
$func = $a->func = $func(); unset($b, $a, $func); show('under two');
