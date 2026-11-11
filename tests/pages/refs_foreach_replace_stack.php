<?php
echo "11: "; $a = [1, 2, 3]; $n = 0; foreach ($a as $k => &$v) { echo "$k$v "; if (++$n > 8) break; if ($n == 1) { array_pop($a); } } unset($v); echo "\n";
echo "12: "; $a = [1, 2, 3]; $n = 0; foreach ($a as $k => &$v) { echo "$k$v "; if (++$n > 8) break; if ($n == 1) { array_push($a, 4); } } unset($v); echo "\n";
