<?php
// 100,000 generators suspended at once, each holding a string of 16 bytes it made, then freed.
function holder($i) { $s = str_pad((string) $i, 16, '.'); yield $s; yield strlen($s); }
$all = [];
for ($i = 0; $i < 100000; $i++) { $all[$i] = holder($i); $all[$i]->current(); }
echo count($all), " ", $all[99999]->current(), "\n";
$n = 0;
for ($i = 0; $i < 100000; $i++) { $all[$i]->next(); $n += $all[$i]->current(); }
echo $n, "\n";
unset($all);
echo "freed\n";
