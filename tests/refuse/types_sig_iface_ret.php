<?php
interface I { function m(int $x): string; }
class B implements I { function m(int $x): int { return 1; } }
echo "ran\n";
