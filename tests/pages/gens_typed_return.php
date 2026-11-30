<?php
// A generator's bare `return;` ends it, whatever return type its function declares.
function g(): Generator { yield 1; return; }
function h(): iterable { if (false) { yield 0; } return; }
function k(): Traversable { yield 'a' => 2; return; yield 3; }
$c = static function (iterable $xs): \Generator {
    foreach ($xs as $x) {
        if ($x > 2) {
            return;
        }
        yield $x;
    }
};
foreach (g() as $v) echo $v, "\n";
foreach (h() as $v) echo $v, "\n";
foreach (k() as $k => $v) echo "$k=$v\n";
foreach ($c([1, 2, 3, 4]) as $v) echo $v, "\n";
$gen = g();
foreach ($gen as $v) {}
var_dump($gen->getReturn());
