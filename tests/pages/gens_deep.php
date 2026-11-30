<?php
// A chain of 100,000 generators, each delegating by yield from to the next.
function deep($n) { if ($n == 0) { yield 'leaf'; yield 'leaf2'; return 'r'; } $r = yield from deep($n - 1); return $r; }
$g = deep(100000);
foreach ($g as $k => $v) echo "$k=$v\n";
echo $g->getReturn(), "\n";
