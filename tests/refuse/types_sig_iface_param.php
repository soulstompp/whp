<?php
interface I { function m(int $x): string; }
class B implements I { function m(string $x): string { return ""; } } // refused here
echo "ran\n";
