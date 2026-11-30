<?php
class P {} class Q extends P {} class A { function m(P $x) {} }
class B extends A { function m(Q $x) {} } // refused here
echo "ran\n";
