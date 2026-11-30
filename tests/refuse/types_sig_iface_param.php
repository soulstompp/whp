<?php
interface I { function m(int $x): string; }
class B implements I { function m(string $x): string { return ""; } }
echo "ran\n";
