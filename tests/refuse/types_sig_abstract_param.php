<?php
abstract class A { abstract function m(int $x); }
class B extends A { function m(string $x) {} } // refused here
echo "ran\n";
