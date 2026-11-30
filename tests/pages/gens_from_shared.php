<?php
// One generator delegated to by several: each shows what it gave last once it has ended, the
// key of the one delegating; one ended by a throw is thrown at from each that reads it next.
function inner() { yield 'k1' => 1; yield 'k7' => 7; return 9; }
function outer($g) { yield 'own' => 0; $r = yield from $g; echo "outer got $r\n"; yield 2; }
function top($g) { $r = yield from $g; echo "top got $r\n"; yield 3; }
$i = inner(); $o = outer($i); $t = top($o);
$t->current(); $t->next();
var_dump($t->key(), $t->current());
$i->next(); $i->next();
var_dump($i->valid(), $t->valid(), $t->key(), $t->current(), $o->key(), $o->current());
$t->next();
var_dump($t->current(), $o->current());

function arr() { yield from ['a' => 5, 'b' => 6]; return 4; }
$i = arr(); $o = outer($i); $o2 = outer($i);
$o->next(); $o2->next();
var_dump($o->current(), $o2->current());
$i->next(); $i->next();
var_dump($o->current(), $o2->current());
$o->next(); $o2->next();
var_dump($o->current(), $o2->current());

function deep() { yield 'z' => 5; return 'r0'; }
function mid() { yield 1; $r = yield from deep(); echo "mid got $r\n"; return 'r1'; }
$m = mid(); $o = outer($m);
$o->next(); $o->next();
$m->next();
var_dump($o->key(), $o->current());

function fails() { yield 1; throw new Exception('A'); }
function catches($g, $n) {
    try { yield from $g; } catch (Throwable $e) { echo "$n caught ", get_class($e), ': ', $e->getMessage(), ' at line ', $e->getLine(), "\n"; yield 'after'; }
}
foreach (['current', 'key', 'valid', 'next', 'rewind', 'send', 'throw', 'getReturn'] as $m) {
    echo "-- $m\n";
    $f = fails(); $c = catches($f, $m); $c->current();
    try { $f->next(); } catch (Exception $e) { echo "main caught ", $e->getMessage(), "\n"; }
    try {
        $r = match ($m) { 'send' => $c->send('s'), 'throw' => $c->throw(new LogicException('L')), default => $c->$m() };
        var_dump($r);
    } catch (Throwable $e) { echo "main caught ", get_class($e), ': ', $e->getMessage(), "\n"; }
    var_dump($c->valid(), $c->current());
}
echo "-- foreach\n";
$f = fails(); $c = catches($f, 'foreach'); $c->current();
try { $f->next(); } catch (Exception $e) { echo "main caught ", $e->getMessage(), "\n"; }
foreach ($c as $k => $v) { var_dump($k, $v); }

echo "-- uncaught\n";
function plain($g) { yield from $g; }
$f = fails(); $p = plain($f); $p->current();
try { $f->next(); } catch (Exception $e) { echo "main caught ", $e->getMessage(), "\n"; }
try { $p->next(); } catch (ClosedGeneratorException $e) { echo get_class($e), ': ', $e->getMessage(), ' at line ', $e->getLine(), "\n"; }
var_dump($p->valid());

echo "-- throw after a return\n";
$i = inner(); $o = outer($i); $o->next();
$i->next(); $i->next();
try { $o->throw(new Exception('t')); } catch (Exception $e) { echo "caught ", $e->getMessage(), "\n"; }
var_dump($o->valid());
