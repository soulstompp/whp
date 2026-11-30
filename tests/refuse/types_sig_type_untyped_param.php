<?php
class A { function m($x) {} }
class B extends A { function m(int $x) {} } // refused here
echo "ran\n";
