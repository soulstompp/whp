<?php
echo "before\n";
class B extends A { function m(string $x) {} }
class A { function m(int $x) {} }
echo "ran\n";
