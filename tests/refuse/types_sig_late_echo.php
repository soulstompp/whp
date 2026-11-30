<?php
echo "before\n";
class B extends A { function m(string $x) {} } // refused here
class A { function m(int $x) {} }
echo "ran\n";
