<?php
class A { function m(int $x, int $y) {} }
class B extends A { function m(int $x) {} } // refused here
echo "ran\n";
