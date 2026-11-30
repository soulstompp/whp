<?php
class A { function m(int $x = 5) {} }
class B extends A { function m(int $x) {} } // refused here
echo "ran\n";
