<?php
interface I { function m(int $x); } interface J { function m(string $x); }
class B implements I, J { function m(int $x) {} }
echo "ran\n";
