<?php
// A request that waits inside a generator's body, 1,000 calls deep, inside a foreach over it,
// with 1,000 other generators suspended.
function one($i) { $s = "held $i"; yield $s; yield strlen($s); }
$others = [];
for ($i = 0; $i < 1000; $i++) { $g = one($i); $g->current(); $others[] = $g; }
unset($g);
function sleeper($n) { for ($i = 0; $i < 3; $i++) { usleep(1000); yield "$n:$i"; } return $n; }
function deep($d) { if ($d == 0) { $out = []; foreach (sleeper('in') as $k => $v) { $out[] = "$k=$v"; } return implode(',', $out); } return deep($d - 1); }
echo deep(1000), "\n";
function walker() { $g = sleeper('walk'); foreach ($g as $v) { usleep(500); yield $v; } yield $g->getReturn(); }
foreach (walker() as $k => $v) echo "$k:$v ";
echo "\n";
$sum = 0;
foreach ($others as $g) { $g->next(); $sum += $g->current(); }
echo count($others), " ", $sum, "\n";
unset($others, $g);
echo "end\n";
