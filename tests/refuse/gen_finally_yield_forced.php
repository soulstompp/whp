<?php function g() { try { yield 1; } finally { echo "[fa]"; yield 2; echo "[fb]"; } } $g = g(); $g->current(); echo "a\n"; unset($g); echo "b\n";
