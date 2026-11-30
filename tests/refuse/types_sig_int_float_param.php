<?php
class A { function m(int $x) {} }
class B extends A { function m(float $x) {} } // refused here
echo "ran\n";
