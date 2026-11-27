<?php
class A { function m(int|string $x) {} }
class B extends A { function m(int $x) {} } // refused here
echo "ran\n";
