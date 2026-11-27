<?php
trait T { abstract function m(int $x): int; }
class B { use T; function m(string $x): int { return 1; } } // refused here
echo "ran\n";
