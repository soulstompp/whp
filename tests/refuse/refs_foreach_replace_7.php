<?php
echo "7: "; $a = [1, 2, 3]; $n = 0; foreach ($a as $k => &$v) { echo "$k$v "; if (++$n > 8) break; if ($n == 2) { array_shift($a); } } unset($v); echo "\n"; // refused here
