<?php
echo "15: "; $a = [1, 2, 3]; $n = 0; function setit(&$x) { $x = [5, 6, 7]; } foreach ($a as $k => &$v) { echo "$k$v "; if (++$n > 8) break; if ($n == 2) { setit($a); } } unset($v); echo "\n";
