<?php
interface I { function m(int $x): string; }
class B implements I { function m(int $x): int { return 1; } } // refused here
echo "ran\n";
