<?php
echo "13: "; $a = [3, 1, 2]; $n = 0; foreach ($a as $k => &$v) { echo "$k$v "; if (++$n > 8) break; if ($n == 1) { sort($a); } } unset($v); echo "|", implode(",", $a), "\n"; // refused here
