<?php
echo "16: "; $a = [1, 2, 3]; $n = 0; foreach ($a as $k => &$v) { echo "$k$v "; if (++$n > 8) break; if ($n == 1) { array_unshift($a, 0); } } unset($v); echo "\n"; // refused here
